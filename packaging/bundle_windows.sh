#!/usr/bin/env bash
# Assembles the Windows package: dist-windows/Paon/ contains paon.exe plus all
# CEF runtime files (libcef.dll, *.pak, locales/, swiftshader/, ...), which CEF
# expects next to the executable.
set -euo pipefail
cd "$(dirname "$0")/.."

APP="dist-windows/Paon"

rm -rf dist-windows/Paon
mkdir -p "$APP"
cp target/x86_64-pc-windows-msvc/release/paon.exe "$APP/paon.exe"
cp -R cef/dist-windows/Release/. "$APP/"

echo "Bundled $APP"
