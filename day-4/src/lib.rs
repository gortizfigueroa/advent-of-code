//! Shared logic for Advent of Code 2026 day 4: Perilous Pier.
//!
//! A barcode is a string of color letters (`r`, `o`, `y`, `g`, `b`, `v`) and
//! `?` for an illegible color. The printer repeats a sequence of instructions
//! until the desired length is reached, so the minimum number of instructions
//! is the smallest period whose repetition matches every readable color at its
//! position.

/// The six waypoint colors in cycle order.
pub const COLORS: &str = "roygbv";

/// Return the first character that is neither a color letter nor `?`.
pub fn find_invalid_char(input: &str) -> Option<char> {
    input.chars().find(|&c| c != '?' && !COLORS.contains(c))
}

/// Return the smallest `k >= 1` such that repeating `k` instructions and
/// truncating to `barcode.len()` matches every non-`?` character at its
/// position. Positions sharing the same index modulo `k` must agree on any
/// readable colors. Returns `0` for an empty barcode.
pub fn min_instructions(barcode: &str) -> usize {
    let len = barcode.len();
    if len == 0 {
        return 0;
    }

    let known: Vec<(usize, u8)> = barcode
        .bytes()
        .enumerate()
        .filter(|&(_, b)| b != b'?')
        .collect();

    let mut seen = vec![0u8; len];
    for k in 1..=len {
        seen[..k].fill(0);
        let mut ok = true;
        for &(i, b) in &known {
            let r = i % k;
            if seen[r] == 0 {
                seen[r] = b;
            } else if seen[r] != b {
                ok = false;
                break;
            }
        }
        if ok {
            return k;
        }
    }
    len
}

/// Build an instruction sequence of length `k` that reproduces every readable
/// color of `barcode` when repeated. Unknown residues default to `r`.
pub fn instructions_for(barcode: &str, k: usize) -> String {
    let mut pattern = vec![b'r'; k];
    for (i, b) in barcode.bytes().enumerate() {
        if b != b'?' {
            pattern[i % k] = b;
        }
    }
    String::from_utf8(pattern).expect("instructions are ASCII")
}

/// Return true if repeating `instructions` and truncating to `barcode.len()`
/// matches every readable color of `barcode` at its position.
pub fn reproduces(barcode: &str, instructions: &str) -> bool {
    if instructions.is_empty() {
        return barcode.is_empty();
    }
    barcode.bytes().enumerate().all(|(i, b)| {
        b == b'?' || instructions.as_bytes()[i % instructions.len()] == b
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
        assert_eq!(min_instructions("?rv"), 2);
        assert_eq!(min_instructions("o??v???y"), 5);
        assert_eq!(min_instructions("??bg?v??"), 4);
        assert_eq!(min_instructions("??b?????"), 1);
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn part1_example_total() {
        let barcodes = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        let total: usize = barcodes.iter().map(|b| min_instructions(b)).sum();
        assert_eq!(total, 16);
    }

    #[test]
    fn part2_example() {
        let barcode = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(barcode.len(), 70);
        assert_eq!(min_instructions(barcode), 16);
    }

    #[test]
    fn instructions_reproduce_known_colors() {
        for barcode in [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        ] {
            let k = min_instructions(barcode);
            let instructions = instructions_for(barcode, k);
            assert_eq!(instructions.len(), k);
            assert!(
                reproduces(barcode, &instructions),
                "instructions {instructions:?} should reproduce {barcode:?}"
            );
        }
    }

    #[test]
    fn find_invalid_char_works() {
        assert_eq!(find_invalid_char("roygbv?"), None);
        assert_eq!(find_invalid_char("rgbrx"), Some('x'));
    }
}
