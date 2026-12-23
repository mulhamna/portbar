use super::PortEntry;
#[cfg(any(unix, test))]
use std::path::Path;
#[cfg(unix)]
use std::{
    fs::OpenOptions,
    io::{BufReader, Read},
    os::unix::fs::OpenOptionsExt,
};

pub fn hidden(name: &str) -> bool {
    matches!(
        name,
        "System"
            | "svchost"
            | "lsass"
            | "services"
            | "wininit"
            | "rapportd"
            | "ARDAgent"
            | "Electron"
            | "Postman"
            | "systemd"
            | "systemd-resolve"
            | "cupsd"
            | "avahi-daemon"
    ) || ["com.apple.", "ControlCe", "language_", "figma_age"]
        .iter()
        .any(|p| name.starts_with(p))
}

#[cfg(any(unix, test))]
fn elapsed(raw: &str) -> Option<u64> {
    let (days, time) = raw.split_once('-').unwrap_or(("0", raw));
    let clock = time
        .split(':')
        .try_fold(0u64, |n, t| n.checked_mul(60)?.checked_add(t.parse().ok()?))?;
    days.parse::<u64>()
        .ok()?
        .checked_mul(86400)?
        .checked_add(clock)
}

#[cfg(any(unix, test))]
pub fn stats(row: &mut PortEntry, line: &str) {
    let mut rest = line;
    let mut field = || {
        let (value, tail) = rest
            .trim_start()
            .split_once(char::is_whitespace)
            .unwrap_or(("", ""));
        rest = tail;
        value
    };
    let ppid = field();
    let state = field();
    row.cpu = field().parse().ok();
    row.rss_kb = field().parse().ok();
    row.memory_percent = field().parse().ok();
    row.uptime = elapsed(field()).unwrap_or_default();
    if let Some(name) = Path::new(rest.trim()).file_name() {
        row.process = name.to_string_lossy().into_owned();
    }
    row.health = if state.contains('Z') {
        "zombie"
    } else if ppid == "1" && matches!(row.process.as_str(), "node" | "ruby" | "python" | "python3")
    {
        "orphaned"
    } else {
        "healthy"
    }
    .into();
}

#[cfg(windows)]
fn package(_: &str) -> Option<&'static str> {
    // Windows exposes the executable path, not a reliable project directory.
    None
}

#[cfg(unix)]
fn package(path: &str) -> Option<&'static str> {
    // A listener can have an arbitrary working directory, including a FIFO named package.json.
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(Path::new(path).join("package.json"))
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let json: serde_json::Value =
        serde_json::from_reader(BufReader::new(file.take(1 << 20))).ok()?;
    [
        ("next", "Next.js"),
        ("vite", "Vite"),
        ("@angular/core", "Angular"),
        ("express", "Express"),
        ("@remix-run/node", "Remix"),
        ("astro", "Astro"),
        ("nuxt", "Nuxt"),
    ]
    .into_iter()
    .find_map(|(key, label)| {
        ["dependencies", "devDependencies"]
            .iter()
            .any(|&group| json[group].get(key).is_some())
            .then_some(label)
    })
}

fn process_type(name: &str) -> &'static str {
    match name {
        "system" | "svchost" | "services" | "lsass" | "wininit" | "rapportd" | "controlcenter"
        | "controlce" | "launchd" | "systemd" | "avahi-daemon" => "System service",
        n if n.starts_with("com.apple.") => "System service",
        "ardagent" | "screensharingd" | "xrdp" | "x11vnc" => "Remote desktop",
        "cupsd" => "Printing",
        "ssh" | "docker-proxy" | "gvproxy" | "rootlessport" | "vpnkit" => "Port forwarder",
        "docker" | "dockerd" | "com.docker.backend" | "com.docke" | "podman" | "kiri"
        | "containerd" => "Container runtime",
        "code" | "code helper" | "zed" | "cursor" | "nvim" | "emacs" => "Editor",
        "codex" | "claude" | "opencode" => "Developer agent",
        "agent-server" => "Agent",
        "electron" | "figma_agent" | "figma_age" => "Desktop app",
        "postman" | "insomnia" => "API client",
        n if n.starts_with("language_") || n.ends_with("-language-server") => "Language server",
        _ => "TCP service",
    }
}

pub fn framework(row: &mut PortEntry) {
    let (name, port) = match &row.container {
        Some(c) => (c.image.as_str(), c.port),
        None => (row.process.as_str(), row.port),
    };
    let name = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .split([':', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let label = match name.as_str() {
        "postgres" | "postgresql" | "postgis" | "postmaster" => "PostgreSQL",
        "redis" | "redis-server" | "redis-stack" => "Redis",
        "valkey" | "valkey-server" => "Valkey",
        "memcached" => "Memcached",
        "mongo" | "mongod" | "mongodb" => "MongoDB",
        "rabbitmq" | "rabbitmq-server" => "RabbitMQ",
        "kafka" | "cp-kafka" => "Kafka",
        "localstack" => "LocalStack",
        "nginx" => "nginx",
        "httpd" | "apache2" => "Apache HTTP",
        "caddy" => "Caddy",
        "traefik" => "Traefik",
        "grafana" | "grafana-server" => "Grafana",
        "prometheus" => "Prometheus",
        "mysql" | "mysqld" => "MySQL",
        "mariadb" | "mariadbd" => "MariaDB",
        "sshd" | "openssh-server" => "SSH",
        "named" | "dnsmasq" | "coredns" | "systemd-resolve" | "systemd-resolved" => "DNS",
        "java" | "openjdk" | "eclipse-temurin" => "Java",
        "dotnet" | "aspnet" => ".NET",
        "php" => "PHP",
        "php-fpm" => "FastCGI",
        "gunicorn" => "Gunicorn",
        "python" | "python3" => "Python",
        n if n
            .strip_prefix("python3.")
            .is_some_and(|v| v.parse::<u16>().is_ok()) =>
        {
            "Python"
        }
        "ruby" => "Ruby",
        "django" | "manage.py" => "Django",
        "uvicorn" | "fastapi" => "FastAPI",
        "flask" => "Flask",
        "puma" | "rails" => "Rails",
        "vite" => "Vite",
        n if n.starts_with("next-server") => "Next.js",
        "node" | "nodejs" | "bun" | "deno" => {
            row.path
                .as_deref()
                .and_then(package)
                .unwrap_or(match name.as_str() {
                    "bun" => "Bun",
                    "deno" => "Deno",
                    _ => "Node.js",
                })
        }
        _ if row.container.is_some() => "Container",
        _ => process_type(&name),
    };
    row.framework = label.to_owned();
    row.web = match label {
        "TCP service" | "Container" | "Node.js" | "Python" | "Ruby" | "Bun" | "Deno" | "Java"
        | ".NET" | "PHP" | "Port forwarder" => {
            matches!(port, 80 | 443 | 3000..=5999 | 8000..=8999)
        }
        "Next.js" | "Vite" | "Angular" | "Express" | "Remix" | "Astro" | "Nuxt" | "Django"
        | "FastAPI" | "Flask" | "Rails" | "Gunicorn" | "nginx" | "Apache HTTP" | "Caddy"
        | "Traefik" | "Grafana" | "Prometheus" | "LocalStack" => true,
        _ => false,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_paths_and_elapsed() {
        let mut row = PortEntry::default();
        stats(
            &mut row,
            "  1 Ss   0.0 2112 0.0 12-07:41:02 /Applications/My App/Contents/MacOS/My App",
        );
        assert_eq!(row.process, "My App");
        assert_eq!(row.uptime, 1_064_462);
        assert_eq!(row.rss_kb, Some(2112));
        stats(&mut row, "1 S 2.4 145408 0.9 04:12:33 /usr/local/bin/node");
        assert_eq!(row.health, "orphaned");
        assert_eq!(row.cpu, Some(2.4));
        assert_eq!(row.uptime, 15_153);
        stats(&mut row, "1 Z 0.0 0 0.0 00:11 node");
        assert_eq!(row.health, "zombie");
    }

    #[test]
    fn classify_processes_without_assuming_every_service_is_http() {
        for (process, port, label, web) in [
            ("ControlCenter", 5000, "System service", false),
            ("systemd-resolved", 53, "DNS", false),
            ("python3.12", 8000, "Python", true),
            ("mysqld", 3306, "MySQL", false),
            ("httpd", 9000, "Apache HTTP", true),
            ("custom", 8080, "TCP service", true),
            ("custom", 9999, "TCP service", false),
        ] {
            let mut row = PortEntry {
                process: process.into(),
                port,
                ..Default::default()
            };
            framework(&mut row);
            assert_eq!(row.framework, label);
            assert_eq!(row.web, web);
        }
    }

    #[test]
    fn classify_images_by_repository_and_internal_port() {
        for (image, port, label, web) in [
            ("registry:5000/team/grafana:latest", 9000, "Grafana", true),
            ("team/custom:1", 8080, "Container", true),
            ("team/custom:1", 9000, "Container", false),
        ] {
            let mut row = PortEntry {
                process: "Docker".into(),
                port: 3000,
                container: Some(crate::Container {
                    id: String::new(),
                    name: "example".into(),
                    runtime: "Docker".into(),
                    image: image.into(),
                    port,
                }),
                ..Default::default()
            };
            framework(&mut row);
            assert_eq!(row.framework, label);
            assert_eq!(row.web, web);
        }
    }
}
