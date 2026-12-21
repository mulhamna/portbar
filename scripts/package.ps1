# Run from the repository root in PowerShell 7.
$ErrorActionPreference = 'Stop'
$version = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
if ($env:TAG -and $env:TAG -ne "v$version") { throw 'Release tag and app version differ' }
switch ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()) {
    'X64' { $arch = 'x86_64' }
    'Arm64' { $arch = 'aarch64' }
    default { throw 'Unsupported Windows architecture' }
}
$target = "$arch-pc-windows-msvc"
$label = if ($arch -eq 'aarch64') { 'arm64' } else { 'x86_64' }
$root = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$bin = Join-Path $root "$target/release"
$out = 'build/release'
New-Item -ItemType Directory -Force -Path $out | Out-Null
& npm.cmd exec --yes --package '@tauri-apps/cli@2.13.1' -- tauri build --target $target --bundles nsis -- --locked
if ($LASTEXITCODE) { throw 'Desktop packaging failed' }
$setup = @(Get-ChildItem "$bin/bundle/nsis/*_${version}_*-setup.exe" -File)
if ($setup.Count -ne 1) { throw 'Expected one NSIS installer' }
Copy-Item $setup[0].FullName "$out/PortBar-$version-windows-$label-setup.exe"
& cargo build --locked --release --target $target -p portbar-cli
if ($LASTEXITCODE) { throw 'CLI build failed' }
Compress-Archive -Path "$bin/portbar-cli.exe" -DestinationPath "$out/portbar-cli-$version-windows-$label.zip" -Force
