use portbar_core::{scan, terminate, PortEntry};
use std::{
    env,
    io::{self, IsTerminal, Write},
    process::ExitCode,
    thread,
    time::Duration,
};

const HELP: &str = "Inspect local TCP listeners and published container ports.

Usage: portbar-cli [--all] [--watch] [--json]
       portbar-cli kill <port>
       portbar-cli --help | --version

  --all    Include system and helper processes
  --watch  Refresh every three seconds (Ctrl+C to stop)
  --json   Write one JSON array per scan
  kill     Stop one local process after confirmation";

#[derive(Debug, Default, PartialEq)]
struct Options {
    all: bool,
    watch: bool,
    json: bool,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    for arg in args {
        match arg.as_str() {
            "--all" => opts.all = true,
            "--watch" => opts.watch = true,
            "--json" => opts.json = true,
            _ => return Err(format!("Unexpected argument {arg:?}\n{HELP}")),
        }
    }
    Ok(opts)
}

// Process and project names can contain terminal control sequences.
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

fn table(rows: &[PortEntry], out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "{:<13} {:<8} {:<8} {:<13} {:<10} OWNER / PROJECT",
        "PORT", "BIND", "PID", "TYPE", "STATE"
    )?;
    for row in rows {
        let mut port = row.port.to_string();
        let owner = if let Some(c) = &row.container {
            port.push_str(&format!("->{}", c.port));
            format!("{}  {}  {}", c.runtime, c.name, c.image)
        } else {
            format!("{}  {}", row.process, row.project.as_deref().unwrap_or(""))
        };
        writeln!(
            out,
            "{:<13} {:<8} {:<8} {:<13} {:<10} {}",
            port,
            if row.exposed { "network" } else { "local" },
            row.pid.map_or_else(|| "-".into(), |pid| pid.to_string()),
            row.framework,
            row.health,
            clean(owner.trim_end()),
        )?;
    }
    Ok(())
}

fn select_owner(rows: &[PortEntry], port: u16) -> Result<(u32, &str), String> {
    let mut matches = rows.iter().filter(|row| row.port == port);
    let row = matches
        .next()
        .ok_or_else(|| format!("Nothing listens on :{port}"))?;
    if matches.next().is_some() {
        return Err(format!(
            "Multiple listeners on :{port}. Select a process in PortBar."
        ));
    }
    if let Some(pid) = row.pid.filter(|_| row.can_stop && row.container.is_none()) {
        Ok((pid, &row.process))
    } else {
        Err(format!(
            "Cannot stop a container or protected process on :{port}"
        ))
    }
}

fn kill(value: &str) -> Result<(), String> {
    let port = value
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or("Expected a port from 1 to 65535")?;
    let rows = scan(true)?;
    let (pid, process) = select_owner(&rows, port)?;
    if !io::stdin().is_terminal() {
        return Err("Confirmation requires an interactive terminal".into());
    }
    eprint!("Stop {} (PID {pid}) on :{port}? [y/N] ", clean(process));
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|e| e.to_string())?;
    if matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        terminate(pid, port)?;
        println!("Stopped PID {pid} on :{port}");
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--version" || flag == "-V" => {
            println!("portbar-cli {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        [command, port] if command == "kill" => return kill(port),
        _ => {}
    }
    let opts = options(&args)?;
    let mut stdout = io::stdout().lock();
    loop {
        let rows = scan(opts.all)?;
        let result = if opts.json {
            let json = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
            writeln!(stdout, "{json}")
        } else {
            if opts.watch && stdout.is_terminal() {
                write!(stdout, "\x1b[2J\x1b[H").map_err(|e| e.to_string())?;
            }
            table(&rows, &mut stdout)
        };
        if let Err(err) = result.and_then(|_| stdout.flush()) {
            return if err.kind() == io::ErrorKind::BrokenPipe {
                Ok(())
            } else {
                Err(err.to_string())
            };
        }
        if !opts.watch {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(3));
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("portbar-cli: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_supports_json_and_rejects_unknown_flags() {
        assert_eq!(
            options(&["--watch".into(), "--json".into()]).unwrap(),
            Options {
                watch: true,
                json: true,
                all: false
            }
        );
        assert!(options(&["--stop".into()]).is_err());
        assert!(kill("0").is_err());
    }

    #[test]
    fn only_stop_unique_owned_listeners() {
        let mut rows = vec![PortEntry {
            pid: Some(42),
            port: 8080,
            can_stop: true,
            ..Default::default()
        }];
        assert_eq!(select_owner(&rows, 8080).unwrap().0, 42);
        rows.push(PortEntry {
            port: 8080,
            ..Default::default()
        });
        assert!(select_owner(&rows, 8080).is_err());
        assert!(select_owner(&rows[1..], 8080).is_err());
    }

    #[test]
    fn print_container_mapping_without_control_codes() {
        let row = PortEntry {
            port: 8080,
            container: Some(portbar_core::Container {
                id: String::new(),
                runtime: "Podman".into(),
                name: "web".into(),
                image: "nginx:alpine\x1b".into(),
                port: 80,
            }),
            ..Default::default()
        };
        let mut buf = Vec::new();
        table(&[row], &mut buf).unwrap();
        let output = String::from_utf8(buf).unwrap();
        assert!(output.contains("8080->80") && output.contains("Podman  web  nginx:alpine"));
        assert!(!output.contains('\x1b'));
    }
}
