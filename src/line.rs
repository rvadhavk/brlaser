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

//! Line compression: a delta encoding against the previous line, using
//! "substitute" (literal bytes) and "repeat" (run of one byte) edits.

fn write_overflow(value: i32, out: &mut Vec<u8>) {
    if value >= 0 {
        if value < 255 {
            out.push(value as u8);
        } else {
            out.extend(std::iter::repeat(255u8).take((value / 255) as usize));
            out.push((value % 255) as u8);
        }
    }
}

fn write_substitute(offset: usize, data: &[u8], out: &mut Vec<u8>) {
    assert!(offset < 10000);
    assert!(!data.is_empty());

    const OFFSET_MAX: i32 = 15;
    const COUNT_MAX: i32 = 7;
    let offset = offset as i32;
    let count = data.len() as i32 - 1;

    let offset_low = offset.min(OFFSET_MAX);
    let count_low = count.min(COUNT_MAX);
    out.push(((offset_low << 3) | count_low) as u8);
    write_overflow(offset - OFFSET_MAX, out);
    write_overflow(count - COUNT_MAX, out);
    out.extend_from_slice(data);
}

fn write_repeat(offset: usize, count: usize, value: u8, out: &mut Vec<u8>) {
    assert!(offset < 10000);
    assert!(count >= 2);
    assert!(count < 10000);

    const OFFSET_MAX: i32 = 3;
    const COUNT_MAX: i32 = 31;
    let offset = offset as i32;
    let count = count as i32 - 2;

    let offset_low = offset.min(OFFSET_MAX);
    let count_low = count.min(COUNT_MAX);
    out.push((128 | (offset_low << 5) | count_low) as u8);
    write_overflow(offset - OFFSET_MAX, out);
    write_overflow(count - COUNT_MAX, out);
    out.push(value);
}

fn all_zeros(buf: &[u8]) -> bool {
    buf.iter().all(|&b| b == 0)
}

/// Number of leading bytes in `line` equal to the first one.
fn repeat_length(line: &[u8]) -> usize {
    match line.first() {
        Some(&k) => 1 + line[1..].iter().take_while(|&&x| x == k).count(),
        None => 0,
    }
}

/// How many bytes to put in a substitute command, starting at the front of
/// `line` (compared against `reference`). Stops before two unchanged bytes
/// in a row, or before a run of three equal bytes (better as a repeat).
fn substitute_length(line: &[u8], reference: &[u8]) -> usize {
    let n = line.len();
    if n > 0 {
        let mut prev = 0;
        let mut it = 0;
        let mut next = 1;
        while next != n {
            if line[it] == reference[it] && line[next] == reference[next] {
                return it;
            }
            if line[it] == line[next] && line[it] == line[prev] {
                return prev;
            }
            prev = it;
            it = next;
            next += 1;
        }
    }
    n
}

fn reserve_size(line: &[u8]) -> usize {
    // Big enough to store the line uncompressed together with a Substitute
    // command with many overflow bytes.
    line.len() + 16
}

/// Encode `line` as a set of edits relative to `reference`.
pub fn encode_line_ref(line: &[u8], reference: &[u8]) -> Vec<u8> {
    assert_eq!(line.len(), reference.len());
    if all_zeros(line) {
        return vec![0xFF];
    }

    let mut output = Vec::with_capacity(reserve_size(line));
    output.push(0); // first byte is the edit count

    const MAX_EDITS: i32 = 254;
    let mut num_edits = 0;

    let common_suffix = line
        .iter()
        .rev()
        .zip(reference.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let end = line.len() - common_suffix;

    let mut pos = 0;
    loop {
        let offset = line[pos..end]
            .iter()
            .zip(&reference[pos..end])
            .take_while(|(a, b)| a == b)
            .count();
        pos += offset;
        if pos == end {
            // No more differences, we're done.
            break;
        }

        num_edits += 1;
        if num_edits == MAX_EDITS {
            // We've run out of edits. Just output the rest of the line in a
            // big substitute command.
            write_substitute(offset, &line[pos..end], &mut output);
            break;
        }

        let s = substitute_length(&line[pos..end], &reference[pos..]);
        if s > 0 {
            write_substitute(offset, &line[pos..pos + s], &mut output);
            pos += s;
        } else {
            let r = repeat_length(&line[pos..end]);
            assert!(r >= 2);
            write_repeat(offset, r, line[pos], &mut output);
            pos += r;
        }
    }

    assert!(num_edits <= MAX_EDITS);
    output[0] = num_edits as u8;
    output
}

/// Encode `line` without a reference line (start of a band).
pub fn encode_line(line: &[u8]) -> Vec<u8> {
    if all_zeros(line) {
        return vec![0xFF];
    }
    let mut buf = Vec::with_capacity(reserve_size(line));
    buf.push(1);
    write_substitute(0, line, &mut buf);
    buf
}

#[cfg(test)]
mod tests {
    // Ported from test/test_line.cc
    use super::*;

    fn sub(offset: u8, count: u8) -> u8 {
        assert!(offset < 16);
        assert!(count < 8);
        (offset << 3) | count
    }

    fn rep(offset: u8, count: u8) -> u8 {
        assert!(offset < 4);
        assert!(count < 32);
        128 | (offset << 5) | count
    }

    #[test]
    fn zero_length_lines() {
        assert_eq!(encode_line(&[]), vec![0xFF]);
        assert_eq!(encode_line_ref(&[], &[]), vec![0xFF]);
    }

    #[test]
    fn initial_blank_line() {
        assert_eq!(encode_line(&[0, 0, 0]), vec![0xFF]);
    }

    #[test]
    fn initial_non_blank_line() {
        assert_eq!(encode_line(&[1, 2, 3]), vec![1, sub(0, 2), 1, 2, 3]);
    }

    #[test]
    fn non_initial_blank_line() {
        assert_eq!(encode_line_ref(&[0, 0, 0], &[1, 2, 3]), vec![0xFF]);
    }

    #[test]
    fn repeated_line() {
        assert_eq!(encode_line_ref(&[1, 2, 3], &[1, 2, 3]), vec![0]);
    }

    #[test]
    fn substitute_command() {
        assert_eq!(
            encode_line_ref(&[0, 0, 1, 2, 3, 0, 0], &[0; 7]),
            vec![1, sub(2, 2), 1, 2, 3]
        );
    }

    #[test]
    fn repeat_command() {
        assert_eq!(
            encode_line_ref(&[0, 0, 1, 1, 0, 0], &[0; 6]),
            vec![1, rep(2, 0), 1]
        );
    }

    #[test]
    fn repeat_then_substitute() {
        assert_eq!(
            encode_line_ref(&[1, 1, 1, 2, 3], &[0; 5]),
            vec![2, rep(0, 1), 1, sub(0, 1), 2, 3]
        );
    }

    #[test]
    fn substitute_then_repeat() {
        assert_eq!(
            encode_line_ref(&[3, 2, 1, 1, 1], &[0; 5]),
            vec![2, sub(0, 1), 3, 2, rep(0, 1), 1]
        );
    }

    #[test]
    fn substitute_with_one_unmodified_byte() {
        assert_eq!(
            encode_line_ref(&[1, 2, 3, 0, 1, 2, 3], &[0; 7]),
            vec![1, sub(0, 6), 1, 2, 3, 0, 1, 2, 3]
        );
    }

    #[test]
    fn substitute_with_two_unmodified_bytes() {
        assert_eq!(
            encode_line_ref(&[1, 2, 3, 0, 0, 1, 2, 3], &[0; 8]),
            vec![2, sub(0, 2), 1, 2, 3, sub(2, 2), 1, 2, 3]
        );
    }

    #[test]
    fn repeat_with_one_unmodified_byte() {
        assert_eq!(
            encode_line_ref(&[1, 1, 1, 0, 1, 1, 1], &[0; 7]),
            vec![2, rep(0, 1), 1, rep(1, 1), 1]
        );
    }

    #[test]
    fn exactly_254_edits() {
        let mut line = vec![];
        let mut result = vec![254];
        for _ in 0..254 {
            line.extend_from_slice(&[0, 0, 1]);
            result.extend_from_slice(&[sub(2, 0), 1]);
        }
        assert_eq!(encode_line_ref(&line, &vec![0; line.len()]), result);
    }

    #[test]
    fn give_up_after_254_edits() {
        let mut line = vec![];
        for _ in 0..255 {
            line.extend_from_slice(&[0, 0, 1]);
        }
        let mut result = vec![254];
        for _ in 0..253 {
            result.extend_from_slice(&[sub(2, 0), 1]);
        }
        result.extend_from_slice(&[sub(2, 3), 1, 0, 0, 1]);
        assert_eq!(encode_line_ref(&line, &vec![0; line.len()]), result);
    }

    #[test]
    fn repeat_with_overflow_bytes() {
        let mut line = vec![0; 3];
        line.extend(std::iter::repeat(1).take(512));
        let reference = vec![0; line.len()];
        assert_eq!(
            encode_line_ref(&line, &reference),
            vec![1, rep(3, 31), 0, 255, 224, 1]
        );
    }

    #[test]
    fn substitute_with_overflow_bytes() {
        let mut expected = vec![1, sub(15, 7), 255, 0, 255, 237];
        let mut line = vec![0; 270];
        for _ in 0..250 {
            expected.extend_from_slice(&[1, 2]);
            line.extend_from_slice(&[1, 2]);
        }
        let reference = vec![0; line.len()];
        assert_eq!(encode_line_ref(&line, &reference), expected);
    }
}
