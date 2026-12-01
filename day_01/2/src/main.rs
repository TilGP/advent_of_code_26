use file_reader::FileReader;
use std::collections::HashMap;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn solve(_input: &[String]) -> String {
    let mut numbers: HashMap<i32, i32> = HashMap::new();
    for num in _input {
        if num.is_empty() {
            continue;
        }
        let mut val: i32 = 0;
        match num.parse::<i32>() {
            Ok(v) => val = v,
            Err(_) => println!("Nan type"),
        }
        match numbers.get_mut(&val) {
            Some(v) => *v += 1,
            None => _ = numbers.insert(val, 1),
        }
    }

    let mut sorted: Vec<_> = numbers.iter().collect();

    sorted.sort_unstable_by(|a, b| a.1.cmp(b.1));
    let mut res = 1;
    for (key, _) in sorted.iter().take(3) {
        res *= *key;
    }
    res.to_string()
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
        assert_eq!(solve(&input), "193050");
    }
}
