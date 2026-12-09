cask "goodasnew" do
  version "1.0.0"
  sha256 :no_check # Replace with SHA256 from SHA256SUMS.txt after release publish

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

