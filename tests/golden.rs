// Byte-for-byte comparison against output of the original C++ brlaser.
//
// Each tests/fixtures/NAME.ras is a CUPS raster file; NAME.prn is what the
// C++ rastertobrlaser (upstream master with tools/upstream-patches/ applied)
// printed for it when run as
//   rastertobrlaser 7 rajeev "Fixture NAME" 1 "" NAME.ras
// tools/compare-with-upstream.sh regenerates these and runs a larger
// randomised comparison.

use std::path::Path;
use std::process::{Command, Stdio};

fn run_filter(input: &Path, name: &str, via_stdin: bool) -> Vec<u8> {
    let title = format!("Fixture {name}");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rastertobrlaser"));
    cmd.args(["7", "rajeev", &title, "1", ""]);
    if via_stdin {
        cmd.stdin(std::fs::File::open(input).unwrap());
    } else {
        cmd.arg(input).stdin(Stdio::null());
    }
    let out = cmd.stderr(Stdio::null()).output().unwrap();
    assert!(out.status.success(), "filter failed on {name}");
    out.stdout
}

#[test]
fn output_matches_cpp_driver() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut checked = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("ras") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let expected = std::fs::read(path.with_extension("prn")).unwrap();
        for via_stdin in [false, true] {
            let actual = run_filter(&path, &name, via_stdin);
            if actual != expected {
                let pos = actual
                    .iter()
                    .zip(&expected)
                    .position(|(a, b)| a != b)
                    .unwrap_or(actual.len().min(expected.len()));
                panic!(
                    "{name} (stdin={via_stdin}): output differs from C++ at byte {pos} \
                     (got {} bytes, expected {})",
                    actual.len(),
                    expected.len()
                );
            }
        }
        checked += 1;
    }
    assert!(checked >= 5, "only {checked} fixtures found");
}

#[test]
fn usage_error_without_arguments() {
    let out = Command::new(env!("CARGO_BIN_EXE_rastertobrlaser"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("It is not intended to be run manually"));
}

#[test]
fn non_raster_input_fails() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rastertobrlaser"))
        .args(["1", "u", "t", "1", ""])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"%PDF-1.4\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
}
