cask "ceibo-shot" do
  version "0.0.0"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/fcireza/ceibo-shot/releases/download/v#{version}/CeiboShot-#{version}-macos-universal.dmg"
  name "Ceibo Shot"
  desc "One-shortcut screenshots: select, annotate, copy or save"
  homepage "https://github.com/fcireza/ceibo-shot"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: ">= :ventura"

  app "Ceibo Shot.app"

  # The app is signed ad hoc, not notarized: without this macOS asks to confirm the first launch.
  postflight do
    system_command "/usr/bin/xattr",
                   args:         ["-dr", "com.apple.quarantine", "#{appdir}/Ceibo Shot.app"],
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
