#!/bin/sh
# Remove brlaser. Printers that use it must be removed or switched to another
# driver in System Settings > Printers & Scanners.
set -eu
sudo rm -rf /Library/Printers/brlaser /Library/Printers/PPDs/Contents/Resources/brlaser
sudo rm -f /Library/Printers/PPDs/Contents/Resources/brlaser-*.ppd.gz
sudo pkgutil --forget io.github.brlaser.driver >/dev/null 2>&1 || true
echo "brlaser removed."
