#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: bash install.sh [desktop|cli|both] [--version X.Y.Z] [--dry-run]"
}

download() {
    curl --proto '=https' --proto-redir '=https' -fsSL "$base/$1" -o "$tmp/$1"
}

verify() {
    local asset=$1 expected actual
    expected=$(awk -v file="$asset" '$2 == file { print $1 }' "$tmp/SHA256SUMS")
    [[ "$expected" =~ ^[0-9a-f]{64}$ ]] || { echo "Missing or ambiguous checksum for $asset" >&2; exit 1; }
    download "$asset"
    if [[ "$os" == Darwin ]]; then
        actual=$(shasum -a 256 "$tmp/$asset")
    else
        actual=$(sha256sum "$tmp/$asset")
    fi
    [[ "${actual%% *}" == "$expected" ]] || { echo "Checksum mismatch for $asset" >&2; exit 1; }
}

main() {
    component=desktop
    dry_run=false
    version=
    while [[ $# -gt 0 ]]; do
        case "$1" in
            desktop|cli|both) component=$1 ;;
            --version) version=${2:?Missing version}; shift ;;
            --dry-run) dry_run=true ;;
            -h|--help) usage; return ;;
            *) usage >&2; exit 1 ;;
        esac
        shift
    done
    repo=mulhamna/portbar
    if [[ -z "$version" ]]; then
        version=$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" |
            sed -nE 's/.*"tag_name":[[:space:]]*"v([0-9]+\.[0-9]+\.[0-9]+)".*/\1/p')
    fi
    [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Expected X.Y.Z" >&2; exit 1; }
    base="https://github.com/$repo/releases/download/v$version"
    os=$(uname -s)
    case "$(uname -m)" in
        x86_64|amd64) arch=x86_64 ;;
        aarch64|arm64) arch=arm64 ;;
        *) echo "Unsupported processor" >&2; exit 1 ;;
    esac
    case "$os" in
        Darwin) desktop="PortBar-$version.dmg"; platform=macos-universal ;;
        Linux) platform="linux-$arch"; desktop="portbar-$version-$platform.tar.gz" ;;
        *) echo "Use install.ps1 on Windows" >&2; exit 1 ;;
    esac
    cli="portbar-cli-$version-$platform.tar.gz"
    assets=()
    if [[ "$component" != cli ]]; then assets+=("$desktop"); fi
    if [[ "$component" != desktop ]]; then assets+=("$cli"); fi
    for asset in "${assets[@]}"; do echo "$base/$asset"; done
    if "$dry_run"; then return; fi

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    download SHA256SUMS
    for asset in "${assets[@]}"; do verify "$asset"; done

    bin="${PORTBAR_BIN_DIR:-$HOME/.local/bin}"
    for asset in "${assets[@]}"; do
        if [[ "$asset" == *.dmg ]]; then
            mkdir "$tmp/mnt"
            hdiutil attach "$tmp/$asset" -readonly -nobrowse -quiet -mountpoint "$tmp/mnt"
            trap 'hdiutil detach "$tmp/mnt" -quiet && rm -rf "$tmp"' EXIT
            ditto "$tmp/mnt/PortBar.app" /Applications/PortBar.app
            echo "Installed /Applications/PortBar.app"
        else
            binary=portbar
            if [[ "$asset" == "$cli" ]]; then binary=portbar-cli; fi
            tar -xzf "$tmp/$asset" -C "$tmp" "$binary"
            [[ -f "$tmp/$binary" && ! -L "$tmp/$binary" ]]
            mkdir -p "$bin"
            install -m 755 "$tmp/$binary" "$bin/$binary"
            echo "Installed $bin/$binary"
        fi
    done
    if [[ -d "$bin" && ":$PATH:" != *":$bin:"* ]]; then echo "Add $bin to PATH."; fi
}

main "$@"
