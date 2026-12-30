#!/bin/sh
# Fabrique target/Kitsu.app, l'application pour macOS, avec son icone, et
# target/Kitsu-Mac.zip, a mettre en ligne. Elle marche sur les Mac Apple
# (M1 et apres) et sur les Mac Intel.
# "./make_app.sh steam" fabrique plutot Kitsu-Steam.app et Kitsu-Mac-Steam.zip,
# avec le jeu a deux : pas a mettre en ligne tant que steam.rs a le numero 480.
set -e
cd "$(dirname "$0")"

arm=aarch64-apple-darwin
intel=x86_64-apple-darwin
case "${1:-}" in
    "") features= app=target/Kitsu.app zip=target/Kitsu-Mac.zip ;;
    steam) features="--features steam" app=target/Kitsu-Steam.app zip=target/Kitsu-Mac-Steam.zip ;;
    *) echo "Usage : $0 [steam]" >&2; exit 1 ;;
esac
rustup target add $arm $intel
cargo build --release --locked $features --target $arm --target $intel
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
# Les deux versions du jeu dans un seul fichier.
lipo -create -output "$app/Contents/MacOS/kitsu" \
    target/$arm/release/kitsu target/$intel/release/kitsu
# Sans les noms de fonctions, il pese bien moins lourd.
strip "$app/Contents/MacOS/kitsu"
if [ -n "$features" ]; then
    # Sans ce fichier a cote de lui, le jeu ne demarre pas.
    steam=$(find target/$arm/release/build -path '*/steamworks-sys*/out/libsteam_api.dylib' | head -1)
    cp "${steam:?libsteam_api.dylib est introuvable}" "$app/Contents/MacOS/"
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

rm -f "$zip"
ditto -c -k --keepParent "$app" "$zip"
echo "Application prete : $app et $zip"
