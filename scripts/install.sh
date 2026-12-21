#!/usr/bin/env bash
# Usage: curl -fsSL https://raw.githubusercontent.com/mulhamna/portbar/main/scripts/install.sh | bash
set -euo pipefail

# Parse the whole function before acting on a piped download.
main() {
    repo=mulhamna/portbar
    release=$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest")
    tag=$(printf '%s\n' "$release" | sed -nE 's/.*"tag_name":[[:space:]]*"(v[0-9]+\.[0-9]+\.[0-9]+)".*/\1/p')
    [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Cannot resolve a stable release." >&2; exit 1; }
    base="https://github.com/$repo/releases/download/$tag"
    case "$(uname -s)-$(uname -m)" in
        Darwin-*) file="PortBar-${tag#v}.dmg" ;;
        Linux-x86_64) file="portbar_${tag#v}_amd64.deb" ;;
        *) echo "See https://github.com/$repo/releases for supported platforms." >&2; exit 1 ;;
    esac

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading $file"
    curl -fsSL "$base/$file" -o "$tmp/$file"
    if [[ "$release" == *'"SHA256SUMS"'* ]]; then
        sum=$(curl -fsSL "$base/SHA256SUMS" | awk -v file="$file" '$2 == file {print $1}')
        [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || { echo "Missing checksum." >&2; exit 1; }
        if [[ "$file" == *.deb ]]; then
            printf '%s  %s\n' "$sum" "$tmp/$file" | sha256sum -c -
        else
            printf '%s  %s\n' "$sum" "$tmp/$file" | shasum -a 256 -c -
        fi
    fi

    if [[ "$file" == *.deb ]]; then
        # Leave package management and privilege escalation to the user.
        [[ ! -e "$file" ]] || { echo "$file already exists." >&2; exit 1; }
        mv "$tmp/$file" "$file"
        echo "Install with sudo apt install ./$file"
        return
    fi

    mkdir "$tmp/mnt"
    hdiutil attach "$tmp/$file" -nobrowse -quiet -mountpoint "$tmp/mnt"
    trap 'hdiutil detach "$tmp/mnt" -quiet && rm -rf "$tmp"' EXIT
    test -d "$tmp/mnt/PortBar.app"
    ditto "$tmp/mnt/PortBar.app" /Applications/PortBar.app
    xattr -dr com.apple.quarantine /Applications/PortBar.app || true
    open /Applications/PortBar.app
}

main "$@"
