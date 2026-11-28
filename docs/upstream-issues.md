# Upstream issue triage

Status of every open issue and pull request on
[pdewacht/brlaser](https://github.com/pdewacht/brlaser) as of November 2026
(144 issues, 5 PRs), and what this fork does about each. Issue numbers are
upstream ones.

## Fixed in this fork

### Printers added to `brlaser.drv.in` (no filter change)

63 models from "my printer works" reports and from PRs #157, #166 and #179.
Each one has its own PPD now, so CUPS can pick it automatically.

| Issues | Model |
| --- | --- |
| #173, #238 | DCP-1610W series |
| #213 | DCP-7010 |
| #141 | DCP-7020 |
| #211 | DCP-7057 |
| PR #166 | DCP-7070DW |
| #172 | DCP-8065DN |
| #221, #240 | DCP-B7500D series (also fixes #240 for this model: CUPS now advertises duplex) |
| #66, #192, #100 | DCP-L2510D series |
| #87 | DCP-L2537DW |
| #102, #177 | DCP-L2550DW series |
| #210 | DCP-L2560DW series |
| #176 | FAX-2820 |
| #189 | FAX-2840 |
| #40 | HL-1210W series |
| #229 | HL-1430 series |
| #63, #131, #158 | HL-2130 series (HL-2132) |
| #69 | HL-2150N |
| #147 | HL-2230 series |
| #121, #143, #194, PR #157 | HL-2240D series |
| #101 | HL-2250DN series |
| #185 | HL-2260 |
| #201 | HL-2260D |
| #128, #217 | HL-2280DW |
| #94 | HL-5040 series |
| #193, #236 | HL-5140 series |
| PR #179 | HL-5350DN series, HL-5370DW series |
| #195, #237 | HL-5450DN series |
| PR #179 | HL-L1232W |
| #112 | HL-L2305 series |
| #79, #151, #161, #165 | HL-L2310D series |
| PR #179 | HL-L2325DW |
| #190 | HL-L2335D series |
| #103, #120, #196, #224, #234 | HL-L2350DW series |
| #162 | HL-L2370DN series |
| #90 | HL-L2380DW series |
| #231 | HL-L2400D |
| PR #179 | HL-L2400DW |
| #207, #212 | HL-L2400DWE |
| #205, #219, #244 | HL-L2402D |
| #249 | HL-L2405W |
| #216, #222, #232 | HL-L2460DW |
| PR #179 | HL-L2480DW |
| #156 | HL-L5000D series |
| #109 | MFC-1810 series |
| #115 | MFC-7320 |
| #77, #84 | MFC-7340 |
| #144 | MFC-7440N |
| #187 | MFC-7860DW |
| #208 | MFC-8440 |
| #50 | MFC-8710DW |
| #129 | MFC-8860DN |
| #182 | MFC-9160 |
| PR #179 | MFC-L2685DW |
| #209 | MFC-L2690DW |
| #114 | MFC-L2700DN series |
| #134, #246 | MFC-L2700DW series |
| #130 | MFC-L2710DN series |
| #227 | MFC-L2740DW series |
| #57 | MFC-L2750DW series |
| PR #179 | MFC-L2800DW |
| #225 | MFC-L5800DW series |
| #150 | Fuji Xerox DocuPrint P265 dw |

The entries marked "PR #179" come from reports on the
[Owl-Maintain/brlaser](https://github.com/Owl-Maintain/brlaser) fork rather
than upstream issues.

Left out on purpose: HL-2240 (non-duplex; PR #179 cited #194, which is
really an HL-2240D), Lenovo LJ2650DN (#142 asks for support, nobody tested
it), HL-L2440DW (reports only say there is no entry), HL-5250DN (#119 says
it does not work), HL-2040 (#239 prints but with a dark stripe; may be the
printer), MFC-L5750DW (#241, no test result in the report).

### Filter fixes (intentional output changes)

| Issues | Problem | Fix |
| --- | --- | --- |
| #100, #212, #216, PR #169, PR #180 | Printer keeps duplexing when it shouldn't, back sides are garbage | Send `ESC&l0S` for simplex pages, as Brother's driver does |
| #75, #224, #208, #154 (partly) | 1200 dpi output twice too large on L-series printers | New "1200 DPI mode" option; L-series models default to `RESOLUTION = 1200`, which #75 confirmed on three printers |

## Already fixed before this fork

- #40, #66, #106, #139, #152: complex pages and images silently not
  printing. Fixed on upstream master by 9d7ddda (smaller bands), which this
  fork is based on; users confirmed it in #40 and #139.
- #85, #73, #145, #149: requests for a release or maintenance. This fork
  has CI-built packages.
- #214, #218, #123: building the C++ driver (Apple linker flags, CMake
  versions, CUPS 1.1). The Rust filter doesn't link libcups and doesn't
  use CMake.
- #243, #248: installing on modern macOS. This fork ships a `.pkg`. For
  the FAX-2940 in #248 the FAX-2840 entry is the closest thing to try.

## Needs someone with the printer

- #29, #113, #215 (HL-1110), #229 (HL-1430): 1200 dpi doesn't work and
  the HL-1110 runs out of memory. The 1200 dpi choice is defined for every
  model, so these printers still offer it. The HL-1110 may need a 600x300
  mode that nobody has worked out.
- #154 (HL-L2312D): Windows sends `RESOLUTION=TR1200`. Worth trying if
  Native mode isn't enough.
- #208, #210, #162: margins. The PPDs use 8/8/8/16 pt hardware margins;
  Brother uses slightly different ones. Needs measured test prints.
- #49, #168, #137, #174, #199, #95, #82, #89, #64, #93, #105, #230, #202,
  #163, #164, #173, #191: individual documents or setups that fail. Most
  logs point at the PDF/Ghostscript stage or the network setup rather than
  the filter. Each needs a reproduction on the reporter's printer.
- #156 (HL-L5000D stalls between pages), #191 (HL-L2312D prints garbage).
- #91: custom page sizes. Brother's PJL has no documented command for
  arbitrary sizes.
- PR #180 also adds tumble (short-edge) duplex, a toner density option
  and HD1200A/B modes. None of them was confirmed on real hardware, and
  the density code sends `DENSITY=-100` when used with older PPDs, so
  they weren't ported.

## Not applicable

- Inkjet printers: #74, #78, #88, #98, #104, #110, #118, #127, #159, #200,
  #226.
- Color lasers: #83, #97, #146, #155, #198.
- Other things: scanners (#188), Haiku (#235), a JavaScript port (#242),
  thank-you notes (#138, #160), a CUPS warning about orientation that isn't
  from brlaser (#172), manual duplex (#183; CUPS has no driver hook for
  it), MFC-7340 duplex (#233; the printer has no duplex unit), MFC-1910W
  not listed (#117; it is in the list, the report has no details).
