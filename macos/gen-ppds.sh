#!/bin/sh
# Regenerate macos/ppd/*.ppd from brlaser.drv.in. Needs ppdc (from the CUPS
# development tools; on Debian/Ubuntu: apt install cups-ppdc).
# The PPDs point at the filter by absolute path, because macOS doesn't allow
# installing into /usr/libexec/cups/filter.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
filter=/Library/Printers/brlaser/filter/rastertobrlaser
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sed -e 's/@CMAKE_PROJECT_NAME@/brlaser/' \
    -e 's/@BRLASER_VERSION@/6/g' \
    -e "s#Filter application/vnd.cups-raster 33 rastertobrlaser#Filter application/vnd.cups-raster 33 $filter#" \
    "$here/brlaser.drv.in" > "$tmp/brlaser.drv"
rm -f "$here"/macos/ppd/*.ppd
ppdc -d "$here/macos/ppd" "$tmp/brlaser.drv"
echo "Wrote $(ls "$here"/macos/ppd/*.ppd | wc -l) PPDs to macos/ppd"
