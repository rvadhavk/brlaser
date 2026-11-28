// This file is part of the brlaser printer driver.
//
// Copyright 2013 Peter De Wachter
// Rust port copyright 2026 the brlaser contributors
//
// brlaser is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 2 of the License, or
// (at your option) any later version.
//
// brlaser is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with brlaser.  If not, see <http://www.gnu.org/licenses/>.

//! PJL/PCL job framing around the encoded raster data.

use crate::block::Block;
use crate::line::{encode_line, encode_line_ref};
use std::io::{self, Write};

/// Per-page settings. Strings are raw bytes because they come straight from
/// the raster header and are written to the printer as-is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageParams {
    pub num_copies: i32,
    pub resolution: i32,
    pub duplex: bool,
    pub economode: bool,
    /// How to ask for 1200 dpi: false sends RESOLUTION = 600 with
    /// RAS1200MODE (what upstream always did, right for older models);
    /// true sends RESOLUTION = 1200, which newer L-series printers need or
    /// they print the page twice too large.
    pub native_1200: bool,
    pub sourcetray: Vec<u8>,
    pub mediatype: Vec<u8>,
    pub papersize: Vec<u8>,
}

pub struct Job<W: Write> {
    out: W,
    job_name: Vec<u8>,
    page_params: PageParams,
    pages: u32,
}

impl<W: Write> Job<W> {
    pub fn new(out: W, job_name: &[u8]) -> Self {
        // Delete dubious characters from job name
        let job_name = job_name
            .iter()
            .map(|&c| {
                if !(32..127).contains(&c) || c == b'"' || c == b'\\' {
                    b' '
                } else {
                    c
                }
            })
            .collect();
        Job {
            out,
            job_name,
            page_params: PageParams::default(),
            pages: 0,
        }
    }

    pub fn pages(&self) -> u32 {
        self.pages
    }

    /// Write the end-of-job trailer (if any page was printed) and return the
    /// output stream. Call this instead of just dropping the job; the C++
    /// version did this in its destructor.
    pub fn finish(mut self) -> io::Result<W> {
        if self.pages != 0 {
            self.end_job()?;
        }
        self.out.flush()?;
        Ok(self.out)
    }

    fn begin_job(&mut self) -> io::Result<()> {
        self.out.write_all(&[0u8; 128])?;
        self.out.write_all(b"\x1b%-12345X@PJL\n")?;
        self.out.write_all(b"@PJL JOB NAME=\"")?;
        self.out.write_all(&self.job_name)?;
        self.out.write_all(b"\"\n")
    }

    fn end_job(&mut self) -> io::Result<()> {
        self.out.write_all(b"\x1b%-12345X@PJL\n")?;
        self.out.write_all(b"@PJL EOJ NAME=\"")?;
        self.out.write_all(&self.job_name)?;
        self.out.write_all(b"\"\n")?;
        self.out.write_all(b"\x1b%-12345X\n")
    }

    fn write_page_header(&mut self) -> io::Result<()> {
        let p = &self.page_params;
        let o = &mut self.out;
        o.write_all(b"\x1b%-12345X@PJL\n")?;
        if p.resolution != 1200 {
            o.write_all(b"@PJL SET RAS1200MODE = FALSE\n")?;
            writeln!(o, "@PJL SET RESOLUTION = {}", p.resolution)?;
        } else {
            o.write_all(b"@PJL SET RAS1200MODE = TRUE\n")?;
            if p.native_1200 {
                o.write_all(b"@PJL SET RESOLUTION = 1200\n")?;
            } else {
                o.write_all(b"@PJL SET RESOLUTION = 600\n")?;
            }
        }
        writeln!(
            o,
            "@PJL SET ECONOMODE = {}",
            if p.economode { "ON" } else { "OFF" }
        )?;
        for (key, value) in [
            (&b"SOURCETRAY"[..], &p.sourcetray),
            (&b"MEDIATYPE"[..], &p.mediatype),
            (&b"PAPER"[..], &p.papersize),
        ] {
            o.write_all(b"@PJL SET ")?;
            o.write_all(key)?;
            o.write_all(b" = ")?;
            o.write_all(value)?;
            o.write_all(b"\n")?;
        }
        o.write_all(b"@PJL SET PAGEPROTECT = AUTO\n")?;
        o.write_all(b"@PJL SET ORIENTATION = PORTRAIT\n")?;
        o.write_all(b"@PJL ENTER LANGUAGE = PCL\n")?;

        o.write_all(b"\x1bE")?;
        write!(o, "\x1b&l{}X", p.num_copies.max(1))?;

        // Always state the duplex mode. Some printers (HL-L2350DW,
        // DCP-L2510D) otherwise keep duplexing after an earlier duplex job,
        // printing garbage on the back of every sheet. Brother's own driver
        // sends ESC&l0S too. Upstream C++ sends nothing for simplex.
        o.write_all(if p.duplex { b"\x1b&l2S" } else { b"\x1b&l0S" })?;
        Ok(())
    }

    /// Encode one page. `nextline` fills its buffer with the next raster
    /// line and returns false when no more data is available.
    pub fn encode_page<F>(
        &mut self,
        params: &PageParams,
        lines: u32,
        linesize: usize,
        mut nextline: F,
    ) -> io::Result<()>
    where
        F: FnMut(&mut [u8]) -> bool,
    {
        if self.pages == 0 {
            self.begin_job()?;
        }
        self.pages += 1;

        if self.page_params != *params {
            self.page_params = params.clone();
            self.write_page_header()?;
        }

        let mut line = vec![0u8; linesize];
        let mut reference = vec![0u8; linesize];
        let mut block = Block::new();

        if !nextline(&mut line) {
            return Ok(());
        }
        block.add_line(encode_line(&line));
        std::mem::swap(&mut line, &mut reference);

        self.out.write_all(b"\x1b*b1030m")?;

        // XXX brother driver uses 128 lines per band
        const LINES_PER_BAND: u32 = 64;

        let mut i = 1;
        while i < lines && nextline(&mut line) {
            let encoded = if i % LINES_PER_BAND == 0 {
                block.flush(&mut self.out)?;
                encode_line(&line)
            } else {
                let encoded = encode_line_ref(&line, &reference);
                if block.line_fits(encoded.len()) {
                    encoded
                } else {
                    block.flush(&mut self.out)?;
                    encode_line(&line)
                }
            };
            block.add_line(encoded);
            std::mem::swap(&mut line, &mut reference);
            i += 1;
        }

        block.flush(&mut self.out)?;
        self.out.write_all(b"1030M\x0c")?;
        self.out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_job_produces_no_output() {
        // Ported from test/test_job.cc
        let j = Job::new(Vec::new(), b"name");
        assert!(j.finish().unwrap().is_empty());
    }

    #[test]
    fn job_name_is_sanitised() {
        let mut j = Job::new(Vec::new(), b"a\"b\\c\x01d\xffe");
        let p = PageParams {
            resolution: 600,
            sourcetray: b"AUTO".to_vec(),
            ..Default::default()
        };
        j.encode_page(&p, 1, 1, |b| {
            b[0] = 0;
            true
        })
        .unwrap();
        let out = j.finish().unwrap();
        let needle = b"@PJL JOB NAME=\"a b c d e\"\n";
        assert!(out.windows(needle.len()).any(|w| w == needle));
    }

    fn page(duplex: bool) -> PageParams {
        PageParams {
            num_copies: 1,
            resolution: 600,
            duplex,
            sourcetray: b"AUTO".to_vec(),
            mediatype: b"PLAIN".to_vec(),
            papersize: b"A4".to_vec(),
            ..Default::default()
        }
    }

    fn count(haystack: &[u8], needle: &[u8]) -> usize {
        haystack
            .windows(needle.len())
            .filter(|w| *w == needle)
            .count()
    }

    #[test]
    fn duplex_pages_send_duplex_command() {
        // Two duplex pages with the same settings: one page header, one
        // duplex command (the printer keeps the setting for the job).
        let mut j = Job::new(Vec::new(), b"d");
        for _ in 0..2 {
            j.encode_page(&page(true), 2, 4, |b| {
                b.fill(0x0f);
                true
            })
            .unwrap();
        }
        let out = j.finish().unwrap();
        assert_eq!(count(&out, b"\x1b&l2S"), 1);
        assert_eq!(count(&out, b"@PJL ENTER LANGUAGE = PCL"), 1);
        let header_end = out.windows(8).position(|w| w == b"\x1b*b1030m").unwrap();
        assert!(out[..header_end].ends_with(b"\x1bE\x1b&l1X\x1b&l2S"));
    }

    #[test]
    fn simplex_pages_send_simplex_command() {
        let mut j = Job::new(Vec::new(), b"s");
        j.encode_page(&page(false), 1, 4, |b| {
            b.fill(1);
            true
        })
        .unwrap();
        let out = j.finish().unwrap();
        assert_eq!(count(&out, b"\x1b&l2S"), 0);
        assert_eq!(count(&out, b"\x1b&l0S"), 1);
        let header_end = out.windows(8).position(|w| w == b"\x1b*b1030m").unwrap();
        assert!(out[..header_end].ends_with(b"\x1bE\x1b&l1X\x1b&l0S"));
    }

    #[test]
    fn resolution_1200_modes() {
        for (native, expect) in [
            (false, &b"RESOLUTION = 600\n"[..]),
            (true, b"RESOLUTION = 1200\n"),
        ] {
            let mut j = Job::new(Vec::new(), b"r");
            let p = PageParams {
                resolution: 1200,
                native_1200: native,
                ..page(false)
            };
            j.encode_page(&p, 1, 4, |b| {
                b.fill(1);
                true
            })
            .unwrap();
            let out = j.finish().unwrap();
            assert_eq!(count(&out, b"@PJL SET RAS1200MODE = TRUE\n"), 1);
            assert_eq!(count(&out, expect), 1);
        }
        // The flag has no effect at other resolutions.
        let mut j = Job::new(Vec::new(), b"r");
        let p = PageParams {
            native_1200: true,
            ..page(false)
        };
        j.encode_page(&p, 1, 4, |b| {
            b.fill(1);
            true
        })
        .unwrap();
        let out = j.finish().unwrap();
        assert_eq!(
            count(&out, b"RAS1200MODE = FALSE\n@PJL SET RESOLUTION = 600\n"),
            1
        );
    }

    #[test]
    fn switching_duplex_rewrites_page_header() {
        let mut j = Job::new(Vec::new(), b"m");
        for d in [false, true, true, false] {
            j.encode_page(&page(d), 1, 4, |b| {
                b.fill(1);
                true
            })
            .unwrap();
        }
        let out = j.finish().unwrap();
        assert_eq!(count(&out, b"@PJL ENTER LANGUAGE = PCL"), 3);
        assert_eq!(count(&out, b"\x1b&l2S"), 1);
        assert_eq!(count(&out, b"\x1b&l0S"), 2);
    }
}
