use super::{detect, exposed, run, Container, PortEntry};
#[cfg(unix)]
use std::path::PathBuf;
use std::{collections::BTreeMap, env, process::Command};

const FORMAT: &str = "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Ports}}";

#[cfg(windows)]
fn cli(tool: &str) -> Command {
    Command::new(tool)
}

#[cfg(unix)]
fn cli(tool: &str) -> Command {
    let mut paths: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    if let Some(home) = env::var_os("HOME") {
        for dir in [".docker/bin", ".kiri/bin", ".local/bin"] {
            paths.push(PathBuf::from(&home).join(dir));
        }
    }
    paths.extend(
        [
            "/opt/homebrew/bin",
            "/usr/local/bin",
            "/opt/podman/bin",
            "/usr/bin",
        ]
        .map(PathBuf::from),
    );
    let mut cmd = Command::new(tool);
    if let Ok(path) = env::join_paths(paths) {
        cmd.env("PATH", path);
    }
    cmd
}

pub fn docker() -> Result<String, String> {
    list(docker_client()?)
}

fn docker_client() -> Result<Option<Command>, String> {
    // Inspect local context metadata before allowing the client to contact a daemon.
    let endpoint = match (env::var("DOCKER_CONTEXT"), env::var("DOCKER_HOST")) {
        (Err(_), Ok(host)) if !host.is_empty() => host,
        _ => {
            let mut inspect = cli("docker");
            inspect.args([
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ]);
            run(inspect)?.trim().to_owned()
        }
    };
    #[cfg(windows)]
    if !local_pipe(&endpoint) {
        return Ok(None);
    }
    #[cfg(unix)]
    let socket = endpoint.strip_prefix("unix://").map(PathBuf::from);
    #[cfg(unix)]
    if !socket.is_some_and(|path| {
        path.is_absolute() && !path.canonicalize().unwrap_or(path).ends_with("podman.sock")
    }) {
        return Ok(None);
    }
    let mut cmd = cli("docker");
    cmd.env_remove("DOCKER_CONTEXT")
        .env_remove("DOCKER_HOST")
        .args(["--host", &endpoint]);
    Ok(Some(cmd))
}

#[cfg(any(windows, test))]
fn local_pipe(endpoint: &str) -> bool {
    matches!(
        endpoint,
        "npipe:////./pipe/docker_engine"
            | "npipe:////./pipe/dockerDesktopLinuxEngine"
            | "npipe:////./pipe/dockerDesktopWindowsEngine"
    )
}

#[cfg(any(windows, target_os = "macos", test))]
fn machine(connections: &str) -> Option<&str> {
    connections.lines().find_map(|line| {
        let mut fields = line.split('\t');
        let name = fields.next()?;
        let uri = fields.next()?;
        if fields.next()? != "true" || name.is_empty() {
            return None;
        }
        let local = uri
            .strip_prefix("ssh://")?
            .split('/')
            .next()?
            .rsplit('@')
            .next()?
            .parse::<std::net::SocketAddr>()
            .ok()?
            .ip()
            .is_loopback();
        local.then_some(name)
    })
}

pub fn podman() -> Result<String, String> {
    list(podman_client()?)
}

fn podman_client() -> Result<Option<Command>, String> {
    if env::var_os("CONTAINER_HOST").is_some() || env::var_os("CONTAINER_CONNECTION").is_some() {
        return Ok(None);
    }
    let mut cmd = cli("podman");
    #[cfg(any(windows, target_os = "macos"))]
    {
        let mut list = cli("podman");
        list.args([
            "system",
            "connection",
            "list",
            "--format",
            "{{.Name}}\t{{.URI}}\t{{.Default}}",
        ]);
        let connections = run(list)?;
        let Some(name) = machine(&connections) else {
            return Ok(None);
        };
        cmd.args(["--connection", name]);
    }
    #[cfg(target_os = "linux")]
    cmd.arg("--remote=false");
    Ok(Some(cmd))
}

fn list(client: Option<Command>) -> Result<String, String> {
    let Some(mut cmd) = client else {
        return Ok(String::new());
    };
    cmd.args(["ps", "--no-trunc", "--format", FORMAT]);
    run(cmd)
}

pub fn stop_container(runtime: &str, id: &str, port: u16) -> Result<(), String> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid container ID".into());
    }
    let client = match runtime {
        "Docker" => docker_client,
        "Podman" => podman_client,
        _ => return Err("Unknown container runtime".into()),
    };
    let check = client()?.ok_or("Local container runtime unavailable")?;
    let mut stop = cli(check.get_program().to_str().ok_or("Invalid runtime")?);
    stop.args(check.get_args());
    for (key, value) in check.get_envs() {
        if let Some(value) = value {
            stop.env(key, value);
        } else {
            stop.env_remove(key);
        }
    }
    stop_verified(stop, runtime, id, port, &list(Some(check))?)
}

fn stop_verified(
    mut stop: Command,
    runtime: &str,
    id: &str,
    port: u16,
    snapshot: &str,
) -> Result<(), String> {
    let mut rows = Vec::new();
    merge(&mut rows, runtime, snapshot);
    if !rows
        .iter()
        .any(|r| r.port == port && r.container.as_ref().is_some_and(|c| c.id == id))
    {
        return Err("Container or published port changed. Refresh and try again.".into());
    }
    stop.args(["stop", id]);
    super::run_with_timeout(stop, std::time::Duration::from_secs(60)).map(|_| ())
}

pub fn helper(process: &str) -> bool {
    let name = process.to_ascii_lowercase();
    [
        "docker",
        "com.docke",
        "podman",
        "gvproxy",
        "rootless",
        "slirp4net",
        "pasta",
        "vpnkit",
        "containerd",
        "conmon",
        "qemu",
        "krunkit",
        "kiri",
        "virtiofs",
        "lima",
        "ssh.sock [mux]", // Lima's shared SSH connection, which also carries Colima's docker.sock.
        "vfkit",
        "wsl",
        "vmmem",
        "vmcompute",
        "com.apple.virtualization",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
}

fn range(raw: &str) -> Option<std::ops::RangeInclusive<u16>> {
    let (start, end) = raw.split_once('-').unwrap_or((raw, raw));
    let start: u16 = start.parse().ok()?;
    let end: u16 = end.parse().ok()?;
    (start > 0 && start <= end).then_some(start..=end)
}

pub fn merge(rows: &mut Vec<PortEntry>, runtime: &str, raw: &str) {
    // Published ports can exist without a host listener (e.g. Linux DNAT).
    let mut published = BTreeMap::new();
    for line in raw.lines() {
        let mut fields = line.splitn(4, '\t');
        let (Some(id), Some(name), Some(image), Some(ports)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        for pair in ports.split(',') {
            let Some((host, target)) = pair
                .trim()
                .strip_suffix("/tcp")
                .and_then(|v| v.split_once("->"))
            else {
                continue;
            };
            let Some((addr, public)) = host.rsplit_once(':') else {
                continue;
            };
            let addr = addr.trim_matches(['[', ']']);
            let (Some(public), Some(internal)) = (range(public), range(target)) else {
                continue;
            };
            if public.len() != internal.len() {
                continue;
            }
            for (port, target) in public.zip(internal) {
                let address = published
                    .entry((id, name, image, port, target))
                    .or_insert(addr);
                if exposed(addr) {
                    *address = addr;
                }
            }
        }
    }
    if published.is_empty() {
        return;
    }
    let ports: std::collections::BTreeSet<_> = published.keys().map(|k| k.3).collect();
    rows.retain(|row| {
        row.container.is_some() || !ports.contains(&row.port) || !helper(&row.process)
    });
    for ((id, name, image, port, target), address) in published {
        let mut row = PortEntry {
            port,
            process: runtime.into(),
            address: address.into(),
            exposed: exposed(address),
            health: "healthy".into(),
            container: Some(Container {
                id: id.into(),
                runtime: runtime.into(),
                name: name.into(),
                image: image.into(),
                port: target,
            }),
            ..Default::default()
        };
        detect::framework(&mut row);
        rows.push(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn stop_targets_only_the_selected_running_mapping() {
        let id = "a".repeat(64);
        let snapshot = format!("{id}\tweb\tnginx\t127.0.0.1:8080->80/tcp");
        let client = || {
            let mut cmd = Command::new("sh");
            cmd.args(["-c", r#"test "$1" = stop && test "$2" = "$0""#, &id]);
            cmd
        };
        assert!(stop_verified(client(), "Docker", &id, 8080, &snapshot).is_ok());
        assert!(stop_verified(client(), "Docker", &id, 8081, &snapshot).is_err());
        assert!(stop_verified(client(), "Podman", &"b".repeat(64), 8080, &snapshot).is_err());
        assert!(stop_container("Docker", "--all", 8080).is_err());
    }

    #[test]
    fn docker_desktop_uses_local_pipes_only() {
        assert!(local_pipe("npipe:////./pipe/dockerDesktopLinuxEngine"));
        assert!(local_pipe("npipe:////./pipe/docker_engine"));
        assert!(!local_pipe("npipe:////server/pipe/docker_engine"));
        assert!(!local_pipe("tcp://localhost:2375"));
        assert!(helper("wslrelay"));
        assert!(helper("ssh.sock [mux]"));
        assert!(!helper("ssh"));
    }

    #[test]
    fn only_default_loopback_machine() {
        assert_eq!(
            machine("vm\tssh://u@127.0.0.1:5001/run/podman.sock\ttrue"),
            Some("vm")
        );
        assert!(
            machine("vm\tssh://u@127.0.0.1:5001/x\tfalse\nprod\tssh://u@10.1.2.3:22/x\ttrue")
                .is_none()
        );
    }

    #[test]
    fn published_tcp_only_and_no_host_pid_required() {
        let mut rows = vec![];
        merge(
            &mut rows,
            "Docker",
            "fixture\tdb\tpostgres:17\t0.0.0.0:15432->5432/tcp, [::]:15432->5432/tcp, 6379/tcp, :::53->53/udp",
        );
        merge(
            &mut rows,
            "Podman",
            "fixture\tweb\tnginx\t127.0.0.1:8080-8081->80-81/tcp",
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].framework, "PostgreSQL");
        assert!(rows[0].exposed && !rows[0].can_stop && rows[0].pid.is_none());
        assert!(!rows[1].exposed);
        assert_eq!(rows[2].container.as_ref().unwrap().port, 81);
    }

    #[test]
    fn replace_proxy_but_preserve_another_interface() {
        let mut rows = super::super::listeners(
            "p41\ncdocker-proxy\nu501\nn127.0.0.1:3000\np42\ncnode\nu501\nn[::1]:3000",
            501,
            false,
        );
        merge(
            &mut rows,
            "Docker",
            "fixture\tweb\tnginx:alpine\t127.0.0.1:3000->80/tcp",
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].process, "node");
        assert_eq!(rows[1].address, "127.0.0.1");
        assert!(rows[1].web && !rows[1].can_stop);
    }
}
