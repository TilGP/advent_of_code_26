use file_reader::FileReader;
use std::collections::HashMap;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

// REVIEW: take `&str` instead of `&[String]` and return a number (u64) rather than a
//         String; let `main` do the formatting and compare numbers in tests.
// REVIEW: `input.lines()` handles the trailing newline and `\r\n`, so the `is_empty`
//         check goes away.
fn solve(input: &[String]) -> String {
    // REVIEW: keys are kept as `String` and parsed only at the end. Parse once, up front
    //         (as part 2 does), so errors surface where the data enters.
    let mut numbers: HashMap<String, i32> = HashMap::new();
    for num in input {
        if num.is_empty() {
            continue;
        }
        // REVIEW: use the entry API – one lookup instead of two, no `_ = insert(..)`:
        //         `*numbers.entry(id).or_default() += 1;`
        match numbers.get_mut(num) {
            Some(val) => *val += 1,
            None => _ = numbers.insert(num.to_string(), 1),
        }
    }

    let mut sorted: Vec<_> = numbers.iter().collect();

    // REVIEW: HashMap iteration order is random and the sort is unstable, so ties are
    //         resolved nondeterministically. Add a tiebreaker, e.g.
    //         `sort_unstable_by_key(|&(id, c)| (Reverse(c), id))`.
    sorted.sort_unstable_by(|a, b| a.1.cmp(b.1).reverse());
    // REVIEW: an i32 product can overflow for larger IDs; use u64 (IDs are never negative).
    let mut res = 1;
    for (key, _) in sorted.iter().take(3) {
        // REVIEW: printing and carrying on hides bad input (the ID is silently skipped).
        //         Return a `Result` and use `?`, or `.expect("invalid id")`.
        match key.parse::<i32>() {
            Ok(val) => res *= val,
            Err(_) => println!("NaN type"),
        }
    }
    // REVIEW: once ids are parsed this is just
    //         `sorted.iter().take(3).map(|(id, _)| id).product()`.
    res.to_string()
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
        assert_eq!(run(EXAMPLE), "186276");
    }
}
