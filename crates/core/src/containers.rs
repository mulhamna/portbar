use super::{detect, exposed, run, Container, PortEntry};
#[cfg(unix)]
use std::path::PathBuf;
use std::{collections::BTreeMap, env, process::Command};

const FORMAT: &str = "{{.Names}}\t{{.Image}}\t{{.Ports}}";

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
        return Ok(String::new());
    }
    #[cfg(unix)]
    let socket = endpoint.strip_prefix("unix://").map(PathBuf::from);
    #[cfg(unix)]
    if !socket.is_some_and(|path| {
        path.is_absolute() && !path.canonicalize().unwrap_or(path).ends_with("podman.sock")
    }) {
        return Ok(String::new());
    }
    let mut cmd = cli("docker");
    cmd.env_remove("DOCKER_CONTEXT")
        .env_remove("DOCKER_HOST")
        .args(["--host", &endpoint, "ps", "--format", FORMAT]);
    run(cmd)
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
    if env::var_os("CONTAINER_HOST").is_some() || env::var_os("CONTAINER_CONNECTION").is_some() {
        return Ok(String::new());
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
            return Ok(String::new());
        };
        cmd.args(["--connection", name]);
    }
    #[cfg(target_os = "linux")]
    cmd.arg("--remote=false");
    cmd.args(["ps", "--format", FORMAT]);
    run(cmd)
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
        let mut fields = line.splitn(3, '\t');
        let (Some(name), Some(image), Some(ports)) = (fields.next(), fields.next(), fields.next())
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
                let address = published.entry((name, image, port, target)).or_insert(addr);
                if exposed(addr) {
                    *address = addr;
                }
            }
        }
    }
    if published.is_empty() {
        return;
    }
    let ports: std::collections::BTreeSet<_> = published.keys().map(|k| k.2).collect();
    rows.retain(|row| {
        row.container.is_some() || !ports.contains(&row.port) || !helper(&row.process)
    });
    for ((name, image, port, target), address) in published {
        let mut row = PortEntry {
            port,
            process: runtime.into(),
            address: address.into(),
            exposed: exposed(address),
            health: "healthy".into(),
            container: Some(Container {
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
    #[test]
    fn docker_desktop_uses_local_pipes_only() {
        assert!(local_pipe("npipe:////./pipe/dockerDesktopLinuxEngine"));
        assert!(local_pipe("npipe:////./pipe/docker_engine"));
        assert!(!local_pipe("npipe:////server/pipe/docker_engine"));
        assert!(!local_pipe("tcp://localhost:2375"));
        assert!(helper("wslrelay"));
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
            "db\tpostgres:17\t0.0.0.0:15432->5432/tcp, [::]:15432->5432/tcp, 6379/tcp, :::53->53/udp",
        );
        merge(
            &mut rows,
            "Podman",
            "web\tnginx\t127.0.0.1:8080-8081->80-81/tcp",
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
            "web\tnginx:alpine\t127.0.0.1:3000->80/tcp",
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].process, "node");
        assert_eq!(rows[1].address, "127.0.0.1");
        assert!(rows[1].web && !rows[1].can_stop);
    }
}
