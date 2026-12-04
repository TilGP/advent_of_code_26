use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

/// Fewest instructions the printer needs to reproduce `barcode`.
///
/// The printer repeats its instructions until the barcode length is reached,
/// and `?` positions may be filled with any color.
fn instructions_needed(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    (1..=bytes.len())
        .find(|&p| {
            // Every position in the same residue class mod `p` shares one instruction.
            (0..p).all(|r| {
                let mut known = bytes[r..].iter().step_by(p).filter(|&&c| c != b'?');
                known.next().is_none_or(|first| known.all(|c| c == first))
            })
        })
        .unwrap_or(0)
}

fn part_1(input: &[String]) -> String {
    input
        .iter()
        .map(|barcode| instructions_needed(barcode))
        .sum::<usize>()
        .to_string()
}

fn part_2(input: &[String]) -> String {
    instructions_needed(&input.concat()).to_string()
}

/// Reads and splits the file at `path`. Shared by `main` and the tests so both
/// go through exactly the same code path (change the delimiter in one place).
fn read(path: &str) -> Vec<String> {
    FileReader::new(path)
        .read("\n")
        .unwrap_or_else(|e| panic!("could not read {path}: {e}"))
}

fn main() {
    let input = read(INPUT);
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example.txt");

    /// Asserts `instructions_needed` for each `(barcode, expected)` pair and
    /// names the offending barcode on failure.
    fn check(cases: &[(&str, usize)]) {
        for &(barcode, expected) in cases {
            assert_eq!(
                instructions_needed(barcode),
                expected,
                "wrong instruction count for barcode {barcode:?}"
            );
        }
    }

    /// The six barcodes from the puzzle text.
    #[test]
    fn instructions_needed_puzzle_examples() {
        check(&[
            ("rgbrgbrgbr", 3), // rgb
            ("?rv", 2),        // vr -> vrv
            ("o??v???y", 5),   // ovyvo -> ovyvoovy
            ("??bg?v??", 4),   // bvbg -> bvbgbvbg
            ("??b?????", 1),   // b
            ("???", 1),        // any single color
        ]);
    }

    /// Extra cases (verified by brute force) for the edge conditions.
    #[test]
    fn instructions_needed_edge_cases() {
        check(&[
            ("r", 1),    // shortest possible barcode
            ("?", 1),    // fully illegible, single position
            ("rgrg", 2), // pattern repeats cleanly
            ("rbrg", 4), // no shorter pattern fits: period 2 and 3 both conflict
            ("?g?r", 3), // period 2 conflicts (g vs r), period 3 fits: r g ? -> rg?r
        ]);
    }

    #[test]
    fn part_1_example() {
        // 3 + 2 + 5 + 4 + 1 + 1
        assert_eq!(part_1(&read(EXAMPLE)), "16");
    }

    #[test]
    #[ignore = "part 2 not unlocked yet"]
    fn part_2_example() {
        assert_eq!(part_2(&read(EXAMPLE)), "TODO");
    }
}
