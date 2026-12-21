use super::{containers, detect, exposed, PortEntry};
use std::{
    collections::BTreeMap,
    io,
    mem::size_of,
    net::{Ipv4Addr, Ipv6Addr},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::Path,
    process,
    ptr::null_mut,
    time::SystemTime,
};
use windows_sys::Win32::{
    Foundation::{ERROR_INSUFFICIENT_BUFFER, FILETIME, HANDLE, WAIT_TIMEOUT},
    NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
        TCP_TABLE_OWNER_PID_LISTENER,
    },
    Networking::WinSock::{AF_INET, AF_INET6},
    Security::{EqualSid, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER},
    System::{
        ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::*,
    },
};

fn sockets() -> Result<BTreeMap<(u16, u32), String>, String> {
    let mut rows = BTreeMap::new();
    for family in [AF_INET, AF_INET6] {
        // Both OWNER_PID tables start with a DWORD followed by DWORD-aligned rows.
        let mut data = vec![0u32; 1024];
        loop {
            let mut bytes = (data.len() * 4) as u32;
            // SAFETY: the buffer is aligned and writable for the supplied byte count.
            let status = unsafe {
                GetExtendedTcpTable(
                    data.as_mut_ptr().cast(),
                    &mut bytes,
                    0,
                    family.into(),
                    TCP_TABLE_OWNER_PID_LISTENER,
                    0,
                )
            };
            if status == ERROR_INSUFFICIENT_BUFFER
                && bytes <= 32 << 20
                && bytes as usize > data.len() * 4
            {
                data.resize((bytes as usize).div_ceil(4), 0);
                continue;
            }
            if status != 0 {
                return Err(io::Error::from_raw_os_error(status as i32).to_string());
            }
            break;
        }
        let stride = if family == AF_INET {
            size_of::<MIB_TCPROW_OWNER_PID>()
        } else {
            size_of::<MIB_TCP6ROW_OWNER_PID>()
        } / 4;
        for chunk in data[1..].chunks_exact(stride).take(data[0] as usize) {
            // SAFETY: chunks contain one complete aligned row of the requested family.
            let (pid, port, address) = unsafe {
                if family == AF_INET {
                    let row = &*chunk.as_ptr().cast::<MIB_TCPROW_OWNER_PID>();
                    (
                        row.dwOwningPid,
                        row.dwLocalPort,
                        Ipv4Addr::from(row.dwLocalAddr.to_ne_bytes()).to_string(),
                    )
                } else {
                    let row = &*chunk.as_ptr().cast::<MIB_TCP6ROW_OWNER_PID>();
                    (
                        row.dwOwningPid,
                        row.dwLocalPort,
                        Ipv6Addr::from(row.ucLocalAddr).to_string(),
                    )
                }
            };
            let port = u16::from_be(port as u16);
            if exposed(&address) || !rows.contains_key(&(port, pid)) {
                rows.insert((port, pid), address);
            }
        }
    }
    Ok(rows)
}

fn open(pid: u32, access: u32) -> Option<OwnedHandle> {
    // SAFETY: OpenProcess returns a new handle or null.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | access, 0, pid) };
    (!handle.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn user(process: HANDLE, buffer: &mut [u64; 16]) -> Option<*mut std::ffi::c_void> {
    let mut token = null_mut();
    let mut len = 0;
    // SAFETY: the aligned buffer holds TOKEN_USER and its inline SID. The caller
    // keeps the buffer at the same address through the SID comparison.
    unsafe {
        if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let token = OwnedHandle::from_raw_handle(token);
        let ptr = buffer.as_mut_ptr();
        if GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            ptr.cast(),
            std::mem::size_of_val(buffer) as u32,
            &mut len,
        ) == 0
        {
            return None;
        }
        Some((*ptr.cast::<TOKEN_USER>()).User.Sid)
    }
}

fn eligible(handle: HANDLE, pid: u32, name: &str) -> bool {
    if pid <= 4
        || pid == process::id()
        || name.is_empty()
        || containers::helper(name)
        || detect::hidden(name)
    {
        return false;
    }
    let mut critical = 0;
    let (mut current, mut target) = ([0; 16], [0; 16]);
    // SAFETY: both SID buffers remain live and the caller owns the process handle.
    unsafe {
        if IsProcessCritical(handle, &mut critical) == 0 || critical != 0 {
            return false;
        }
        match (
            user(GetCurrentProcess(), &mut current),
            user(handle, &mut target),
        ) {
            (Some(a), Some(b)) => EqualSid(a, b) != 0,
            _ => false,
        }
    }
}

fn executable(handle: HANDLE) -> Option<String> {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    // SAFETY: len describes the writable UTF-16 buffer.
    if unsafe { QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut len) } == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&path[..len as usize]);
    Some(Path::new(&path).file_stem()?.to_string_lossy().into_owned())
}

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

fn stats(handle: HANDLE, row: &mut PortEntry) {
    let mut times = [FILETIME::default(); 4];
    let [start, exit, kernel, user] = &mut times;
    let mut memory = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    let mut total = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: valid handle and sized output structs, read only on success.
    unsafe {
        if GetProcessTimes(handle, start, exit, kernel, user) != 0 {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            row.uptime = (now + 11_644_473_600).saturating_sub(ticks(*start) / 10_000_000);
            if row.uptime > 0 {
                row.cpu =
                    Some((ticks(*kernel) + ticks(*user)) as f64 / 100_000.0 / row.uptime as f64);
            }
        }
        if GetProcessMemoryInfo(handle, &mut memory, memory.cb) != 0 {
            row.rss_kb = Some((memory.WorkingSetSize / 1024) as u64);
            if GlobalMemoryStatusEx(&mut total) != 0 && total.ullTotalPhys > 0 {
                row.memory_percent =
                    Some(memory.WorkingSetSize as f64 * 100.0 / total.ullTotalPhys as f64);
            }
        }
    }
}

pub fn local(include_all: bool) -> Result<Vec<PortEntry>, String> {
    let mut rows = Vec::new();
    for ((port, pid), address) in sockets()? {
        let mut row = PortEntry {
            port,
            pid: Some(pid),
            exposed: exposed(&address),
            address,
            process: if pid == 4 { "System" } else { "Unknown" }.into(),
            health: "healthy".into(),
            ..Default::default()
        };
        if let Some(process) = open(pid, PROCESS_VM_READ).or_else(|| open(pid, 0)) {
            let handle = process.as_raw_handle();
            if let Some(name) = executable(handle) {
                row.can_stop = eligible(handle, pid, &name);
                row.process = name;
            }
            stats(handle, &mut row);
        }
        if include_all || !detect::hidden(&row.process) {
            detect::framework(&mut row);
            rows.push(row);
        }
    }
    Ok(rows)
}

pub fn terminate(pid: u32, port: u16) -> Result<(), String> {
    if pid <= 4 || pid == process::id() || port == 0 {
        return Err("Invalid process or port".into());
    }
    // Hold the same handle across verification and termination to prevent PID reuse.
    let process =
        open(pid, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE).ok_or("Cannot open process")?;
    let handle = process.as_raw_handle();
    let name = executable(handle).ok_or("Unknown process")?;
    if !eligible(handle, pid, &name) || !sockets()?.contains_key(&(port, pid)) {
        return Err("Cannot stop this listener or its owner changed".into());
    }
    // SAFETY: the handle still refers to the verified caller-owned process.
    unsafe {
        if WaitForSingleObject(handle, 0) != WAIT_TIMEOUT || TerminateProcess(handle, 1) == 0 {
            return Err("Process exited or could not be stopped".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_listener_is_visible_and_self_is_protected() {
        for address in ["127.0.0.1:0", "[::1]:0"] {
            let listener = std::net::TcpListener::bind(address).unwrap();
            let port = listener.local_addr().unwrap().port();
            let row = local(true)
                .unwrap()
                .into_iter()
                .find(|r| r.port == port && r.pid == Some(process::id()))
                .unwrap();
            assert!(!row.can_stop && !row.exposed);
            assert_ne!(row.process, "Unknown");
            assert!(terminate(process::id(), port).is_err());
        }
    }
}
