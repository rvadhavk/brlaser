// A quick-and-dirty tool to convert print files back to pbm images.
//
// Copyright 2013 Peter De Wachter
// Rust port copyright 2026 the brlaser contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 2 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

//! Usage: brdecode [print-file [output-prefix]]
//! Writes <prefix>-1.pbm, <prefix>-2.pbm, ... one per page.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, IsTerminal, Read, Write};

const MAX_LINE_SIZE: usize = 2000;

#[derive(Debug)]
enum DecodeError {
    UnexpectedEof,
    LineOverflow,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            DecodeError::UnexpectedEof => "Unexpected EOF",
            DecodeError::LineOverflow => "Unreasonable long line, aborting",
        })
    }
}

struct Decoder<R: Read> {
    input: io::Bytes<R>,
    page: Vec<Vec<u8>>,
    line: Vec<u8>,
    line_offset: usize,
}

impl<R: Read> Decoder<R> {
    fn getc(&mut self) -> Option<u8> {
        self.input.next().and_then(|r| r.ok())
    }

    fn get(&mut self) -> Result<u8, DecodeError> {
        self.getc().ok_or(DecodeError::UnexpectedEof)
    }

    fn read_overflow(&mut self) -> Result<u32, DecodeError> {
        let mut sum = 0u32;
        loop {
            let ch = self.get()?;
            sum += ch as u32;
            if ch != 255 {
                return Ok(sum);
            }
        }
    }

    fn make_room(&mut self, offset: usize, count: usize) -> Result<(), DecodeError> {
        let end = self.line_offset + offset + count;
        if end > self.line.len() {
            if end > MAX_LINE_SIZE {
                return Err(DecodeError::LineOverflow);
            }
            self.line.resize(end, 0);
        }
        self.line_offset += offset;
        Ok(())
    }

    fn read_repeat(&mut self, cmd: u8) -> Result<(), DecodeError> {
        // The C++ version keeps these in uint16_t; mimic the wraparound.
        let mut offset = ((cmd >> 5) & 3) as u16;
        if offset == 3 {
            offset = offset.wrapping_add(self.read_overflow()? as u16);
        }
        let mut count = (cmd & 31) as u16;
        if count == 31 {
            count = count.wrapping_add(self.read_overflow()? as u16);
        }
        let count = count.wrapping_add(2) as usize;
        let data = self.get()?;
        self.make_room(offset as usize, count)?;
        let start = self.line_offset;
        self.line[start..start + count].fill(data);
        self.line_offset += count;
        Ok(())
    }

    fn read_substitute(&mut self, cmd: u8) -> Result<(), DecodeError> {
        let mut offset = ((cmd >> 3) & 15) as u16;
        if offset == 15 {
            offset = offset.wrapping_add(self.read_overflow()? as u16);
        }
        let mut count = (cmd & 7) as u16;
        if count == 7 {
            count = count.wrapping_add(self.read_overflow()? as u16);
        }
        let count = count.wrapping_add(1) as usize;
        self.make_room(offset as usize, count)?;
        for _ in 0..count {
            let b = self.get()?;
            let pos = self.line_offset;
            self.line[pos] = b;
            self.line_offset += 1;
        }
        Ok(())
    }

    fn read_edit(&mut self) -> Result<(), DecodeError> {
        let cmd = self.get()?;
        if cmd & 0x80 != 0 {
            self.read_repeat(cmd)
        } else {
            self.read_substitute(cmd)
        }
    }

    fn read_line(&mut self) -> Result<(), DecodeError> {
        let num_edits = self.get()?;
        if num_edits == 255 {
            self.line.clear();
        } else {
            self.line_offset = 0;
            for _ in 0..num_edits {
                self.read_edit()?;
            }
        }
        self.page.push(self.line.clone());
        Ok(())
    }

    fn read_block(&mut self) -> Result<(), DecodeError> {
        let mut count = self.get()? as u32;
        count = count * 256 + self.get()? as u32;
        for _ in 0..count {
            self.read_line()?;
        }
        Ok(())
    }

    fn read_page(&mut self) -> Result<bool, DecodeError> {
        let mut in_esc = false;
        self.page.clear();
        self.line.clear();
        while let Some(ch) = self.getc() {
            if ch == b'\x0c' {
                break;
            } else if ch == 0o33 {
                in_esc = true;
            } else if in_esc && ch == b'w' {
                self.read_block()?;
            } else if in_esc && ch.is_ascii_uppercase() {
                in_esc = false;
            }
        }
        Ok(!self.page.is_empty())
    }

    fn write_pnm<W: Write>(&self, f: &mut W) -> io::Result<()> {
        let height = self.page.len();
        let width = self.page.iter().map(|l| l.len()).max().unwrap_or(0);
        writeln!(f, "P4 {} {}", width * 8, height)?;
        let empty = vec![0u8; width];
        for l in &self.page {
            f.write_all(l)?;
            f.write_all(&empty[..width - l.len()])?;
        }
        Ok(())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (in_filename, out_prefix) = match args.len() {
        n if n > 2 => (Some(args[1].clone()), args[2].clone()),
        2 => (Some(args[1].clone()), args[1].clone()),
        _ => (None, "page".to_string()),
    };

    let input: Box<dyn Read> = match &in_filename {
        Some(name) => match File::open(name) {
            Ok(f) => Box::new(f),
            Err(_) => {
                eprintln!("Can't open file \"{name}\"");
                std::process::exit(1);
            }
        },
        None => {
            if io::stdin().is_terminal() {
                eprintln!("No filename given and no input on stdin");
                std::process::exit(1);
            }
            Box::new(io::stdin())
        }
    };

    let mut dec = Decoder {
        input: BufReader::new(input).bytes(),
        page: Vec::new(),
        line: Vec::new(),
        line_offset: 0,
    };

    let mut page_num = 1;
    loop {
        match dec.read_page() {
            Ok(true) => {}
            Ok(false) => break,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        let out_filename = format!("{out_prefix}-{page_num}.pbm");
        let file = match File::create(&out_filename) {
            Ok(f) => f,
            Err(_) => {
                eprintln!("Can't write file \"{out_filename}\"");
                std::process::exit(1);
            }
        };
        let mut w = BufWriter::new(file);
        if dec.write_pnm(&mut w).and_then(|_| w.flush()).is_err() {
            eprintln!("Can't write file \"{out_filename}\"");
            std::process::exit(1);
        }
        eprintln!("{out_filename}");
        page_num += 1;
    }
}
