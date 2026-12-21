cask "portbar" do
  version "RELEASE_VERSION"

  name "PortBar"
  desc "Inspect local TCP ports, projects and containers"
  homepage "https://github.com/mulhamna/portbar"

  on_macos do
    sha256 "DMG_SHA256"
    url "https://github.com/mulhamna/portbar/releases/download/v#{version}/PortBar-#{version}.dmg"
    depends_on macos: ">= :sonoma"
    app "PortBar.app"

    zap trash: [
      "~/Library/Preferences/com.portbar.PortBar.plist",
      "~/Library/Application Support/PortBar",
      "~/Library/Application Support/com.portbar.PortBar",
    ]
  end

  on_linux do
    arch arm: "arm64", intel: "x86_64"
    sha256 arm: "DESKTOP_ARM_SHA256", intel: "DESKTOP_SHA256"
    url "https://github.com/mulhamna/portbar/releases/download/v#{version}/portbar-#{version}-linux-#{arch}.tar.gz"
    depends_on formula: "lsof"
    depends_on formula: "procps"
    binary "portbar"
    caveats "Install WebKitGTK 4.1, GTK 3, Ayatana AppIndicator, libxdo and xdg-utils with your system package manager."
  end

  livecheck do
    url :url
    strategy :github_latest
  end
end
