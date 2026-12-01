use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn solve(_input: &[String]) -> String {
    todo!("day 19 part 1")
}

/// Reads the file at `path` and solves it. Shared by `main` and the tests so both
/// go through exactly the same code path (change the delimiter in one place).
fn run(path: &str) -> String {
    let input = FileReader::new(path)
        .read("\n")
        .unwrap_or_else(|e| panic!("could not read {path}: {e}"));
    solve(&input)
}

fn main() {
    println!("{}", run(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example.txt");

    #[test]
    fn example() {
        assert_eq!(run(EXAMPLE), "TODO");
    }
}
