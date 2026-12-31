#!/bin/sh
# Fabrique target/Kitsu.app, l'application pour macOS, avec son icone, et
# target/Kitsu-Mac.zip, a mettre en ligne. Elle marche sur les Mac Apple
# (M1 et apres) et sur les Mac Intel.
# ./make_app.sh steam fait target/Kitsu-Steam.app et son zip, pour Steam.
set -e
cd "$(dirname "$0")"

arm=aarch64-apple-darwin
intel=x86_64-apple-darwin
rustup target add $arm $intel
name=Kitsu
features=
if [ "$1" = steam ]; then
    name=Kitsu-Steam
    features="--features steam"
fi
cargo build --release --locked $features --target $arm --target $intel
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=target/$name.app

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
# Les deux versions du jeu dans un seul fichier.
lipo -create -output "$app/Contents/MacOS/kitsu" \
    target/$arm/release/kitsu target/$intel/release/kitsu
# Sans les noms de fonctions, il pese bien moins lourd.
strip "$app/Contents/MacOS/kitsu"
if [ "$1" = steam ]; then
    # Le fichier de Steam va a cote du jeu ; le meme pour les deux Mac.
    steam=$(ls -t target/$arm/release/build/steamworks-sys*/out/libsteam_api.dylib \
        target/$arm/release/build/steamworks-sys/*/out/libsteam_api.dylib 2>/dev/null | head -1)
    cp "$steam" "$app/Contents/MacOS/"
    codesign --force --sign - "$app/Contents/MacOS/libsteam_api.dylib"
fi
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

zip=target/$name-Mac.zip
rm -f "$zip"
ditto -c -k --keepParent "$app" "$zip"
echo "Application prete : $app et $zip"
