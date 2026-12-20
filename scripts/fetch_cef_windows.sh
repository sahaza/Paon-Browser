#!/usr/bin/env bash
# Downloads the CEF 86 (Chromium 86, branch 4183) binary distribution for
# Windows x86_64 and stages its Release/ contents into cef/dist-windows/Release.
set -euo pipefail
cd "$(dirname "$0")/.."

CEF_VERSION="86.0.24+g85e79d4+chromium-86.0.4240.198"
ARCHIVE="cef_binary_${CEF_VERSION}_windows64.tar.bz2"
URL="https://cef-builds.spotifycdn.com/${ARCHIVE}"
SRC="cef/cef_binary_${CEF_VERSION}_windows64"

if [ ! -f cef/dist-windows/Release/libcef.dll ]; then
    if [ ! -d "$SRC" ]; then
        echo "Downloading ${URL} ..."
        mkdir -p cef
        curl -fL --retry 3 -o "cef/${ARCHIVE}" "${URL}"
        tar -xjf "cef/${ARCHIVE}" -C cef
        rm -f "cef/${ARCHIVE}"
    fi
    mkdir -p cef/dist-windows
    cp -R "$SRC/Release" cef/dist-windows/
fi

echo "CEF 86 (Windows) ready at cef/dist-windows/Release"
