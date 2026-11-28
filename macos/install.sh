#!/bin/sh
# Build from source and install on this Mac (no .pkg needed).
# Usage: ./macos/install.sh        (asks for your password via sudo)
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
cargo build --release --locked --bin rastertobrlaser

filter_dir=/Library/Printers/brlaser/filter
# PPDs go directly in Resources: macOS CUPS doesn't search subdirectories.
ppd_dir=/Library/Printers/PPDs/Contents/Resources
sudo mkdir -p "$filter_dir" "$ppd_dir"
sudo install -m 755 -o root -g wheel target/release/rastertobrlaser "$filter_dir/"
for p in macos/ppd/*.ppd; do
  gzip -9 -n -c "$p" | sudo tee "$ppd_dir/brlaser-$(basename "$p").gz" >/dev/null
done
# Left behind by 6.0.0, which used a subdirectory that CUPS never read.
sudo rm -rf "$ppd_dir/brlaser"
sudo chown -R root:wheel /Library/Printers/brlaser "$ppd_dir"/brlaser-*.ppd.gz
sudo chmod 644 "$ppd_dir"/brlaser-*.ppd.gz
echo "Installed. Add your printer in System Settings > Printers & Scanners,"
echo "and pick the driver whose name ends in \"using brlaser v6\"."
