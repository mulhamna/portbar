#!/usr/bin/env bash
# Run from the workspace root with make bundle.
set -euo pipefail
version=$(node -p "require('./src-tauri/tauri.conf.json').version")
if [[ "${TAG:-v$version}" != "v$version" ]]; then
    echo "Tag does not match the application version $version" >&2
    exit 1
fi

target=${CARGO_TARGET_DIR:-target}
out=build/release
mkdir -p "$out"
tauri=(npm exec --yes --package @tauri-apps/cli@2.13.1 -- tauri build)
case "$(uname -s)" in
    Darwin)
        export MACOSX_DEPLOYMENT_TARGET=14.0
        "${tauri[@]}" --target universal-apple-darwin --bundles app -- --locked
        stage=$(mktemp -d)
        trap 'rm -rf "$stage"' EXIT
        cp -R "$target/universal-apple-darwin/release/bundle/macos/PortBar.app" "$stage/"
        ln -s /Applications "$stage/Applications"
        hdiutil create -volname PortBar -srcfolder "$stage" -ov -format UDZO "$out/PortBar-$version.dmg"

        cargo build --locked -p portbar-cli --release --target aarch64-apple-darwin --target x86_64-apple-darwin
        lipo -create "$target/"{aarch64,x86_64}-apple-darwin/release/portbar-cli -output "$stage/portbar-cli"
        tar -czf "$out/portbar-cli-$version-macos-universal.tar.gz" -C "$stage" portbar-cli
        ;;
    Linux)
        [[ $(uname -m) == x86_64 ]] || { echo "Linux releases require x86_64" >&2; exit 1; }
        "${tauri[@]}" --bundles deb -- --locked
        cp "$target/release/bundle/deb/"*"_${version}_amd64.deb" "$out/portbar_${version}_amd64.deb"
        tar -czf "$out/portbar-$version-linux-x86_64.tar.gz" -C "$target/release" portbar
        cargo build --locked -p portbar-cli --release
        tar -czf "$out/portbar-cli-$version-linux-x86_64.tar.gz" -C "$target/release" portbar-cli
        ;;
    *) echo "Unsupported build host" >&2; exit 1 ;;
esac
