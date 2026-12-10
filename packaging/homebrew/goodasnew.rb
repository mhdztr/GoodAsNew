cask "goodasnew" do
  version "1.1.0"
  sha256 "e8fdd93ab9ea2fae34b31676eaf9c6b4edad3f32d2082c08d51b009c89ad222b"

  url "https://github.com/mhdztr/GoodAsNew/releases/download/v#{version}/GoodAsNew_#{version}_universal.dmg"
  name "GoodAsNew"
  desc "Lightweight offline hardware condition & dealbreaker inspector for second-hand laptops"
  homepage "https://github.com/mhdztr/GoodAsNew"

  app "GoodAsNew.app"

  zap trash: [
    "~/Library/Caches/dev.mhdztr.goodasnew",
    "~/Library/Preferences/dev.mhdztr.goodasnew.plist",
    "~/Library/WebKit/dev.mhdztr.goodasnew",
  ]
end

