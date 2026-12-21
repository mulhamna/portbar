#!/usr/bin/env bash
set -euo pipefail
version=${TAG#v}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]

hash() {
    shasum -a 256 "packages/$1" | cut -d ' ' -f1
}

dmg=$(hash "PortBar-$version.dmg")
desktop=$(hash "portbar-$version-linux-x86_64.tar.gz")
mac=$(hash "portbar-cli-$version-macos-universal.tar.gz")
linux=$(hash "portbar-cli-$version-linux-x86_64.tar.gz")

mkdir -p tap/Casks tap/Formula
sed -e "s/RELEASE_VERSION/$version/" -e "s/DMG_SHA256/$dmg/" -e "s/DESKTOP_SHA256/$desktop/" \
    scripts/portbar.rb > tap/Casks/portbar.rb
sed -e "s/RELEASE_VERSION/$version/" -e "s/MAC_SHA256/$mac/" -e "s/LINUX_SHA256/$linux/" \
    scripts/portbar-cli.rb > tap/Formula/portbar-cli.rb
