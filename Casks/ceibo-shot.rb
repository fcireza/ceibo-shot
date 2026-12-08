cask "ceibo-shot" do
  version "0.4.1"
  sha256 "4c791623ef0d4b4c978c2f7f61d52a0deb290ecd11b814910386f95cca6a9aec"

  url "https://github.com/fcireza/ceibo-shot/releases/download/v#{version}/ceibo-shot-#{version}-macos-universal.dmg"
  name "Ceibo Shot"
  desc "One-shortcut screenshots: select, annotate, copy or save"
  homepage "https://github.com/fcireza/ceibo-shot"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "Ceibo Shot.app"

  # The app is signed ad hoc, not notarized: without this macOS asks to confirm the first launch.
  postflight_steps do
    run "/usr/bin/xattr",
        args:         ["-dr", "com.apple.quarantine", "{{appdir}}/Ceibo Shot.app"],
        must_succeed: false
  end

  zap trash: [
    "~/Library/Application Support/dev.fcireza.ceiboshot",
    "~/Library/Caches/dev.fcireza.ceiboshot",
    "~/Library/Preferences/dev.fcireza.ceiboshot.plist",
    "~/Library/Saved Application State/dev.fcireza.ceiboshot.savedState",
    "~/Library/WebKit/dev.fcireza.ceiboshot",
  ]

  caveats <<~EOS
    Ceibo Shot needs the Screen Recording permission to capture the screen.
    Turn it on in System Settings > Privacy & Security > Screen Recording, then quit and reopen the app.
    The app is signed ad hoc, so macOS may ask for the permission again after each update.
  EOS
end
