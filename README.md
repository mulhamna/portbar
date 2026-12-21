<p align="center"><img src="docs/img/logo.png" alt="PortBar" width="96"></p>

# PortBar

Find which process or container owns a local TCP port. PortBar runs in the macOS menu bar or Linux system tray. The optional `portbar-cli` uses the same Rust scanner in a terminal, including over SSH.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/portbar-dark.png">
    <img src="docs/img/portbar.png" alt="All view showing host processes, Redis on Podman, and nginx and PostgreSQL on Docker" width="940">
  </picture>
</p>

The screenshots use fictional services and process IDs. In this example, Docker forwards host port **8080** to port **80** in `edge-proxy`.

## Install

This branch introduces the Rust desktop and CLI packages. Use the [source builds](#build-from-source) until a release includes the new packages.

| Platform | Desktop | CLI |
| --- | --- | --- |
| macOS 14+ on Apple Silicon or Intel | Homebrew cask or universal DMG | Homebrew formula or universal archive |
| Linux x86_64 with Ubuntu 24.04 as the build baseline | DEB or Homebrew cask with system libraries | Homebrew formula or Linux archive |

### Homebrew

Use a recent Homebrew with [Linux cask support](https://docs.brew.sh/Cask-Cookbook) for the Linux desktop. Install either package independently.

```sh
brew tap mulhamna/tap
brew install --cask portbar
brew install portbar-cli
```

On macOS, open PortBar from Applications. On Linux, launch `portbar` in a graphical session. The Linux cask supplies the executable. Install the desktop libraries first. On Ubuntu 24.04, run the following command.

```sh
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0t64 libayatana-appindicator3-1 libxdo3 xdg-utils
```

Update the desktop with `brew upgrade --cask portbar` and the CLI with `brew upgrade portbar-cli`.

### Direct download

Download the appropriate file and SHA256SUMS from [Releases](https://github.com/mulhamna/portbar/releases). Check its SHA-256 before installation.

- **macOS** — Open the DMG and drag PortBar into Applications. Builds lack Apple notarization. Review the source or build locally if macOS blocks the app.
- **Linux** — Install the downloaded package with `sudo apt install ./portbar_<version>_amd64.deb`, replacing `<version>` with the release number. The DEB includes a desktop entry.
- **Terminal** — Extract the appropriate `portbar-cli` archive into a directory on your PATH. On Linux, install `lsof` and `procps` first.

## Desktop

| Control | Behavior |
| --- | --- |
| Filtered / All / Containers | Hide common background processes, include all visible listeners, or show published TCP mappings |
| Search (⌘F or Ctrl+F) | Match ports, PIDs, processes, paths, frameworks, runtime names and images |
| Watching | Refresh every three seconds. Pause to inspect a snapshot. |
| Actions | Open a likely web service on localhost, copy the host port, or confirm stopping an eligible process |
| Settings | Choose System, Light or Dark, customize the header and tray, and configure startup behavior and notifications |
| Menu bar / Tray | Show an icon alone, an icon with a count, a boxed count, or a bolt and count in one badge. On macOS, choose Custom for a short label or emoji in either icon mode. |
| Table columns | Select columns from Available and use the arrows to reorder them. Port and Actions stay enabled. |
| Tray menu | Show PortBar, toggle watch, refresh, open settings or quit |

Scroll wide tables with the trackpad, drag the table, use Shift + wheel, or click the footer arrows. Settings apply immediately. Click outside the panel or press Escape to close it.

Closing the window hides it on macOS and minimizes it on Linux. Use **Quit** to exit. Linux tray support depends on your desktop environment. PortBar remembers window size, theme, icons and toolbar style. On first launch it imports compatible macOS preferences, including column order.

### Customize the desktop

Choose **Settings → Menu bar → Bolt + count** to put the bolt and the live count in one badge. Choose **Icon only** to hide the count.

<img src="docs/img/menu-bar.png" alt="Four menu bar layouts with a preview of the bolt and seven ports in one badge" width="690">

<details>
<summary>Choose and reorder table columns</summary>

Open **Settings → Table columns**. Select **CPU**, **Memory**, **Mem %** or **PID** under **Available**. Use the arrows under **In table** to move a column. **Restore defaults** resets the layout.

<img src="docs/img/table-columns.png" alt="Dark mode column editor showing eight active columns and four available columns" width="690">

</details>

## CLI

```sh
portbar-cli
portbar-cli --all
portbar-cli --watch
portbar-cli --all --json
portbar-cli --watch --json
portbar-cli kill 3000
```

JSON mode writes one array per scan. Each container row includes the host `port` and a `container` object with `runtime`, `name`, `image` and internal `port`. JSON can include local project paths. Review it before sharing.

Both interfaces verify the listener again before sending SIGTERM. After three seconds, PortBar sends SIGKILL only if the same process still owns the port. The CLI requires a terminal confirmation and refuses ambiguous ports. PortBar targets a single owned PID and excludes known runtime helpers. Manage container lifecycles through Docker or Podman.

## Reading the results

- In **All**, **Runtime** distinguishes Host processes from Docker and Podman mappings. In other views the runtime appears under the container name. Docker-compatible runtimes such as Kiri appear as Docker.
- **Type** identifies the framework, service or process category. PortBar uses TCP service or Container when it cannot identify a more specific type.
- **Local** means a loopback binding. **Network** means a wildcard or non-loopback address. Firewall rules and routing still determine reachability.
- A stripe groups rows that share a project directory or container. Health describes process state. A green dot does not guarantee a successful application response.
- **Container** rows show host → container port, runtime, container name and image. PortBar leaves PID and usage blank to avoid attributing a shared VM's resources to one service.
- PortBar reads `lsof` and `ps` with your permissions. Missing process metadata and system restrictions can limit results. Framework detection uses executable names, package.json dependencies and image names.
- Docker detection uses the active local Unix socket. Podman detection uses the default loopback machine connection on macOS and local mode on Linux. Unavailable runtimes, remote connections and unpublished container ports may leave no mapping. PortBar never starts a VM.
- The desktop checks GitHub Releases for updates on startup. Scanning runs locally. The CLI works without the desktop or an update check.

## Build from source

Install stable Rust and Cargo. The CLI needs no desktop toolchain.

```sh
cargo run --locked -p portbar-cli -- --all
cargo build --locked --release -p portbar-cli
```

For the desktop, install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Use Apple Command Line Tools on macOS. On Ubuntu 24.04, install the following packages.

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libxdo-dev libssl-dev lsof procps xdg-utils
```

Use Node.js 22.18+ for the UI tests and npm for packaging. Tauri embeds the HTML, CSS and JavaScript directly.

```sh
make run
make cli ARGS="--watch"
make check
make smoke
```

To package locally, install both Apple targets on macOS with `rustup target add aarch64-apple-darwin x86_64-apple-darwin`. Run `make bundle` on each build host. Find the artifacts in `build/release/`.

## Continuous integration

[GitHub Actions](https://github.com/mulhamna/portbar/actions/workflows/ci.yml) runs five checks for pull requests to `main` and pushes to `main`.

| Check | Runners | Scope |
| --- | --- | --- |
| Formatting, UI model and packaging scripts | Ubuntu 24.04 | Rust formatting, frontend syntax, UI model tests with coverage, ShellCheck and Ruby syntax |
| Scanner and standalone CLI | macOS 15 and Ubuntu 24.04 | Clippy, core and CLI tests, CLI build without desktop libraries, loopback listener and simulated Docker and Podman mappings |
| Tauri desktop | macOS 15 and Ubuntu 24.04 | Clippy, desktop tests and a build with the frontend embedded |

Run `make check` and `make smoke` for local development. The coverage report measures `ui/model.js`. Native tray behavior and package installation still need manual checks.

## License

[MIT](LICENSE)
