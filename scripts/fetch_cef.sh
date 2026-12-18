#!/usr/bin/env bash
# Downloads the last CEF (Chromium Embedded Framework) binary distribution that
# supports macOS 10.13 High Sierra: branch 4183 = Chromium 86 (Chrome 87 dropped 10.13).
# Browse https://cef-builds.spotifycdn.com/index.html#macosx64:4183 for the exact file.
set -euo pipefail
cd "$(dirname "$0")/.."

CEF_VERSION="86.0.24+g85e79d4+chromium-86.0.4240.198"
ARCHIVE="cef_binary_${CEF_VERSION}_macosx64.tar.bz2"
URL="https://cef-builds.spotifycdn.com/${ARCHIVE}"

if [ ! -d "cef/cef_binary_${CEF_VERSION}_macosx64/Release/Chromium Embedded Framework.framework" ]; then
    mkdir -p cef
    echo "Downloading ${URL} ..."
    curl -fL --retry 3 -o "cef/${ARCHIVE}" "${URL}"
    tar -xjf "cef/${ARCHIVE}" -C cef
    rm -f "cef/${ARCHIVE}"
fi

echo "CEF 86 ready at cef/cef_binary_${CEF_VERSION}_macosx64/Release"
