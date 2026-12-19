#!/usr/bin/env bash
# Assembles Paon.app from the release binary and the staged CEF 86 dist (cef/dist).
#
# CEF on macOS spawns its sub-processes from helper bundles that must sit next to
# the framework and be named after the MAIN app bundle:
#   Paon.app/Contents/Frameworks/Chromium Embedded Framework.framework
#   Paon.app/Contents/Frameworks/Paon Helper.app            (+ GPU/Plugin/Renderer)
# The helper executables are generic, so we copy them from the CEF sample app
# (cefclient Helper*.app) and rename the bundles/executables to "Paon Helper*".
set -euo pipefail
cd "$(dirname "$0")/.."

CEF_DIST="cef/dist"
APP="dist/Paon.app"

rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"

cp target/x86_64-apple-darwin/release/paon "$APP/Contents/MacOS/Paon"
cp packaging/Info.plist "$APP/Contents/Info.plist"
cp -R "$CEF_DIST/Chromium Embedded Framework.framework" "$APP/Contents/Frameworks/"

make_helper() {
    local src_name="$1" dst_name="$2"
    local src="$CEF_DIST/helpers/${src_name}.app"
    local dst="$APP/Contents/Frameworks/${dst_name}.app"
    mkdir -p "$dst/Contents/MacOS"
    cp "$src/Contents/MacOS/${src_name}" "$dst/Contents/MacOS/${dst_name}"
    chmod +x "$dst/Contents/MacOS/${dst_name}"
    printf 'APPL????' > "$dst/Contents/PkgInfo"
    cat > "$dst/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>${dst_name}</string>
    <key>CFBundleExecutable</key>
    <string>${dst_name}</string>
    <key>CFBundleIdentifier</key>
    <string>com.sahaza.paon.helper</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${dst_name}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSEnvironment</key>
    <dict>
        <key>MallocNanoZone</key>
        <string>0</string>
    </dict>
    <key>LSMinimumSystemVersion</key>
    <string>10.10.0</string>
    <key>LSUIElement</key>
    <string>1</string>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
PLIST
}

make_helper "cefclient Helper" "Paon Helper"
make_helper "cefclient Helper (GPU)" "Paon Helper (GPU)"
make_helper "cefclient Helper (Plugin)" "Paon Helper (Plugin)"
make_helper "cefclient Helper (Renderer)" "Paon Helper (Renderer)"

# The framework binary must be findable via @rpath from the main executable.
install_name_tool -add_rpath @executable_path/../Frameworks "$APP/Contents/MacOS/Paon" 2>/dev/null || true

echo "Bundled $APP"
