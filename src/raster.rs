// This file is part of the brlaser printer driver.
//
// Copyright 2026 the brlaser contributors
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

//! A minimal reader for the CUPS raster format (v1 "RaSt", v2 "RaS2",
//! v3 "RaS3", either byte order; PWG raster is v2 big-endian).
//!
//! It mirrors what libcups' `cupsRasterReadHeader2` and
//! `cupsRasterReadPixels` do for whole-line reads, so the filter doesn't
//! need to link against libcups. Apple raster ("UNIR") is not supported; it
//! is always 8 bits or more per pixel, which brlaser can't print anyway.

use std::io::{self, Read};

const SYNC_V1: u32 = 0x5261_5374; // "RaSt"
const SYNC_V2: u32 = 0x5261_5332; // "RaS2"
const SYNC_V3: u32 = 0x5261_5333; // "RaS3"

/// sizeof(cups_page_header_t)
const HEADER_V1_LEN: usize = 420;
/// sizeof(cups_page_header2_t)
const HEADER_V2_LEN: usize = 1796;

pub const CSPACE_W: u32 = 0;
pub const CSPACE_RGB: u32 = 1;
pub const CSPACE_K: u32 = 3;
pub const CSPACE_RGBW: u32 = 17;
pub const CSPACE_SW: u32 = 18;
pub const CSPACE_SRGB: u32 = 19;
pub const CSPACE_ADOBERGB: u32 = 20;

pub const ORDER_CHUNKED: u32 = 0;
pub const ORDER_PLANAR: u32 = 2;

/// The fields of `cups_page_header2_t`. Strings are kept as raw bytes up to
/// (not including) the first NUL.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageHeader {
    pub media_class: Vec<u8>,
    pub media_color: Vec<u8>,
    pub media_type: Vec<u8>,
    pub output_type: Vec<u8>,
    pub advance_distance: u32,
    pub advance_media: u32,
    pub collate: u32,
    pub cut_media: u32,
    pub duplex: u32,
    pub hw_resolution: [u32; 2],
    pub imaging_bounding_box: [u32; 4],
    pub insert_sheet: u32,
    pub jog: u32,
    pub leading_edge: u32,
    pub margins: [u32; 2],
    pub manual_feed: u32,
    pub media_position: u32,
    pub media_weight: u32,
    pub mirror_print: u32,
    pub negative_print: u32,
    pub num_copies: u32,
    pub orientation: u32,
    pub output_face_up: u32,
    pub page_size: [u32; 2],
    pub separations: u32,
    pub tray_switch: u32,
    pub tumble: u32,
    pub cups_width: u32,
    pub cups_height: u32,
    pub cups_media_type: u32,
    pub cups_bits_per_color: u32,
    pub cups_bits_per_pixel: u32,
    pub cups_bytes_per_line: u32,
    pub cups_color_order: u32,
    pub cups_color_space: u32,
    pub cups_compression: u32,
    pub cups_row_count: u32,
    pub cups_row_feed: u32,
    pub cups_row_step: u32,
    pub cups_num_colors: u32,
    pub cups_borderless_scaling_factor: f32,
    pub cups_page_size: [f32; 2],
    pub cups_imaging_bbox: [f32; 4],
    pub cups_integer: [u32; 16],
    pub cups_real: [f32; 16],
    pub cups_string: [Vec<u8>; 16],
    pub cups_marker_type: Vec<u8>,
    pub cups_rendering_intent: Vec<u8>,
    pub cups_page_size_name: Vec<u8>,
}

fn c_string(b: &[u8]) -> Vec<u8> {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end].to_vec()
}

impl PageHeader {
    /// Parse a header. `raw` is always 1796 bytes; for v1 streams only the
    /// first 420 are filled in and the rest are zero, like libcups does.
    fn parse(raw: &[u8; HEADER_V2_LEN], big_endian: bool) -> PageHeader {
        let mut pos = 256usize;
        let mut next = || {
            let b = [raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]];
            pos += 4;
            if big_endian {
                u32::from_be_bytes(b)
            } else {
                u32::from_le_bytes(b)
            }
        };
        let mut h = PageHeader {
            media_class: c_string(&raw[0..64]),
            media_color: c_string(&raw[64..128]),
            media_type: c_string(&raw[128..192]),
            output_type: c_string(&raw[192..256]),
            ..Default::default()
        };
        h.advance_distance = next();
        h.advance_media = next();
        h.collate = next();
        h.cut_media = next();
        h.duplex = next();
        h.hw_resolution = [next(), next()];
        h.imaging_bounding_box = [next(), next(), next(), next()];
        h.insert_sheet = next();
        h.jog = next();
        h.leading_edge = next();
        h.margins = [next(), next()];
        h.manual_feed = next();
        h.media_position = next();
        h.media_weight = next();
        h.mirror_print = next();
        h.negative_print = next();
        h.num_copies = next();
        h.orientation = next();
        h.output_face_up = next();
        h.page_size = [next(), next()];
        h.separations = next();
        h.tray_switch = next();
        h.tumble = next();
        h.cups_width = next();
        h.cups_height = next();
        h.cups_media_type = next();
        h.cups_bits_per_color = next();
        h.cups_bits_per_pixel = next();
        h.cups_bytes_per_line = next();
        h.cups_color_order = next();
        h.cups_color_space = next();
        h.cups_compression = next();
        h.cups_row_count = next();
        h.cups_row_feed = next();
        h.cups_row_step = next();
        h.cups_num_colors = next();
        h.cups_borderless_scaling_factor = f32::from_bits(next());
        for v in h.cups_page_size.iter_mut() {
            *v = f32::from_bits(next());
        }
        for v in h.cups_imaging_bbox.iter_mut() {
            *v = f32::from_bits(next());
        }
        for v in h.cups_integer.iter_mut() {
            *v = next();
        }
        for v in h.cups_real.iter_mut() {
            *v = f32::from_bits(next());
        }
        debug_assert_eq!(pos, 580);
        for (i, s) in h.cups_string.iter_mut().enumerate() {
            *s = c_string(&raw[580 + 64 * i..644 + 64 * i]);
        }
        h.cups_marker_type = c_string(&raw[1604..1668]);
        h.cups_rendering_intent = c_string(&raw[1668..1732]);
        h.cups_page_size_name = c_string(&raw[1732..1796]);
        h
    }
}

/// Derive cupsNumColors from the color space, as libcups'
/// `cups_raster_update` does. Returns None for unknown color spaces.
fn num_colors_for(space: u32, bits_per_pixel: u32) -> Option<u32> {
    Some(match space {
        0 | 3 | 12 | 13 | 14 | 18 => 1,
        1 | 4 | 5 | 15 | 16 | 19 | 20 | 32..=46 => 3,
        2 | 17 | 6 | 7 | 8 | 10 | 11 => 4,
        9 => {
            if bits_per_pixel < 8 {
                6
            } else {
                4
            }
        }
        48..=62 => space - 48 + 1,
        _ => return None,
    })
}

pub struct RasterReader<R: Read> {
    input: R,
    version: u8,
    big_endian: bool,
    header: PageHeader,
    /// Bytes per pixel (or per color for banded/planar), for decompression.
    bpp: usize,
    /// Lines left in the current page.
    remaining: u64,
    /// Line repeat count left for the current decompressed line.
    count: u32,
    /// Decompression buffer (persists across lines, like libcups).
    pixels: Vec<u8>,
}

impl<R: Read> RasterReader<R> {
    /// Read the sync word. Fails if the stream isn't CUPS raster.
    pub fn open(mut input: R) -> io::Result<Self> {
        let mut sync = [0u8; 4];
        input.read_exact(&mut sync)?;
        let be = u32::from_be_bytes(sync);
        let le = u32::from_le_bytes(sync);
        let (version, big_endian) = match (be, le) {
            (SYNC_V1, _) => (1, true),
            (SYNC_V2, _) => (2, true),
            (SYNC_V3, _) => (3, true),
            (_, SYNC_V1) => (1, false),
            (_, SYNC_V2) => (2, false),
            (_, SYNC_V3) => (3, false),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "not a CUPS raster stream",
                ))
            }
        };
        Ok(RasterReader {
            input,
            version,
            big_endian,
            header: PageHeader::default(),
            bpp: 1,
            remaining: 0,
            count: 0,
            pixels: Vec::new(),
        })
    }

    /// Raster format version (1, 2 or 3). Only version 2 is compressed.
    pub fn version(&self) -> u8 {
        self.version
    }

    fn compressed(&self) -> bool {
        self.version == 2
    }

    /// Read the next page header. Returns None at end of stream or when the
    /// header is invalid, which is when `cupsRasterReadHeader2` returns 0.
    pub fn read_header(&mut self) -> Option<PageHeader> {
        let len = if self.version == 1 {
            HEADER_V1_LEN
        } else {
            HEADER_V2_LEN
        };
        let mut raw = [0u8; HEADER_V2_LEN];
        if read_full(&mut self.input, &mut raw[..len]).ok()? < len {
            return None;
        }
        let mut h = PageHeader::parse(&raw, self.big_endian);

        if self.version == 1 || h.cups_num_colors == 0 {
            h.cups_num_colors = num_colors_for(h.cups_color_space, h.cups_bits_per_pixel)?;
        }
        let bpp = if h.cups_color_order == ORDER_CHUNKED {
            (h.cups_bits_per_pixel + 7) / 8
        } else {
            (h.cups_bits_per_color + 7) / 8
        }
        .max(1);
        self.bpp = bpp as usize;
        self.remaining = if h.cups_color_order == ORDER_PLANAR {
            h.cups_height as u64 * h.cups_num_colors as u64
        } else {
            h.cups_height as u64
        };
        self.count = 0;
        self.pixels = vec![0; h.cups_bytes_per_line as usize];

        let valid = h.cups_bits_per_pixel > 0
            && h.cups_bits_per_pixel <= 240
            && h.cups_bits_per_color > 0
            && h.cups_bits_per_color <= 16
            && h.cups_bytes_per_line > 0
            && h.cups_bytes_per_line <= 0x7fff_ffff
            && h.cups_height != 0
            && h.cups_bytes_per_line % bpp == 0;
        self.header = h.clone();
        if valid {
            Some(h)
        } else {
            None
        }
    }

    /// Read one full raster line into `buf`, whose length must be
    /// cupsBytesPerLine. Returns false on end of page, end of data or a
    /// read error (where `cupsRasterReadPixels` would return less than
    /// requested).
    pub fn read_line(&mut self, buf: &mut [u8]) -> bool {
        let bpl = self.header.cups_bytes_per_line as usize;
        if self.remaining == 0 || bpl == 0 || buf.len() != bpl {
            return false;
        }
        if !self.compressed() {
            self.remaining -= 1;
            if self.input.read_exact(buf).is_err() {
                return false;
            }
            self.swap_if_needed(buf);
            return true;
        }
        if self.count == 0 && self.decode_line().is_err() {
            return false;
        }
        buf.copy_from_slice(&self.pixels);
        self.count -= 1;
        self.remaining -= 1;
        true
    }

    fn swap_if_needed(&self, buf: &mut [u8]) {
        let h = &self.header;
        // libcups byte-swaps 16-bit samples when the stream's byte order
        // differs from the host's.
        let host_be = cfg!(target_endian = "big");
        if self.big_endian != host_be
            && (h.cups_bits_per_color == 16
                || h.cups_bits_per_pixel == 12
                || h.cups_bits_per_pixel == 16)
        {
            for pair in buf.chunks_exact_mut(2) {
                pair.swap(0, 1);
            }
        }
    }

    /// Decode one compressed line into `self.pixels` and set the repeat count.
    fn decode_line(&mut self) -> io::Result<()> {
        let mut byte = [0u8; 1];
        self.input.read_exact(&mut byte)?;
        self.count = byte[0] as u32 + 1;

        let bpp = self.bpp;
        let total = self.pixels.len();
        let mut pos = 0usize;
        while pos < total {
            let bytes = total - pos;
            self.input.read_exact(&mut byte)?;
            let b = byte[0];
            if b == 128 {
                // Clear to end of line
                let clear = match self.header.cups_color_space {
                    CSPACE_W | CSPACE_RGB | CSPACE_SW | CSPACE_SRGB | CSPACE_RGBW
                    | CSPACE_ADOBERGB => 0xff,
                    _ => 0x00,
                };
                self.pixels[pos..].fill(clear);
                pos = total;
            } else if b & 128 != 0 {
                // Copy N literal pixels
                let count = ((257 - b as usize) * bpp).min(bytes);
                self.input.read_exact(&mut self.pixels[pos..pos + count])?;
                pos += count;
            } else {
                // Repeat the next pixel N times
                let count = ((b as usize + 1) * bpp).min(bytes);
                if count < bpp {
                    break;
                }
                self.input.read_exact(&mut self.pixels[pos..pos + bpp])?;
                for i in pos + bpp..pos + count {
                    self.pixels[i] = self.pixels[i - bpp];
                }
                pos += count;
            }
        }
        let mut pixels = std::mem::take(&mut self.pixels);
        self.swap_if_needed(&mut pixels);
        self.pixels = pixels;
        Ok(())
    }
}

fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut done = 0;
    while done < buf.len() {
        match r.read(&mut buf[done..]) {
            Ok(0) => break,
            Ok(n) => done += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a v2/v3 header with the fields brlaser looks at.
    pub(crate) fn header_bytes(width: u32, height: u32, big_endian: bool) -> Vec<u8> {
        let mut raw = vec![0u8; HEADER_V2_LEN];
        let mut put = |off: usize, v: u32| {
            let b = if big_endian {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            };
            raw[off..off + 4].copy_from_slice(&b);
        };
        put(276, 600);
        put(280, 600);
        put(340, 1);
        put(372, width);
        put(376, height);
        put(384, 1);
        put(388, 1);
        put(392, (width + 7) / 8);
        put(400, CSPACE_K);
        put(420, 1);
        put(492, 1); // cupsInteger[10]
        raw[128..133].copy_from_slice(b"THICK");
        raw[1732..1734].copy_from_slice(b"A5");
        raw
    }

    #[test]
    fn rejects_garbage() {
        assert!(RasterReader::open(&b"%PDF-1.4"[..]).is_err());
        assert!(RasterReader::open(&b""[..]).is_err());
    }

    #[test]
    fn reads_uncompressed_v3_both_byte_orders() {
        for &be in &[true, false] {
            let mut data = if be {
                b"RaS3".to_vec()
            } else {
                b"3SaR".to_vec()
            };
            data.extend(header_bytes(16, 2, be));
            data.extend_from_slice(&[1, 2, 3, 4]);
            let mut r = RasterReader::open(&data[..]).unwrap();
            let h = r.read_header().unwrap();
            assert_eq!(h.cups_width, 16);
            assert_eq!(h.hw_resolution, [600, 600]);
            assert_eq!(h.media_type, b"THICK");
            assert_eq!(h.cups_page_size_name, b"A5");
            assert_eq!(h.cups_integer[10], 1);
            let mut line = [0u8; 2];
            assert!(r.read_line(&mut line));
            assert_eq!(line, [1, 2]);
            assert!(r.read_line(&mut line));
            assert_eq!(line, [3, 4]);
            assert!(!r.read_line(&mut line));
            assert!(r.read_header().is_none());
        }
    }

    #[test]
    fn reads_compressed_v2() {
        let mut data = b"RaS2".to_vec();
        data.extend(header_bytes(64, 4, true));
        // line 1, repeated twice: 3 x 0xAA, then 5 literal bytes
        data.extend_from_slice(&[1, 2, 0xAA, 252, 1, 2, 3, 4, 5]);
        // line 3: 0x55, then clear to end of line (K: zeros)
        data.extend_from_slice(&[0, 0, 0x55, 128]);
        // line 4: truncated
        data.extend_from_slice(&[0, 3]);
        let mut r = RasterReader::open(&data[..]).unwrap();
        r.read_header().unwrap();
        let mut line = [0u8; 8];
        let want = [0xAA, 0xAA, 0xAA, 1, 2, 3, 4, 5];
        assert!(r.read_line(&mut line));
        assert_eq!(line, want);
        assert!(r.read_line(&mut line));
        assert_eq!(line, want);
        assert!(r.read_line(&mut line));
        assert_eq!(line, [0x55, 0, 0, 0, 0, 0, 0, 0]);
        assert!(!r.read_line(&mut line));
    }

    #[test]
    fn invalid_header_ends_stream() {
        let mut data = b"RaS3".to_vec();
        data.extend(header_bytes(0, 0, true));
        let mut r = RasterReader::open(&data[..]).unwrap();
        assert!(r.read_header().is_none());
    }
}
