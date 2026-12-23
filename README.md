<p align="center"><img src="docs/img/logo.png" alt="PortBar" width="96"></p>

# PortBar

Find which process or container owns a local TCP port. PortBar runs in the macOS menu bar or the Linux and Windows system tray. The optional `portbar-cli` uses the same Rust scanner in a terminal, including over SSH.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/portbar-dark.png">
    <img src="docs/img/portbar.png" alt="All view showing host processes, Redis on Podman, and nginx and PostgreSQL on Docker" width="940">
  </picture>
</p>

The screenshots use fictional services and process IDs. In this example, Docker forwards host port **8080** to port **80** in `edge-proxy`.

## Install

**PortBar 4 migration.** The Rust workspace replaces the Swift app and Xcode project. Quit the previous app before upgrading. The desktop imports compatible settings on first launch. The Linux script installs a per-user binary instead of downloading a DEB.

The desktop and CLI install independently. The commands below require a release with the new packages and `SHA256SUMS`. For earlier releases, [build from source](#build-from-source).

| Platform | Desktop | CLI |
| --- | --- | --- |
| macOS 14+ on Apple Silicon or Intel | Homebrew cask or universal DMG | Homebrew formula or universal archive |
| Linux x86_64 and ARM64, Ubuntu 24.04 baseline | DEB, tar.gz or Homebrew cask | tar.gz or Homebrew formula |
| Windows x64 and ARM64 | NSIS setup EXE | ZIP with `portbar-cli.exe` |

### Install scripts

Download the script for your platform from the [latest release](https://github.com/mulhamna/portbar/releases/latest). Review the script before running it. Both installers check every selected package against the release checksums before installation.

**macOS and Linux** use Bash. Choose `desktop` (default), `cli` or `both`.

```sh
curl -fL https://github.com/mulhamna/portbar/releases/latest/download/install.sh -o install.sh
bash install.sh both --dry-run
bash install.sh both
```

The macOS installer copies the app to `/Applications`. The Linux desktop and both Unix CLIs use `~/.local/bin`. Add that directory to PATH or set `PORTBAR_BIN_DIR` before installation. Use `--version X.Y.Z` to select a specific release.

On Ubuntu 24.04, run `sudo apt install lsof procps` for the scanner. For the graphical app, install the [desktop libraries](#homebrew) as well. The portable installer does not run sudo or add a desktop entry. Choose the DEB for system integration.

**Windows** uses PowerShell. Choose `desktop` (default), `cli` or `both`.

```powershell
Invoke-WebRequest https://github.com/mulhamna/portbar/releases/latest/download/install.ps1 -OutFile install.ps1
.\install.ps1 -Component both -DryRun
.\install.ps1 -Component both
```

The installer opens the setup wizard and adds the CLI directory under `%LOCALAPPDATA%\Programs` to the user PATH. Open a new terminal to run `portbar-cli`. Use `-Version X.Y.Z` to pin a release. If script policy blocks execution, use the EXE and ZIP directly.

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
- **Linux** — Install the downloaded package with `sudo apt install ./portbar_<version>_amd64.deb`, replacing `<version>` with the release number. On ARM64 use the `_arm64.deb` package. The DEB includes a desktop entry.
- **Windows** — Run the matching `-setup.exe`. The desktop needs WebView2. These builds lack a code signing certificate.
- **Terminal** — Extract the appropriate `portbar-cli` archive into a directory on your PATH. On Linux, install `lsof` and `procps` first.

## Desktop

| Control | Behavior |
| --- | --- |
| Filtered / All / Containers | Hide common background processes, include all visible listeners, or show published TCP mappings |
| Search (⌘F or Ctrl+F) | Match ports, PIDs, processes, paths, frameworks, runtime names and images. Combine terms such as `podman cache` or use `:6379` for an exact host or container port. |
| Watching | Refresh every three seconds. Pause to inspect a snapshot. |
| Actions | Open a likely web service on localhost, copy the host port, or confirm stopping an eligible process or a mapped container |
| Settings | Choose System, Light or Dark, customize the header and tray, and configure startup behavior and notifications |
| Menu bar / Tray | Show an icon alone, an icon with a count, a boxed count, or a bolt and count in one badge. On macOS, choose Custom for a short label or emoji in either icon mode. |
| Table columns | Select columns from Available and use the arrows to reorder them. Port and Actions stay enabled. |
| Tray menu | Show PortBar, toggle watch, refresh, open settings or quit |

Scroll wide tables with the trackpad, drag the table, use Shift + wheel, or click the footer arrows. Settings apply immediately. Click outside the panel or press Escape to close it.

Closing the window hides it on macOS and Windows and minimizes it on Linux. Windows shows the count in the tooltip for the icon mode. Choose a badge for a visible count. Use **Quit** to exit. Linux tray support depends on your desktop environment. PortBar remembers window size, theme, icons and toolbar style. On first launch it imports compatible macOS preferences, including column order.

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

Choose **Edit columns** in the footer to drag a column by its header or hide an optional column with **×**. Choose **Done** to lock the layout. Restore hidden columns in Settings.

Both interfaces recheck listener ownership before stopping a process. On Unix, PortBar sends SIGTERM and waits three seconds before escalating to SIGKILL if the same process still owns the port. On Windows, PortBar uses a process handle and stops the process immediately after confirmation. Save work before stopping a process. The CLI requires a terminal confirmation and refuses ambiguous ports. PortBar targets a single owned PID and excludes known runtime helpers. In the desktop app, Stop on a container row targets its full container ID through Docker or Podman. This stops all ports on that container and can remove it if automatic removal is enabled.

## Reading the results

- In **All**, **Runtime** distinguishes Host processes from Docker and Podman mappings. In other views the runtime appears under the container name. Docker-compatible runtimes such as Kiri appear as Docker.
- **Type** identifies the framework, service or process category. PortBar uses TCP service or Container when it cannot identify a more specific type.
- **Local** means a loopback binding. **Network** means a wildcard or non-loopback address. Firewall rules and routing still determine reachability.
- A stripe groups rows that share a project directory or container. Health describes process state. A green dot does not guarantee a successful application response.
- **Container** rows show host → container port, runtime, container name and image. PortBar leaves PID and usage blank to avoid attributing a shared VM's resources to one service.
- On macOS and Linux, PortBar reads `lsof` and `ps` with your permissions. Windows uses the native IPv4 and IPv6 listener tables. It shows lifetime average CPU use where available and leaves the project directory blank. Missing process metadata and system restrictions can limit results. Framework detection uses executable names, package.json dependencies and image names.
- Docker detection uses the active local Unix socket or a local Docker Desktop named pipe on Windows. Podman detection uses the default loopback machine connection on macOS and Windows and local mode on Linux. For listeners inside WSL, run the Linux CLI in that distribution. Unavailable runtimes, remote connections and unpublished container ports may leave no mapping. PortBar never starts a VM.
- The desktop checks GitHub Releases for updates on startup and every six hours. It requests one system notification per new version. Homebrew cask users on macOS can select **Upgrade & restart**. For a manual installation, select **View release**, install the package, then select **Restart PortBar** if the app is still running. Scanning runs locally. The CLI works without the desktop or an update check.

## Build from source

Install stable Rust and Cargo. The CLI needs no desktop toolchain.

```sh
cargo run --locked -p portbar-cli -- --all
cargo build --locked --release -p portbar-cli
```

For the desktop, install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Use Apple Command Line Tools on macOS. On Windows, use the MSVC Rust toolchain, Visual Studio C++ Build Tools and WebView2. On Ubuntu 24.04, install the following packages.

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

On Windows, run `cargo run --locked -p portbar` for the desktop. Use PowerShell 7 for `.\scripts\package.ps1`.

To package locally, install both Apple targets on macOS with `rustup target add aarch64-apple-darwin x86_64-apple-darwin`. Run `make bundle` on macOS or Linux. Find the artifacts in `build/release/`.

## Continuous integration

[GitHub Actions](https://github.com/mulhamna/portbar/actions/workflows/ci.yml) runs the following checks for pull requests to `main` and pushes to `main`.

| Check | Runners | Scope |
| --- | --- | --- |
| Formatting, UI model and packaging scripts | Ubuntu 24.04 | Rust formatting, frontend syntax, UI model tests with coverage, ShellCheck and Ruby syntax |
| Scanner and standalone CLI | macOS 15, Ubuntu 24.04 and Windows | Clippy, unit tests, standalone build, local listener check and installer dry run |
| Desktop and packages | macOS universal, Linux x86_64 and ARM64, Windows x64 and ARM64 | Clippy, desktop tests, native installers and CLI archives |
| Release validation | Ubuntu 24.04 | Check all 12 packages, two installer scripts, SHA256SUMS and both Homebrew definitions before publication |

Run `make check` and `make smoke` for local development. The coverage report measures `ui/model.js`. Native tray behavior and package installation still need manual checks.

### Release contents

Release Please prepares a draft. The release workflow builds from its commit and checks the complete file list before publishing. Each release provides 15 downloadable assets, excluding GitHub's source archives.

| Platform | Desktop | CLI |
| --- | --- | --- |
| macOS universal | `PortBar-V.dmg` | `portbar-cli-V-macos-universal.tar.gz` |
| Linux x86_64 | `portbar_V_amd64.deb`, `portbar-V-linux-x86_64.tar.gz` | `portbar-cli-V-linux-x86_64.tar.gz` |
| Linux ARM64 | `portbar_V_arm64.deb`, `portbar-V-linux-arm64.tar.gz` | `portbar-cli-V-linux-arm64.tar.gz` |
| Windows x64 | `PortBar-V-windows-x86_64-setup.exe` | `portbar-cli-V-windows-x86_64.zip` |
| Windows ARM64 | `PortBar-V-windows-arm64-setup.exe` | `portbar-cli-V-windows-arm64.zip` |

Replace `V` with the release number without its leading `v`. The remaining files are `install.sh`, `install.ps1` and `SHA256SUMS`. The workflow updates the Homebrew cask and CLI formula after publication.

## License

[MIT](LICENSE)
