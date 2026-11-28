#!/bin/sh
# Build from source and install on this Mac (no .pkg needed).
# Usage: ./macos/install.sh        (asks for your password via sudo)
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
cargo build --release --locked --bin rastertobrlaser

filter_dir=/Library/Printers/brlaser/filter
ppd_dir=/Library/Printers/PPDs/Contents/Resources/brlaser
sudo mkdir -p "$filter_dir" "$ppd_dir"
sudo install -m 755 -o root -g wheel target/release/rastertobrlaser "$filter_dir/"
for p in macos/ppd/*.ppd; do
  gzip -9 -n -c "$p" | sudo tee "$ppd_dir/$(basename "$p").gz" >/dev/null
done
sudo chown -R root:wheel /Library/Printers/brlaser "$ppd_dir"
sudo chmod 644 "$ppd_dir"/*
echo "Installed. Add your printer in System Settings > Printers & Scanners,"
echo "and pick the driver whose name ends in \"using brlaser v6\"."
