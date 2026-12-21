# PortBar development guide

## Architecture

PortBar targets macOS 14+, Linux and Windows. Keep scanning independent of desktop dependencies.

- `crates/core` owns the Rust scanner, bind scope, health, framework detection, Docker and Podman mappings and termination guards. Use structured process arguments and bounded subprocesses.
- `crates/cli` provides the standalone `portbar-cli` binary. Preserve JSON output and terminal confirmation.
- `src-tauri` provides the desktop executable, tray, constrained commands, preference import and updates.
- `ui` holds the static frontend. Keep the command payloads aligned with the Rust model. Render external strings as text.
- `scripts` holds the smoke test, installers, package builder and tap templates.

Keep high-numbered ports even when the framework is unknown. Preserve the wider binding when a listener uses multiple interfaces. Missing process metadata should not hide a listener. Treat container mappings separately from local process ownership. Never signal a process group or stop a container through its host proxy.

## Verification

Run a smoke test after code changes and before shipping.

1. Run `make check` for formatting, Clippy, Rust and UI tests and both debug builds.
2. Run `make smoke` to check a temporary loopback listener and its PID.
3. Run `make run` and inspect tray actions, search, the port count and settings.
4. Start a temporary local HTTP server. Verify that watch mode adds the row and removes it after the server exits.
5. Stop only test instances you started. Verify both desktop themes and the minimum window size after UI changes.

Use `make bundle` on Unix and `scripts/package.ps1` on Windows. See README.md for prerequisites. Keep user paths and real process lists out of fixtures and screenshots.

## Releases

Use conventional commits. Release Please maintains the manifest, changelog, Cargo versions and Tauri version. Do not edit release versions manually. Use a Release-As footer to force a specific version.

The release workflow packages universal macOS binaries and x64 and ARM64 builds for Linux and Windows. It checks all 12 packages and both installers, uploads them with SHA256SUMS and updates both Homebrew packages via TAP_TOKEN. Release Please creates a draft. Publish it only after verifying the uploaded assets. Manual dispatch accepts an existing draft or release tag. Follow the local Git authentication, branch and remote approval rules.
