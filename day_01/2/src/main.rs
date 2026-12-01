use file_reader::FileReader;
use std::collections::HashMap;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

// REVIEW: take `&str` (and use `.lines()`), return a number instead of a String.
// REVIEW: parts 1 and 2 differ only in sort direction – share the counting code
//         (a helper in `libs/`, or both parts in one crate).
fn solve(input: &[String]) -> String {
    let mut numbers: HashMap<i32, i32> = HashMap::new();
    for num in input {
        if num.is_empty() {
            continue;
        }
        // BUG: on a parse failure `val` stays 0, so a bad line is silently counted as ID 0.
        //      Propagate the error (`?`), `.expect(..)`, or `continue`:
        //      `let val: u64 = num.parse().expect("invalid id");`
        let mut val: i32 = 0;
        match num.parse::<i32>() {
            Ok(v) => val = v,
            Err(_) => println!("Nan type"),
        }
        // REVIEW: entry API – `*numbers.entry(val).or_default() += 1;` (single lookup).
        match numbers.get_mut(&val) {
            Some(v) => *v += 1,
            None => _ = numbers.insert(val, 1),
        }
    }

    let mut sorted: Vec<_> = numbers.iter().collect();

    // REVIEW: random HashMap order + unstable sort => ties are nondeterministic. Add a
    //         tiebreaker: `sort_unstable_by_key(|&(id, c)| (c, id))`.
    sorted.sort_unstable_by(|a, b| a.1.cmp(b.1));
    // REVIEW: an i32 product can overflow; use u64. Iterator form:
    //         `sorted.iter().take(3).map(|(id, _)| **id).product()`.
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
