brlaser: Brother laser printer driver (Rust port, macOS ready)
==============================================================

brlaser is a CUPS driver for Brother laser printers. This fork is a Rust
rewrite of [pdewacht/brlaser](https://github.com/pdewacht/brlaser), packaged
so it can be installed on macOS as a small alternative to Brother's official
driver. It produces the same printer data as the C++ original, byte for
byte, except for a few deliberate fixes listed in the ChangeLog.

Although most Brother printers support a standard printer language
such as PCL or PostScript, not all do. If you have a monochrome
Brother laser printer (or multi-function device) and the other open
source drivers don't work, this one might help.

This driver has been reported to work with these printers:

* Brother DCP-1510 series
* Brother DCP-1600 series
* Brother DCP-1610W series
* Brother DCP-7010
* Brother DCP-7020
* Brother DCP-7030
* Brother DCP-7040
* Brother DCP-7055
* Brother DCP-7055W
* Brother DCP-7057
* Brother DCP-7060D
* Brother DCP-7065DN
* Brother DCP-7070DW
* Brother DCP-7080
* Brother DCP-7080D
* Brother DCP-8065DN
* Brother DCP-B7500D series
* Brother DCP-L2500D series
* Brother DCP-L2510D series
* Brother DCP-L2520D series
* Brother DCP-L2520DW series
* Brother DCP-L2537DW
* Brother DCP-L2540DW series
* Brother DCP-L2550DW series
* Brother DCP-L2560DW series
* Brother FAX-2820
* Brother FAX-2840
* Brother HL-1110 series
* Brother HL-1200 series
* Brother HL-1210W series
* Brother HL-1430 series
* Brother HL-2030 series
* Brother HL-2130 series
* Brother HL-2140 series
* Brother HL-2150N
* Brother HL-2220 series
* Brother HL-2230 series
* Brother HL-2240D series
* Brother HL-2250DN series
* Brother HL-2260
* Brother HL-2260D
* Brother HL-2270DW series
* Brother HL-2280DW
* Brother HL-5030 series
* Brother HL-5040 series
* Brother HL-5140 series
* Brother HL-5350DN series
* Brother HL-5370DW series
* Brother HL-5450DN series
* Brother HL-L1232W
* Brother HL-L2300D series
* Brother HL-L2305 series
* Brother HL-L2310D series
* Brother HL-L2320D series
* Brother HL-L2325DW
* Brother HL-L2335D series
* Brother HL-L2340D series
* Brother HL-L2350DW series
* Brother HL-L2360D series
* Brother HL-L2370DN series
* Brother HL-L2375DW series
* Brother HL-L2380DW series
* Brother HL-L2390DW
* Brother HL-L2400D
* Brother HL-L2400DW
* Brother HL-L2400DWE
* Brother HL-L2402D
* Brother HL-L2405W
* Brother HL-L2460DW
* Brother HL-L2480DW
* Brother HL-L5000D series
* Brother MFC-1810 series
* Brother MFC-1910W
* Brother MFC-7240
* Brother MFC-7320
* Brother MFC-7340
* Brother MFC-7360N
* Brother MFC-7365DN
* Brother MFC-7420
* Brother MFC-7440N
* Brother MFC-7460DN
* Brother MFC-7840W
* Brother MFC-7860DW
* Brother MFC-8440
* Brother MFC-8710DW
* Brother MFC-8860DN
* Brother MFC-9160
* Brother MFC-L2685DW
* Brother MFC-L2690DW
* Brother MFC-L2700DN series
* Brother MFC-L2700DW series
* Brother MFC-L2710DN series
* Brother MFC-L2710DW series
* Brother MFC-L2740DW series
* Brother MFC-L2750DW series
* Brother MFC-L2800DW
* Brother MFC-L5800DW series
* Fuji Xerox DocuPrint P265 dw
* Lenovo M7605D


Other printers
--------------

If your printer isn't included in the list above, just try selecting
any entry marked 'brlaser' and see if it works.

If it does, please create a new issue here in Github and include the
output of this command:

    sudo lpinfo --include-schemes usb -l -v

Then I'll be able to add a proper entry for your printer.


Installation on macOS
---------------------

Download `brlaser-<version>.pkg` from the
[releases page](../../releases) (or from the `brlaser-macos-pkg` artifact of
the latest CI run) and install it:

    sudo installer -pkg brlaser-6.0.0.pkg -target /

The package is not signed, so double-clicking it shows an "unidentified
developer" warning; use the command above, or right-click the file and pick
Open.

Then open System Settings > Printers & Scanners, click "Add Printer…",
select your printer, and under "Use" choose "Select Software…" and pick the
entry ending in "using brlaser v6" (for example "Brother HL-L2320D series,
using brlaser v6").

The package installs only:

* `/Library/Printers/brlaser/filter/rastertobrlaser` (the CUPS filter, a
  universal binary for Apple Silicon and Intel Macs)
* `/Library/Printers/PPDs/Contents/Resources/brlaser/*.ppd.gz` (one PPD per
  printer model)

If 1200 dpi pages come out twice too large, or not at all, try the other
setting of the "1200 DPI mode" option (in the printer's Options & Supplies,
or `lpadmin -p QUEUE -o brlaser1200Mode=Native` / `=Legacy`). L-series
models default to Native, older models to Legacy. Please open an issue if
your model needs the other default.

Run `macos/uninstall.sh` to remove it again.

### Building on macOS

You need the Xcode command line tools and [rustup](https://rustup.rs).

    ./macos/install.sh      # build and install directly, or
    ./macos/build-pkg.sh    # build dist/brlaser-<version>.pkg

Recent macOS versions don't allow installing anything into
`/usr/libexec/cups/filter`, so the PPDs in `macos/ppd/` refer to the filter
by its absolute path under `/Library/Printers`. They are generated from
`brlaser.drv.in` with `macos/gen-ppds.sh`.


Installation on Linux
---------------------

Many distributions ship the original C++ driver as `printer-driver-brlaser`,
which is the easiest option there. To use this version instead:

    cargo build --release
    sudo install -m 755 target/release/rastertobrlaser "$(cups-config --serverbin)/filter/"
    sed -e 's/@CMAKE_PROJECT_NAME@/brlaser/; s/@BRLASER_VERSION@/6/g' brlaser.drv.in \
      | sudo tee "$(cups-config --datadir)/drv/brlaser.drv" >/dev/null

You'll also need Ghostscript, in case that's not installed automatically.


Development
-----------

    cargo test --release

The code is laid out like the original:

* `src/line.rs`, `src/block.rs`, `src/job.rs`: the Brother raster encoder
* `src/raster.rs`: a small reader for CUPS raster (v1, v2, v3 and PWG), so
  the filter doesn't need libcups
* `src/bin/rastertobrlaser.rs`: the CUPS filter
* `src/bin/brdecode.rs`: debugging tool that turns printer data back into
  PBM images

`tests/golden.rs` checks the filter against output recorded from the C++
driver. `tools/compare-with-upstream.sh` builds the C++ driver and compares
the two on randomly generated rasters (needs cmake and libcups headers).
Where this fork deliberately prints something different, a patch in
`tools/upstream-patches/` teaches the C++ driver the same change before the
comparison, so every other byte is still checked.


Copyright
---------

Copyright © 2013 Peter De Wachter\
Rust port copyright © 2026 the brlaser contributors

brlaser is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 2 of the License, or
(at your option) any later version.

brlaser is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with brlaser.  If not, see <http://www.gnu.org/licenses/>.
