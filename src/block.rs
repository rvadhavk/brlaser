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

//! A block groups encoded lines into one `<ESC>*b...w` raster transfer.

use std::io::{self, Write};

const MAX_BLOCK_SIZE: usize = 16350;

#[derive(Default)]
pub struct Block {
    lines: Vec<Vec<u8>>,
    line_bytes: usize,
}

impl Block {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.line_bytes == 0
    }

    pub fn add_line(&mut self, line: Vec<u8>) {
        assert!(!line.is_empty());
        assert!(self.line_fits(line.len()));
        self.line_bytes += line.len();
        self.lines.push(line);
    }

    pub fn line_fits(&self, size: usize) -> bool {
        self.line_bytes + size < MAX_BLOCK_SIZE
    }

    pub fn flush<W: Write>(&mut self, out: &mut W) -> io::Result<()> {
        if !self.is_empty() {
            // The C++ version prints the line count with %c, so only the low
            // byte is written. Blocks never hold more than 64 lines.
            write!(out, "{}w", self.line_bytes + 2)?;
            out.write_all(&[0, self.lines.len() as u8])?;
            for line in &self.lines {
                out.write_all(line)?;
            }
            self.line_bytes = 0;
            self.lines.clear();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // Ported from test/test_block.cc
    use super::*;

    #[test]
    fn created_empty() {
        assert!(Block::new().is_empty());
    }

    #[test]
    fn adding_a_line_makes_it_non_empty() {
        let mut b = Block::new();
        b.add_line(vec![1]);
        assert!(!b.is_empty());
    }

    #[test]
    fn size_limit_about_16k() {
        let mut b = Block::new();
        for _ in 0..16 {
            assert!(b.line_fits(1000));
            b.add_line(vec![0; 1000]);
        }
        assert!(!b.line_fits(400));
    }

    #[test]
    fn flushing_empty_block_does_nothing() {
        let mut b = Block::new();
        let mut f = Vec::new();
        b.flush(&mut f).unwrap();
        assert!(f.is_empty());
    }

    #[test]
    fn flush_writes_header_and_lines() {
        let mut b = Block::new();
        for n in 1..6u8 {
            b.add_line(vec![n, n]);
        }
        let mut f = Vec::new();
        b.flush(&mut f).unwrap();
        assert_eq!(f, b"12w\x00\x05\x01\x01\x02\x02\x03\x03\x04\x04\x05\x05");
    }

    #[test]
    fn empty_after_flush() {
        let mut b = Block::new();
        b.add_line(vec![1]);
        let mut f = Vec::new();
        b.flush(&mut f).unwrap();
        assert!(b.is_empty());
    }
}
