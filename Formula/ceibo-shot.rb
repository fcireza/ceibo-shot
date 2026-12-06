class CeiboShot < Formula
  desc "One-shortcut screenshots: select, annotate, copy or save (Linux, experimental)"
  homepage "https://github.com/fcireza/ceibo-shot"
  url "https://github.com/fcireza/ceibo-shot/releases/download/v0.1.0/ceibo-shot-0.1.0-linux-x86_64.tar.gz"
  sha256 "c8691ce08b66bc883b60ed2d2b3c69643360f3f8b490ab1d6a70bfa055da6431"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  depends_on arch: :x86_64
  depends_on :linux

  def install
    bin.install "ceibo-shot"
    (share/"applications").install "ceibo-shot.desktop"
    %w[32x32 128x128 256x256 512x512].each do |size|
      (share/"icons/hicolor/#{size}/apps").install "icons/#{size}.png" => "ceibo-shot.png"
    end
  end

  def caveats
    <<~EOS
      Ceibo Shot needs these host libraries (install them with your distribution's package manager):
        webkit2gtk-4.1, gtk3 and ayatana-appindicator.
      Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1
      X11 captures directly; Wayland goes through the xdg-desktop-portal and is experimental.
      Homebrew does not touch your home directory: to get the launcher entry, run
        cp #{opt_share}/applications/ceibo-shot.desktop ~/.local/share/applications/
    EOS
  end

  test do
    assert_path_exists bin/"ceibo-shot"
  end
end
