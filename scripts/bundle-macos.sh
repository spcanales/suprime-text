#!/bin/sh
# Builds a local, ad-hoc signed bundle without installing or replacing other apps.
set -eu
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}/release"
if [ "${1:-}" != "--skip-build" ]; then cargo build --locked --release; fi
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
bundle="$target/Suprime Text.app"
contents="$bundle/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
cp "$target/suprime-text" "$contents/MacOS/suprime-text"
cp "packaging/macos/Suprime Text.icns" LICENSE "$contents/Resources/"
sed "s/__VERSION__/$version/g" packaging/macos/Info.plist > "$contents/Info.plist"
plutil -lint "$contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
echo "$bundle"
