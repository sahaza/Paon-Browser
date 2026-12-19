#!/usr/bin/env bash
# Downloads the last CEF (Chromium Embedded Framework) binary distribution that
# supports macOS 10.13 High Sierra: branch 4183 = Chromium 86 (Chrome 87 dropped 10.13).
#
# We use the "client" distribution: unlike the standard one, it contains the
# prebuilt "Helper" sub-process .app bundles (inside cefclient.app) that CEF
# requires at runtime. They are generic executables (they load the framework
# relative to their own bundle), so bundle_app.sh can rename them for Paon.
#
# Everything is staged into the stable dir cef/dist:
#   cef/dist/Chromium Embedded Framework.framework
#   cef/dist/helpers/cefclient Helper*.app
set -euo pipefail
cd "$(dirname "$0")/.."

CEF_VERSION="86.0.24+g85e79d4+chromium-86.0.4240.198"
ARCHIVE="cef_binary_${CEF_VERSION}_macosx64_client.tar.bz2"
URL="https://cef-builds.spotifycdn.com/${ARCHIVE}"
SRC="cef/cef_binary_${CEF_VERSION}_macosx64_client"

if [ ! -d cef/dist/Chromium\ Embedded\ Framework.framework ] || [ -z "$(ls -A cef/dist/helpers 2>/dev/null)" ]; then
    if [ ! -d "$SRC" ]; then
        echo "Downloading ${URL} ..."
        mkdir -p cef
        curl -fL --retry 3 -o "cef/${ARCHIVE}" "${URL}"
        tar -xjf "cef/${ARCHIVE}" -C cef
        rm -f "cef/${ARCHIVE}"
    fi
    mkdir -p cef/dist/helpers
    cp -R "$SRC/Release/cefclient.app/Contents/Frameworks/Chromium Embedded Framework.framework" cef/dist/
    for h in "$SRC/Release/cefclient.app/Contents/Frameworks/"cefclient\ Helper*.app; do
        cp -R "$h" cef/dist/helpers/
    done
fi

echo "CEF 86 ready at cef/dist"
