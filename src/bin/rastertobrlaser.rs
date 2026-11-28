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

//! CUPS filter: application/vnd.cups-raster -> Brother printer language.
//!
//! Usage (called by CUPS): rastertobrlaser job-id user title copies options [file]

use brlaser::job::{Job, PageParams};
use brlaser::raster::{PageHeader, RasterReader};
use brlaser::{PACKAGE, VERSION};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn sigterm_handler(_sig: libc::c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

fn plain_ascii_string(s: &[u8]) -> bool {
    s.iter().all(|&c| (32..=126).contains(&c))
}

fn ascii_job_name(job_id: &[u8], job_user: &[u8], job_name: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    for part in [job_id, job_user, job_name] {
        if !part.is_empty() && plain_ascii_string(part) {
            if !result.is_empty() {
                result.push(b'/');
            }
            result.extend_from_slice(part);
        }
    }
    if result.is_empty() {
        result = b"brlaser".to_vec();
    }
    result.truncate(79);
    result
}

fn build_page_params(h: &PageHeader) -> PageParams {
    const SOURCES: [&str; 6] = ["AUTO", "T1", "T2", "T3", "MP", "MANUAL"];
    const SIZES: [(&str, &str); 12] = [
        ("A4", "A4"),
        ("A5", "A5"),
        ("A6", "A6"),
        ("B5", "B5"),
        ("B6", "B6"),
        ("EnvC5", "C5"),
        ("EnvMonarch", "MONARCH"),
        ("EnvPRC5", "DL"),
        ("EnvDL", "DL"),
        ("Executive", "EXECUTIVE"),
        ("Legal", "LEGAL"),
        ("Letter", "LETTER"),
    ];

    let sourcetray = SOURCES
        .get(h.media_position as usize)
        .copied()
        .unwrap_or(SOURCES[0]);
    let papersize = SIZES
        .iter()
        .find(|(name, _)| name.as_bytes() == &h.cups_page_size_name[..])
        .map(|(_, pjl)| *pjl)
        .unwrap_or("A4");

    PageParams {
        num_copies: h.num_copies as i32,
        resolution: h.hw_resolution[0] as i32,
        economode: h.cups_integer[10] != 0,
        // brlaser1200Mode in the PPD; old PPDs leave it 0.
        native_1200: h.cups_integer[13] == 1,
        mediatype: h.media_type.clone(),
        duplex: h.duplex != 0,
        sourcetray: sourcetray.as_bytes().to_vec(),
        papersize: papersize.as_bytes().to_vec(),
    }
}

fn dump_page_header(h: &PageHeader) {
    let mut e = io::stderr().lock();
    let pre = format!("DEBUG: {PACKAGE}: page header: ");
    let s = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let join = |v: &[String]| v.join(" ");
    macro_rules! d {
        ($name:literal, str $v:expr) => {
            let _ = writeln!(e, "{pre}{} = \"{}\"", $name, s(&$v));
        };
        ($name:literal, arr $v:expr) => {
            let v: Vec<String> = $v.iter().map(|x| x.to_string()).collect();
            let _ = writeln!(e, "{pre}{} = {}", $name, join(&v));
        };
        ($name:literal, $v:expr) => {
            let _ = writeln!(e, "{pre}{} = {}", $name, $v);
        };
    }
    d!("MediaClass", str h.media_class);
    d!("MediaColor", str h.media_color);
    d!("MediaType", str h.media_type);
    d!("OutputType", str h.output_type);
    d!("AdvanceDistance", h.advance_distance);
    d!("AdvanceMedia", h.advance_media);
    d!("Collate", h.collate);
    d!("CutMedia", h.cut_media);
    d!("Duplex", h.duplex);
    d!("HWResolution", arr h.hw_resolution);
    d!("ImagingBoundingBox", arr h.imaging_bounding_box);
    d!("InsertSheet", h.insert_sheet);
    d!("Jog", h.jog);
    d!("LeadingEdge", h.leading_edge);
    d!("Margins", arr h.margins);
    d!("ManualFeed", h.manual_feed);
    d!("MediaPosition", h.media_position);
    d!("MediaWeight", h.media_weight);
    d!("MirrorPrint", h.mirror_print);
    d!("NegativePrint", h.negative_print);
    d!("NumCopies", h.num_copies);
    d!("Orientation", h.orientation);
    d!("OutputFaceUp", h.output_face_up);
    d!("PageSize", arr h.page_size);
    d!("Separations", h.separations);
    d!("TraySwitch", h.tray_switch);
    d!("Tumble", h.tumble);
    d!("cupsWidth", h.cups_width);
    d!("cupsHeight", h.cups_height);
    d!("cupsMediaType", h.cups_media_type);
    d!("cupsBitsPerColor", h.cups_bits_per_color);
    d!("cupsBitsPerPixel", h.cups_bits_per_pixel);
    d!("cupsBytesPerLine", h.cups_bytes_per_line);
    d!("cupsColorOrder", h.cups_color_order);
    d!("cupsColorSpace", h.cups_color_space);
    d!("cupsCompression", h.cups_compression);
    d!("cupsRowCount", h.cups_row_count);
    d!("cupsRowFeed", h.cups_row_feed);
    d!("cupsRowStep", h.cups_row_step);
    d!("cupsNumColors", h.cups_num_colors);
    d!(
        "cupsBorderlessScalingFactor",
        h.cups_borderless_scaling_factor
    );
    d!("cupsPageSize", arr h.cups_page_size);
    d!("cupsImagingBBox", arr h.cups_imaging_bbox);
    d!("cupsInteger", arr h.cups_integer);
    d!("cupsReal", arr h.cups_real);
    let strings: Vec<String> = h
        .cups_string
        .iter()
        .map(|x| format!("\"{}\"", s(x)))
        .collect();
    d!("cupsString", join(&strings));
    d!("cupsMarkerType", str h.cups_marker_type);
    d!("cupsRenderingIntent", str h.cups_rendering_intent);
    d!("cupsPageSizeName", str h.cups_page_size_name);
}

fn os_bytes(s: &OsString) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    s.as_bytes().to_vec()
}

/// Raw stdout without Rust's line buffering; we flush after every page.
struct RawStdout(std::mem::ManuallyDrop<File>);

impl RawStdout {
    fn new() -> Self {
        use std::os::unix::io::FromRawFd;
        // SAFETY: fd 1 stays open for the life of the process, and
        // ManuallyDrop keeps us from closing it.
        RawStdout(std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(1) }))
    }
}

impl Write for RawStdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

fn run() -> i32 {
    eprintln!("INFO: {PACKAGE} version {VERSION}");

    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() != 6 && args.len() != 7 {
        eprintln!("ERROR: rastertobrlaser job-id user title copies options [file]");
        eprintln!("INFO: This program is a CUPS filter. It is not intended to be run manually.");
        return 1;
    }
    let job_id = os_bytes(&args[1]);
    let job_user = os_bytes(&args[2]);
    let job_name = os_bytes(&args[3]);

    // SAFETY: installing a handler that only stores to an atomic.
    unsafe {
        libc::signal(
            libc::SIGTERM,
            sigterm_handler as *const () as libc::sighandler_t,
        );
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }

    let input: Box<dyn Read> = match args.get(6) {
        Some(path) => match File::open(path) {
            Ok(f) => Box::new(f),
            Err(_) => {
                eprintln!("ERROR: {PACKAGE}: Unable to open raster file");
                return 1;
            }
        },
        None => Box::new(io::stdin().lock()),
    };

    let mut ras = match RasterReader::open(BufReader::with_capacity(65536, input)) {
        Ok(r) => r,
        Err(_) => {
            eprintln!("DEBUG: {PACKAGE}: Cannot read raster data. Most likely an earlier filter in the pipeline failed.");
            return 1;
        }
    };

    let out = BufWriter::with_capacity(65536, RawStdout::new());
    let mut job = Job::new(out, &ascii_job_name(&job_id, &job_user, &job_name));
    let mut write_failed = false;
    let mut status = 0;

    while !interrupted() {
        let header = match ras.read_header() {
            Some(h) => h,
            None => break,
        };
        if header.cups_bits_per_pixel != 1
            || header.cups_bits_per_color != 1
            || header.cups_num_colors != 1
            || header.cups_bytes_per_line > 10000
        {
            eprintln!(
                "ERROR: {PACKAGE}: Page {}: Bogus raster data.",
                job.pages() + 1
            );
            dump_page_header(&header);
            status = 1;
            break;
        }
        if job.pages() == 0 {
            eprintln!("DEBUG: {PACKAGE}: Page header of first page");
            dump_page_header(&header);
        }
        let result = job.encode_page(
            &build_page_params(&header),
            header.cups_height,
            header.cups_bytes_per_line as usize,
            |buf| !interrupted() && ras.read_line(buf),
        );
        if result.is_err() {
            write_failed = true;
            break;
        }
        eprintln!("PAGE: {} {}", job.pages(), header.num_copies as i32);
    }

    if status == 0 && job.pages() == 0 {
        eprintln!("ERROR: {PACKAGE}: No pages were found.");
    }

    // Like the C++ destructor, the job trailer is written even after a
    // bogus page.
    if job.finish().is_err() {
        write_failed = true;
    }
    if status != 0 {
        return status;
    }
    if write_failed {
        eprintln!(
            "DEBUG: {PACKAGE}: Could not write print data. Most likely the CUPS backend failed."
        );
        return 1;
    }
    0
}

fn main() {
    std::process::exit(run());
}
