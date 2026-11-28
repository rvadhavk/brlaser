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

//! brlaser: a CUPS raster filter for Brother laser printers.
//!
//! The encoder (`line`, `block`, `job`) is a straight port of the C++
//! original and produces byte-identical output. `raster` is a small
//! pure-Rust reader for the CUPS raster format, so the filter has no
//! dependency on libcups.

pub mod block;
pub mod job;
pub mod line;
pub mod raster;

pub const PACKAGE: &str = "brlaser";
/// Driver version, kept in step with the upstream C++ release it matches.
pub const VERSION: &str = "6";
