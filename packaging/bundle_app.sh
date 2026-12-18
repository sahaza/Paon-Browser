#!/usr/bin/env bash
# Assembles Paon.app from the release binary and the CEF 86 binary distribution.
# Layout follows what CEF expects on macOS:
#   Paon.app/Contents/MacOS/Paon
#   Paon.app/Contents/Frameworks/Chromium Embedded Framework.framework  (includes the
#     "... Helper" / "... Helper (GPU)" / etc. .app bundles CEF spawns as sub-processes)
#   Paon.app/Contents/Resources/  ( *.pak, locales/, lib*.dylib from CEF Release/ )
set -euo pipefail
cd "$(dirname "$0")/.."

CEF_VERSION="86.0.24+g85e79d4+chromium-86.0.4240.198"
CEF_RELEASE="cef/cef_binary_${CEF_VERSION}_macosx64/Release"
APP="dist/Paon.app"

rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"

cp target/x86_64-apple-darwin/release/paon "$APP/Contents/MacOS/Paon"
cp packaging/Info.plist "$APP/Contents/Info.plist"
cp -R "$CEF_RELEASE/Chromium Embedded Framework.framework" "$APP/Contents/Frameworks/"

# Resources CEF loads at runtime (pak files, locales, SwiftShader/vulkan bits)
cp "$CEF_RELEASE"/*.pak "$APP/Contents/Resources/" 2>/dev/null || true
cp "$CEF_RELEASE"/*.dylib "$APP/Contents/Resources/" 2>/dev/null || true
cp "$CEF_RELEASE"/*.json "$APP/Contents/Resources/" 2>/dev/null || true
cp -R "$CEF_RELEASE/locales" "$APP/Contents/Resources/locales" 2>/dev/null || true

# The framework binary must be findable via @rpath from the main executable.
install_name_tool -add_rpath @executable_path/../Frameworks "$APP/Contents/MacOS/Paon" 2>/dev/null || true

echo "Bundled $APP"
