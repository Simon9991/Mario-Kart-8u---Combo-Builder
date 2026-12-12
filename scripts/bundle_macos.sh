#!/usr/bin/env bash
# builds a universal (Apple Silicon + Intel) app bundle and zips it into target/dist
set -euo pipefail

APP_NAME="MK8 Combo Builder"
BINARY_NAME="combo_builder_mk8"
TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)

cd "$(dirname "$0")/.."

VERSION=$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)
DIST_DIR="target/dist"
APP_DIR="$DIST_DIR/$APP_NAME.app"
ARCHIVE="$DIST_DIR/$BINARY_NAME-v$VERSION-macos-universal.zip"
BINARIES=()

export MACOSX_DEPLOYMENT_TARGET="10.15.7"

for target in "${TARGETS[@]}"; do
    rustup target add "$target"
    cargo build --release --locked --target "$target"
    BINARIES+=("target/$target/release/$BINARY_NAME")
done

rm -rf "$APP_DIR" "$ARCHIVE"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
lipo -create -output "$APP_DIR/Contents/MacOS/$BINARY_NAME" "${BINARIES[@]}"
sed "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist > "$APP_DIR/Contents/Info.plist"
cp assets/icon.icns "$APP_DIR/Contents/Resources/icon.icns"

# ad-hoc signature: required to run on Apple Silicon, it does not satisfy Gatekeeper
codesign --force --sign - "$APP_DIR"

ditto -c -k --keepParent "$APP_DIR" "$ARCHIVE"
echo "created $ARCHIVE"
