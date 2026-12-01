use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn part_1(_input: &[String]) -> String {
    todo!("day 13 part 1")
}

fn part_2(_input: &[String]) -> String {
    todo!("day 13 part 2")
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

    #[test]
    fn part_1_example() {
        assert_eq!(part_1(&read(EXAMPLE)), "TODO");
    }

    #[test]
    fn part_2_example() {
        assert_eq!(part_2(&read(EXAMPLE)), "TODO");
    }
}
