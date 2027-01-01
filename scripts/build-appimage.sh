#!/usr/bin/env bash

# Packages the release binary as an AppImage (x86_64). Build the binary first:
#
#   cargo build --release --locked -p app
#   scripts/build-appimage.sh OUTPUT.AppImage

set -Eeuo pipefail

readonly OUTPUT="${1:?Usage: scripts/build-appimage.sh OUTPUT.AppImage}"

# The runtime becomes part of the AppImage. Both files are pinned: to update one, change its
# version and its checksum together.
readonly TOOL_URL='https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage'
readonly TOOL_SHA256='ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0'
readonly RUNTIME_URL='https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64'
readonly RUNTIME_SHA256='2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d'

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
readonly root
readonly binary="${CARGO_TARGET_DIR:-$root/target}/release/commander"

if [[ ! -x "$binary" ]]; then
    echo "error: $binary not found, run: cargo build --release --locked -p app" >&2
    exit 1
fi

work=$(mktemp -d)
readonly work
trap 'rm -rf "$work"' EXIT

download() {
    local url="$1" sha256="$2" file="$3"

    curl --fail --silent --show-error --location --retry 3 --output "$file" "$url"
    sha256sum --check --quiet <<< "$sha256  $file"
}

download "$TOOL_URL" "$TOOL_SHA256" "$work/appimagetool"
download "$RUNTIME_URL" "$RUNTIME_SHA256" "$work/runtime"
chmod +x "$work/appimagetool"

appdir="$work/Commander.AppDir"
install -Dm755 "$binary" "$appdir/usr/bin/commander"
install -Dm644 "$root/packaging/linux/commander.desktop" "$appdir/usr/share/applications/commander.desktop"
install -Dm644 "$root/assets/fonts/barlow/OFL.txt" "$appdir/usr/share/doc/commander/Barlow-OFL.txt"
install -Dm644 "$root/assets/fonts/jost/OFL.txt" "$appdir/usr/share/doc/commander/Jost-OFL.txt"
install -Dm644 "$root/assets/rolling-stock/LICENSE.md" "$appdir/usr/share/doc/commander/rolling-stock-LICENSE.md"
for size in 32 48 64 128 256 512; do
    install -Dm644 "$root/assets/icons/commander-$size.png" \
        "$appdir/usr/share/icons/hicolor/${size}x${size}/apps/commander.png"
done
ln -s usr/bin/commander "$appdir/AppRun"
ln -s usr/share/applications/commander.desktop "$appdir/commander.desktop"
ln -s usr/share/icons/hicolor/256x256/apps/commander.png "$appdir/commander.png"
ln -s commander.png "$appdir/.DirIcon"

mkdir -p "$(dirname "$OUTPUT")"
# appimagetool is an AppImage too: extracting it avoids the need for FUSE
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 \
    "$work/appimagetool" --no-appstream --runtime-file "$work/runtime" "$appdir" "$OUTPUT"
