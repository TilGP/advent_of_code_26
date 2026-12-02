use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

#[repr(u8)]
#[derive(Clone, Copy)]
enum Color {
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6,
}

fn string_to_path(input: &str) -> Vec<Color> {
    input
        .chars()
        .map(|c| match c {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            other => panic!("unknown color: {other}"),
        })
        .collect()
}

fn distance(cur: u8, next: u8) -> u8 {
    if next == cur {
        return 6;
    }
    if next < cur {
        return next + (6 - cur);
    }
    next - cur
}

fn part_1(input: &[String]) -> String {
    let mut distances = Vec::new();
    for line in input {
        let path = string_to_path(line.as_ref());
        let mut total: u32 = 0;
        let mut cur: u8 = Color::R as u8;
        for step in path {
            let next = step as u8;
            total += distance(cur, next) as u32;
            cur = next;
        }
        distances.push(total);
    }
    distances
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn find_best(cur: u8, possible: &[Color]) -> usize {
    possible
        .iter()
        .enumerate()
        .max_by(|(_, x), (_, y)| distance(cur, **x as u8).cmp(&distance(cur, **y as u8)))
        .map(|(i, _)| i)
        .expect("possible must not be empty")
}
fn part_2(input: &[String]) -> String {
    let mut distances = Vec::new();
    for line in input {
        let mut path = string_to_path(line.as_ref());
        let mut total: u32 = 0;
        let mut cur: u8 = Color::R as u8;
        for _ in 0..path.len() {
            let next_index = find_best(cur, &path);
            let next = path.swap_remove(next_index) as u8;
            total += distance(cur, next) as u32;
            cur = next;
        }
        distances.push(total);
    }
    distances
        .iter()
        .map(u32::to_string)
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

    const EXAMPLE_1: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_1.txt");
    const EXAMPLE_2: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example_2.txt");

    #[test]
    fn part_1_example() {
        assert_eq!(part_1(&read(EXAMPLE_1)), "16, 11, 30, 35");
    }

    #[test]
    fn part_2_example() {
        assert_eq!(part_2(&read(EXAMPLE_2)), "32, 33, 55, 103");
    }
}
