use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn solve(_input: &[String]) -> String {
    todo!("day 13 part 1")
}

fn main() {
    let input = FileReader::new(INPUT)
        .read("\n")
        .expect("could not read input.txt");
    println!("{}", solve(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/example.txt");

    #[test]
    fn example() {
        let input = FileReader::new(EXAMPLE)
            .read("\n")
            .expect("could not read example.txt");
        assert_eq!(solve(&input), "TODO");
    }
}
