#!/bin/sh
# Wraps target/release/null in a minimal null.app and zips it into dist/.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=dist/null.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp target/release/null "$app/Contents/MacOS/null"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>null</string>
  <key>CFBundleDisplayName</key><string>null</string>
  <key>CFBundleIdentifier</key><string>dev.nullbrowser.app</string>
  <key>CFBundleExecutable</key><string>null</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSCameraUsageDescription</key><string>A website asked to use the camera.</string>
  <key>NSMicrophoneUsageDescription</key><string>A website asked to use the microphone.</string>
  <key>NSLocationWhenInUseUsageDescription</key><string>A website asked for your location.</string>
</dict>
</plist>
EOF
(cd dist && rm -f null-macos.zip && zip -qry null-macos.zip null.app)
echo "built $app and dist/null-macos.zip"
