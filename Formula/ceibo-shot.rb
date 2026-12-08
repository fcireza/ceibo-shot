class CeiboShot < Formula
  desc "One-shortcut screenshots: select, annotate, copy or save (Linux, experimental)"
  homepage "https://github.com/fcireza/ceibo-shot"
  url "https://github.com/fcireza/ceibo-shot/releases/download/v0.4.0/ceibo-shot-0.4.0-linux-x86_64.tar.gz"
  sha256 "739d59de61a44ae896d3f914b0a6216e0e6b8f618762e50c2ec7634b4323c4df"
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
        webkit2gtk-4.1 and gtk3.
      Debian/Ubuntu: sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0
      X11 captures directly; Wayland goes through the xdg-desktop-portal and is experimental.
      Homebrew does not touch your home directory: to get the launcher entry, run
        cp #{opt_share}/applications/ceibo-shot.desktop ~/.local/share/applications/
    EOS
  end

  test do
    assert_path_exists bin/"ceibo-shot"
  end
end
