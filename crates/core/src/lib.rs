mod containers;
pub use containers::stop_container;
mod detect;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
use std::path::Path;
#[cfg(windows)]
use windows::local;
#[cfg(windows)]
pub use windows::terminate;

use serde::Serialize;
#[cfg(any(unix, test))]
use std::{collections::BTreeMap, process};
use std::{
    io::Read,
    net::IpAddr,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize)]
pub struct Container {
    pub id: String,
    pub runtime: String,
    pub name: String,
    pub image: String,
    pub port: u16,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PortEntry {
    pub port: u16,
    pub pid: Option<u32>,
    pub process: String,
    pub project: Option<String>,
    pub path: Option<String>,
    pub framework: String,
    pub uptime: u64,
    pub health: String,
    pub address: String,
    pub exposed: bool,
    pub cpu: Option<f64>,
    pub rss_kb: Option<u64>,
    pub memory_percent: Option<f64>,
    pub container: Option<Container>,
    pub can_stop: bool,
    pub web: bool,
}

// Drain stdout while the command runs. A stopped VM must not stall watch mode.
fn run(cmd: Command) -> Result<String, String> {
    run_with_timeout(cmd, Duration::from_secs(2))
}

fn run_with_timeout(mut cmd: Command, timeout: Duration) -> Result<String, String> {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(
        &mut cmd,
        windows_sys::Win32::System::Threading::CREATE_NO_WINDOW,
    );
    let tool = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{tool}: {e}"))?;
    let stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        stdout.take(8 << 20).read_to_end(&mut buf).map(|_| buf)
    });
    let start = Instant::now();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            // lsof exits with 1 for no matches, or when one selected PID exits.
            if !(status.success() || (tool.ends_with("lsof") && status.code() == Some(1))) {
                return Err(format!("{tool} failed ({status})"));
            }
            if reader.is_finished() {
                let buf = reader.join().unwrap().map_err(|e| format!("{tool}: {e}"))?;
                if buf.len() == 8 << 20 {
                    return Err(format!("{tool} output too large"));
                }
                return Ok(String::from_utf8_lossy(&buf).into_owned());
            }
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{tool} timed out"));
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(unix)]
fn output(tool: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(tool);
    cmd.args(args);
    run(cmd)
}

fn exposed(addr: &str) -> bool {
    addr != "localhost"
        && !addr
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.to_canonical().is_loopback())
}

#[cfg(any(unix, test))]
fn endpoint(value: &str) -> Option<(&str, u16)> {
    let (host, port) = value.rsplit_once(':')?;
    let port = port.parse().ok()?;
    (port != 0).then_some((host.trim_matches(['[', ']']), port))
}

#[cfg(any(unix, test))]
fn listeners(raw: &str, uid: u32, include_all: bool) -> Vec<PortEntry> {
    let (mut pid, mut name, mut owned) = (0, "", false);
    let mut rows = BTreeMap::new();
    for line in raw.lines() {
        if let Some(value) = line.strip_prefix('p') {
            pid = value.parse::<u32>().unwrap_or_default();
            name = "";
            owned = false;
        } else if let Some(value) = line.strip_prefix('c') {
            name = value;
        } else if let Some(value) = line.strip_prefix('u') {
            owned = value.parse() == Ok(uid);
        } else if let Some((address, port)) = line.strip_prefix('n').and_then(endpoint) {
            if pid == 0 || name.is_empty() || (!include_all && detect::hidden(name)) {
                continue;
            }
            let row = rows.entry((port, pid)).or_insert_with(|| PortEntry {
                pid: Some(pid),
                process: name.into(),
                port,
                health: "healthy".into(),
                can_stop: owned
                    && pid > 1
                    && pid != process::id()
                    && pid <= i32::MAX as u32
                    && !containers::helper(name),
                ..Default::default()
            });
            // Keep the wider binding for dual-stack listeners.
            if !row.exposed {
                row.address = address.into();
                row.exposed = exposed(address);
            }
        }
    }
    rows.into_values().collect()
}

#[cfg(unix)]
fn local(include_all: bool) -> Result<Vec<PortEntry>, String> {
    let sockets = output("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN", "-Fpcun"])?;
    // SAFETY: geteuid takes no arguments.
    let mut rows = listeners(&sockets, unsafe { libc::geteuid() }, include_all);
    if rows.is_empty() {
        return Ok(rows);
    }
    let pids = rows
        .iter()
        .filter_map(|r| r.pid)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let (stats, cwd) = thread::scope(|scope| {
        let cwd = scope.spawn(|| output("lsof", &["-a", "-d", "cwd", "-p", &pids, "-Fn"]));
        let stats = output(
            "ps",
            &[
                "-o",
                "pid=,ppid=,stat=,%cpu=,rss=,%mem=,etime=,comm=",
                "-p",
                &pids,
            ],
        );
        (
            stats.unwrap_or_default(),
            cwd.join().unwrap().unwrap_or_default(),
        )
    });
    let mut paths = BTreeMap::new();
    let mut current = None;
    for line in cwd.lines() {
        if let Some(pid) = line.strip_prefix('p') {
            current = pid.parse::<u32>().ok();
        } else if let (Some(pid), Some(path)) = (current, line.strip_prefix('n')) {
            if path.starts_with('/') {
                paths.insert(pid, path);
            }
        }
    }
    let processes: BTreeMap<_, _> = stats
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim().split_once(char::is_whitespace)?;
            Some((pid.parse::<u32>().ok()?, rest))
        })
        .collect();
    for row in &mut rows {
        let pid = row.pid.unwrap();
        if let Some(stat) = processes.get(&pid) {
            detect::stats(row, stat);
        }
        if let Some(path) = paths.get(&pid) {
            row.path = Some(path.to_string());
            row.project = Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned());
        }
        row.can_stop &= !containers::helper(&row.process);
        detect::framework(row);
    }
    Ok(rows)
}

pub fn scan(include_all: bool) -> Result<Vec<PortEntry>, String> {
    thread::scope(|scope| {
        let docker = scope.spawn(containers::docker);
        let podman = scope.spawn(containers::podman);
        let mut rows = local(include_all)?;
        containers::merge(
            &mut rows,
            "Docker",
            &docker.join().unwrap().unwrap_or_default(),
        );
        containers::merge(
            &mut rows,
            "Podman",
            &podman.join().unwrap().unwrap_or_default(),
        );
        rows.sort_by_key(|r| r.port);
        Ok(rows)
    })
}

// Never signal a process group, a VM helper or an unrelated PID after a rebind.
#[cfg(unix)]
pub fn terminate(pid: u32, port: u16) -> Result<(), String> {
    if !(2..=i32::MAX as u32).contains(&pid) || pid == process::id() || port == 0 {
        return Err("Invalid process or port".into());
    }
    let identity = || output("ps", &["-p", &pid.to_string(), "-o", "lstart=,comm="]);
    let owner = || {
        local(true).map(|rows| {
            rows.into_iter()
                .any(|r| r.pid == Some(pid) && r.port == port && r.can_stop)
        })
    };
    let signal = |sig| {
        // SAFETY: pid is positive, bounded and belongs to a verified listener.
        if unsafe { libc::kill(pid as i32, sig) } != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    };
    let start = identity()?;
    if start.trim().is_empty() || !owner()? || identity()? != start {
        return Err("Cannot stop this listener or its owner changed".into());
    }
    signal(libc::SIGTERM)?;
    thread::sleep(Duration::from_secs(3));
    if owner()? && identity()? == start {
        signal(libc::SIGKILL)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_sockets_keep_widest_scope_and_guard_owners() {
        let data = "p42\ncnode\nu501\nf3\nn127.0.0.2:3000\nf4\nn[::]:3000\np43\ncgvproxy\nu501\nn[::1]:5000\np44\ncother\nu502\nn*:7000\np45\ncrapportd\nu501\nn*:8000";
        let rows = listeners(data, 501, false);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].exposed);
        assert!(!rows[1].exposed);
        assert!(!rows[1].can_stop && !rows[2].can_stop);
        assert_eq!(listeners(data, 501, true).len(), 4);
        assert!(!exposed("127.0.0.2") && !exposed("::ffff:127.0.0.1"));
    }

    #[test]
    fn rejects_group_and_system_pids() {
        for pid in [0, 1, u32::MAX, process::id()] {
            assert!(terminate(pid, 80).is_err());
        }
    }
}
