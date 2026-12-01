use file_reader::FileReader;
use std::collections::HashMap;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

fn solve(_input: &[String]) -> String {
    let mut numbers: HashMap<String, i32> = HashMap::new();
    for num in _input {
        if num.is_empty() {
            continue;
        }
        match numbers.get_mut(num) {
            Some(val) => *val += 1,
            None => _ = numbers.insert(num.to_string(), 1),
        }
    }

    let mut sorted: Vec<_> = numbers.iter().collect();

    sorted.sort_unstable_by(|a, b| a.1.cmp(b.1).reverse());
    let mut res = 1;
    for (key, _) in sorted.iter().take(3) {
        match key.parse::<i32>() {
            Ok(val) => res *= val,
            Err(_) => println!("NaN type"),
        }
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
        assert_eq!(solve(&input), "186276");
    }
}
