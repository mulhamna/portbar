class PortbarCli < Formula
  desc "Inspect listening TCP ports and containers in the terminal"
  homepage "https://github.com/mulhamna/portbar"
  version "RELEASE_VERSION"
  license "MIT"

  on_macos do
    url "https://github.com/mulhamna/portbar/releases/download/v#{version}/portbar-cli-#{version}-macos-universal.tar.gz"
    sha256 "MAC_SHA256"
    depends_on macos: :sonoma
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/mulhamna/portbar/releases/download/v#{version}/portbar-cli-#{version}-linux-arm64.tar.gz"
      sha256 "LINUX_ARM_SHA256"
    else
      url "https://github.com/mulhamna/portbar/releases/download/v#{version}/portbar-cli-#{version}-linux-x86_64.tar.gz"
      sha256 "LINUX_SHA256"
    end
    depends_on "lsof"
    depends_on "procps"
  end

  def install
    bin.install "portbar-cli"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/portbar-cli --version")
  end
end
