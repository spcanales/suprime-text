#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
setdir="$tmp/Suprime.iconset"
mkdir "$setdir"
for size in 16 32 128 256 512; do
  magick assets/icon.png -resize "${size}x${size}" -depth 8 "PNG32:$setdir/icon_${size}x${size}.png"
  magick assets/icon.png -resize "$((2*size))x$((2*size))" -depth 8 "PNG32:$setdir/icon_${size}x${size}@2x.png"
done
cp "$setdir/icon_512x512.png" packaging/linux/suprime-text.png
magick assets/icon.png -define icon:auto-resize=256,128,64,48,32,24,16 packaging/windows/suprime-text.ico
iconutil -c icns "$setdir" -o "packaging/macos/Suprime Text.icns"
rm -rf "$tmp"
