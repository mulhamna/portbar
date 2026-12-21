#!/usr/bin/env bash
set -euo pipefail
version=${TAG#v}
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]

hash() {
    shasum -a 256 "packages/$1" | cut -d ' ' -f1
}

dmg=$(hash "PortBar-$version.dmg")
desktop=$(hash "portbar-$version-linux-x86_64.tar.gz")
desktop_arm=$(hash "portbar-$version-linux-arm64.tar.gz")
mac=$(hash "portbar-cli-$version-macos-universal.tar.gz")
linux=$(hash "portbar-cli-$version-linux-x86_64.tar.gz")

linux_arm=$(hash "portbar-cli-$version-linux-arm64.tar.gz")

mkdir -p tap/Casks tap/Formula
sed -e "s/RELEASE_VERSION/$version/" -e "s/DMG_SHA256/$dmg/" -e "s/DESKTOP_SHA256/$desktop/" \
    -e "s/DESKTOP_ARM_SHA256/$desktop_arm/" scripts/portbar.rb > tap/Casks/portbar.rb
sed -e "s/RELEASE_VERSION/$version/" -e "s/MAC_SHA256/$mac/" -e "s/LINUX_SHA256/$linux/" \
    -e "s/LINUX_ARM_SHA256/$linux_arm/" scripts/portbar-cli.rb > tap/Formula/portbar-cli.rb
