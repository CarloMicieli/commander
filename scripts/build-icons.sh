#!/usr/bin/env bash

# Creates the application icons in assets/icons/ from docs/images/commander.jpg.
# Run it again only when the image or the crop changes: the icons are committed.
#
# Requires ImageMagick 7. Usage: scripts/build-icons.sh

set -Eeuo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
readonly root
readonly SOURCE="$root/docs/images/commander.jpg"
# The head and the front of the locomotive: the whole figure is unreadable at small sizes
readonly CROP='512x512+201+122'

for size in 32 48 64 128 256 512; do
    magick "$SOURCE" -crop "$CROP" +repage -alpha set \
        \( -size 512x512 xc:none -fill white -draw 'roundrectangle 0,0 511,511 96,96' \) \
        -compose DstIn -composite \
        -filter Lanczos -resize "${size}x${size}" -strip \
        -define png:exclude-chunks=date,time \
        "$root/assets/icons/commander-$size.png"
done
