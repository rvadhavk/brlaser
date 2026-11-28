#!/bin/sh
# Build a universal (Apple Silicon + Intel) rastertobrlaser and package it,
# with the PPDs, as dist/brlaser-<version>.pkg. Run on macOS with Xcode
# command line tools and rustup installed.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
export MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET:-11.0}
for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --target "$t" --bin rastertobrlaser
done

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root="$stage/root"
# The PPDs must sit directly in Resources: on macOS, cups-driverd does not
# look in subdirectories there, so a brlaser/ folder would be invisible to
# Add Printer. The brlaser- prefix keeps them apart from other drivers' PPDs.
ppd_dir="$root/Library/Printers/PPDs/Contents/Resources"
mkdir -p "$root/Library/Printers/brlaser/filter" "$ppd_dir"
lipo -create -output "$root/Library/Printers/brlaser/filter/rastertobrlaser" \
  target/aarch64-apple-darwin/release/rastertobrlaser \
  target/x86_64-apple-darwin/release/rastertobrlaser
chmod 755 "$root/Library/Printers/brlaser/filter/rastertobrlaser"
if [ -n "${CODESIGN_IDENTITY:-}" ]; then
  codesign --force --options runtime --timestamp -s "$CODESIGN_IDENTITY" \
    "$root/Library/Printers/brlaser/filter/rastertobrlaser"
fi
for p in macos/ppd/*.ppd; do
  gzip -9 -n -c "$p" > "$ppd_dir/brlaser-$(basename "$p").gz"
done
chmod 644 "$ppd_dir"/brlaser-*.ppd.gz

mkdir -p dist
pkgbuild --root "$root" \
  --identifier io.github.brlaser.driver \
  --version "$version" \
  --ownership recommended \
  --install-location / \
  --scripts macos/pkg-scripts \
  ${PKG_SIGN_IDENTITY:+--sign "$PKG_SIGN_IDENTITY"} \
  "dist/brlaser-$version.pkg"
echo "Built dist/brlaser-$version.pkg"
