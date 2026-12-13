cask "goodasnew" do
  version "1.2.0"
  sha256 "54d02f402f6408c11c7a67fe92527035e4af85f24110e36bddc25312e0abc7af"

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

