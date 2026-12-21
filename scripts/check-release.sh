#!/usr/bin/env bash
# Run on the Ubuntu collector after merging the five native build artifacts.
set -euo pipefail
version=${TAG#v}
[[ "$TAG" == "v$version" && "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
[[ $(jq -r '.["."]' .release-please-manifest.json) == "$version" ]]
[[ $(jq -r '.version' src-tauri/tauri.conf.json) == "$version" ]]

cp scripts/install.sh scripts/install.ps1 packages/
cd packages
assets=("PortBar-$version.dmg" "portbar-cli-$version-macos-universal.tar.gz" install.sh install.ps1)
for arch in x86_64 arm64; do
    deb=$arch
    if [[ $arch == x86_64 ]]; then deb=amd64; fi
    assets+=("portbar_${version}_$deb.deb" "portbar-$version-linux-$arch.tar.gz"
        "portbar-cli-$version-linux-$arch.tar.gz" "PortBar-$version-windows-$arch-setup.exe"
        "portbar-cli-$version-windows-$arch.zip")
done
for file in "${assets[@]}"; do
    [[ -s "$file" && -f "$file" ]] || { echo "Missing release asset: $file" >&2; exit 1; }
    case "$file" in
        *.deb) [[ "$(dpkg-deb -f "$file" Architecture).deb" == "${file##*_}" ]] ;;
        *.zip) unzip -tq "$file" portbar-cli.exe ;;
        portbar-cli-*.tar.gz) tar -tzf "$file" portbar-cli >/dev/null ;;
        *.tar.gz) tar -tzf "$file" portbar >/dev/null ;;
    esac
done
sha256sum -- "${assets[@]}" > SHA256SUMS
sha256sum --check SHA256SUMS
