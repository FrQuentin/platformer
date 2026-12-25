#!/bin/sh
# Fabrique target/Kitsu.app, l'application pour macOS, avec son icone.
set -e
cd "$(dirname "$0")"

cargo build --release --locked
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=target/Kitsu.app

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/kitsu "$app/Contents/MacOS/"
# Sans les noms de fonctions, il pese bien moins lourd.
strip "$app/Contents/MacOS/kitsu"
cp icon/Kitsu.icns "$app/Contents/Resources/"
cp -R assets "$app/Contents/Resources/"
find "$app" -name .DS_Store -delete
# Le jeu cherche ses assets a cote de lui.
ln -s ../Resources/assets "$app/Contents/MacOS/assets"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Kitsu</string>
    <key>CFBundleDisplayName</key><string>Kitsu</string>
    <key>CFBundleIdentifier</key><string>com.frquentin.kitsu</string>
    <key>CFBundleExecutable</key><string>kitsu</string>
    <key>CFBundleIconFile</key><string>Kitsu</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Une signature locale, sans compte developpeur Apple.
codesign --force --sign - "$app"
echo "Application prete : $app"
