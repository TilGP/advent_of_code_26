use file_reader::FileReader;
use std::collections::HashSet;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

#[derive(Debug, PartialEq, Clone, Copy)]
struct Point(usize, usize);

type Field = Vec<Vec<bool>>;

fn read_field(input: &mut Vec<String>) -> Vec<Vec<bool>> {
    let mut res = Vec::new();
    let mut consumed = 0;
    for line in input.iter() {
        consumed += 1;
        if line.is_empty() {
            break;
        }
        let mut row = Vec::new();
        for (y, c) in line.chars().enumerate() {
            if c == '#' {
                row.insert(y, true);
            } else {
                row.insert(y, false);
            }
        }
        res.push(row);
    }

    input.drain(..consumed);
    res
}

fn find_tree(start: &Point, field: &Field, stay_in_row: bool) -> Option<Point> {
    for (x, row) in field.iter().enumerate().skip(start.0) {
        let from = if x == start.0 { start.1 } else { 0 };
        for (y, &p) in row.iter().enumerate().skip(from) {
            if p {
                return Some(Point(x, y));
            }
        }
        if stay_in_row {
            return None;
        }
    }

    None
}

fn part_1(input: &[String]) -> String {
    let mut m_input = input.to_vec();
    let mut counts = Vec::new();
    while !m_input.is_empty() {
        let field = read_field(&mut m_input);
        let mut count = 0;
        let mut cur = Point(0, 0);
        while let Some(tl) = find_tree(&cur, &field, false) {
            cur = Point(tl.0, tl.1 + 1);
            // try every tree to the right in the same row, not just the nearest one
            let mut right = cur;
            while let Some(tr) = find_tree(&right, &field, true) {
                let side = tr.1 - tl.1;
                let bl = Point(tl.0 + side, tl.1);
                let br = Point(bl.0, tr.1);
                if bl.0 < field.len() && field[bl.0][bl.1] && field[br.0][br.1] {
                    count += 1;
                }
                right = Point(tr.0, tr.1 + 1);
            }
        }

        counts.push(count)
    }
    counts
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Counts all squares (any rotation) whose four corners are trees.
fn count_all_squares(field: &Field) -> usize {
    let mut trees: Vec<(i64, i64)> = Vec::new();
    for (r, row) in field.iter().enumerate() {
        for (c, &p) in row.iter().enumerate() {
            if p {
                trees.push((r as i64, c as i64));
            }
        }
    }
    let lookup: HashSet<(i64, i64)> = trees.iter().copied().collect();

    let mut count = 0;
    for &(ar, ac) in &trees {
        for &(br, bc) in &trees {
            if (ar, ac) == (br, bc) {
                continue;
            }
            // edge a -> b, rotated by 90 degrees gives the offset to the other two corners
            let (dr, dc) = (br - ar, bc - ac);
            let (rr, rc) = (-dc, dr);
            if lookup.contains(&(br + rr, bc + rc)) && lookup.contains(&(ar + rr, ac + rc)) {
                count += 1;
            }
        }
    }

    // every square is found once per edge, i.e. 4 times
    count / 4
}

fn part_2(input: &[String]) -> String {
    let mut m_input = input.to_vec();
    let mut counts = Vec::new();
    while !m_input.is_empty() {
        let field = read_field(&mut m_input);
        counts.push(count_all_squares(&field));
    }
    counts
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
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

    const EXAMPLE_1_1: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_1_1_square.txt");
    const EXAMPLE_1_2: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_1_2_square.txt");
    const EXAMPLE_2_1: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_2_1_square.txt");
    const EXAMPLE_2_6: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_2_6_square.txt");

    #[test]
    fn part_1_example_1_square() {
        assert_eq!(part_1(&read(EXAMPLE_1_1)), "1, 1, 1, 1");
    }
    #[test]
    fn part_1_example_2_square() {
        assert_eq!(part_1(&read(EXAMPLE_1_2)), "2, 2, 2, 2");
    }
    #[test]
    fn part_2_example_1_square() {
        assert_eq!(part_2(&read(EXAMPLE_2_1)), "1, 1, 1");
    }
    #[test]
    fn part_2_example_6_square() {
        assert_eq!(part_2(&read(EXAMPLE_2_6)), "6, 6");
    }
}
