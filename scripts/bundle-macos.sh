#!/bin/sh
# Wraps target/release/null in a minimal null.app and zips it into dist/.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=dist/null.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
# NULL_BINARY lets the release workflow bundle a universal binary instead.
cp "${NULL_BINARY:-target/release/null}" "$app/Contents/MacOS/null"
cp assets/icon/null.icns "$app/Contents/Resources/null.icns"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>null</string>
  <key>CFBundleDisplayName</key><string>null</string>
  <key>CFBundleIdentifier</key><string>dev.nullbrowser.app</string>
  <key>CFBundleExecutable</key><string>null</string>
  <key>CFBundleIconFile</key><string>null</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key><string>Web address</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>CFBundleURLSchemes</key><array><string>http</string><string>https</string></array>
    </dict>
  </array>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>HTML document</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSItemContentTypes</key><array><string>public.html</string></array>
    </dict>
  </array>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSAppTransportSecurity</key>
  <dict>
    <key>NSAllowsArbitraryLoadsInWebContent</key><true/>
    <key>NSAllowsLocalNetworking</key><true/>
  </dict>
  <key>NSCameraUsageDescription</key><string>A website asked to use the camera.</string>
  <key>NSMicrophoneUsageDescription</key><string>A website asked to use the microphone.</string>
  <key>NSLocationWhenInUseUsageDescription</key><string>A website asked for your location.</string>
</dict>
</plist>
EOF
# An ad-hoc signature: required for Apple silicon to run the app at all. It is not a
# Developer ID signature, so Gatekeeper still asks the user to confirm the first launch.
if codesign --force --deep --sign - "$app" 2>/dev/null && codesign --verify --deep --strict "$app"; then
  :
elif [ -n "${NULL_STRICT:-}" ]; then
  echo "error: could not sign the bundle" >&2
  exit 1
else
  echo "note: could not sign the bundle"
fi
(cd dist && rm -f null-macos.zip && zip -qry null-macos.zip null.app)
echo "built $app and dist/null-macos.zip"
