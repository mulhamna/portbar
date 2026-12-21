# Windows PowerShell 5.1 or PowerShell 7
[CmdletBinding()]
param(
    [ValidateSet('desktop', 'cli', 'both')][string]$Component = 'desktop',
    [string]$Version,
    [switch]$DryRun
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Use install.sh on macOS or Linux.' }
$nativeArch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
switch ($nativeArch) {
    'AMD64' { $arch = 'x86_64' }
    'ARM64' { $arch = 'arm64' }
    default { throw "Unsupported processor $nativeArch" }
}
if (!$Version) {
    $tag = (Invoke-RestMethod 'https://api.github.com/repos/mulhamna/portbar/releases/latest').tag_name
    $Version = $tag -replace '^v', ''
}
if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Expected X.Y.Z' }
$base = "https://github.com/mulhamna/portbar/releases/download/v$Version"
$setup = "PortBar-$Version-windows-$arch-setup.exe"
$cli = "portbar-cli-$Version-windows-$arch.zip"
$assets = @()
if ($Component -ne 'cli') { $assets += $setup }
if ($Component -ne 'desktop') { $assets += $cli }
foreach ($asset in $assets) { Write-Output "$base/$asset" }
if ($DryRun) { return }

$tmp = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Invoke-WebRequest "$base/SHA256SUMS" -UseBasicParsing -OutFile "$tmp/SHA256SUMS"
    $manifest = Get-Content "$tmp/SHA256SUMS"
    foreach ($asset in $assets) {
        $pattern = '^([a-f0-9]{64})  ' + [regex]::Escape($asset) + '$'
        $lines = @($manifest | Where-Object { $_ -cmatch $pattern })
        if ($lines.Count -ne 1) { throw "Missing or ambiguous checksum for $asset" }
        Invoke-WebRequest "$base/$asset" -UseBasicParsing -OutFile "$tmp/$asset"
        if ((Get-FileHash "$tmp/$asset" -Algorithm SHA256).Hash -ne $lines[0].Substring(0,64)) {
            throw "Checksum mismatch for $asset"
        }
    }
    if ($assets -contains $setup) {
        $process = Start-Process -FilePath "$tmp/$setup" -Wait -PassThru
        if ($process.ExitCode -ne 0) { throw "Installer returned $($process.ExitCode)" }
    }
    if ($assets -contains $cli) {
        Expand-Archive -LiteralPath "$tmp/$cli" -DestinationPath "$tmp/cli"
        $bin = Join-Path $env:LOCALAPPDATA 'Programs\PortBar CLI'
        New-Item -ItemType Directory -Force -Path $bin | Out-Null
        Copy-Item "$tmp/cli/portbar-cli.exe" -Destination $bin -Force
        $path = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($path -split ';') -notcontains $bin) {
            [Environment]::SetEnvironmentVariable('Path', "$bin;$path", 'User')
        }
        Write-Output "Installed $bin\portbar-cli.exe. Open a new terminal to run portbar-cli."
    }
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force
}
