#!/usr/bin/env bash
set -euo pipefail

check="$PWD/scripts/check-version.py"
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT
cd "$fixture"
mkdir src-tauri

write_version() {
    printf '{".":"%s"}\n' "$1" > .release-please-manifest.json
    printf '{"version":"%s"}\n' "$1" > src-tauri/tauri.conf.json
    printf '[workspace.package]\nversion = "%s"\n' "$1" > Cargo.toml
    printf '[[package]]\nname = "portbar-cli"\nversion = "%s"\n' "$1" > Cargo.lock
}

expect_failure() {
    local message
    if message=$(python3 -I "$check" "$1" 2>&1); then
        echo "Unexpectedly accepted version $message against $1" >&2
        exit 1
    fi
    [[ "$message" == *"$2"* ]] || { echo "$message" >&2; exit 1; }
}

write_version 3.0.0
expect_failure 4.0.0 "downgrade from 4.0.0 to 3.0.0"
write_version 4.10.0
[[ $(python3 -I "$check" 4.9.9) == 4.10.0 ]]
[[ $(python3 -I "$check" 4.10.0) == 4.10.0 ]]
expect_failure 4.10.1 "downgrade"
expect_failure 4.01.0 "Invalid stable version"
printf '{"version":"4.9.9"}\n' > src-tauri/tauri.conf.json
expect_failure 4.9.9 "tauri.conf.json has version 4.9.9"
