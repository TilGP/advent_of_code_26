use std::collections::HashSet;

use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

enum Button {
    Num(usize),
    Multi(usize),
    Div(usize),
    Repl(String, String),
    Oct,
    Bksp,
}

fn more_than_4_digits(n: usize) -> bool {
    n.to_string().len() > 4
}

impl Button {
    fn press(&self, n: usize) -> usize {
        match self {
            Button::Num(v) => {
                let res = format!("{n}{v}").parse().unwrap();
                match more_than_4_digits(res) {
                    true => n,
                    false => res,
                }
            }
            Button::Multi(v) => {
                let res = n * v;
                match more_than_4_digits(res) {
                    true => n,
                    false => res,
                }
            }
            Button::Div(v) => n / v,
            Button::Repl(a, b) => {
                let res = n.to_string().replace(a, b).parse().unwrap();
                match more_than_4_digits(res) {
                    true => n,
                    false => res,
                }
            }
            Button::Oct => {
                let res = format!("{n:o}").parse().unwrap();
                match more_than_4_digits(res) {
                    true => n,
                    false => res,
                }
            }
            Button::Bksp => n / 10,
        }
    }
}

fn button_from_string(s: &str) -> Button {
    let s = s.trim_matches(['[', ']']);
    if s == "oct" {
        Button::Oct
    } else if s == "bksp" {
        Button::Bksp
    } else if let Some(v) = s.strip_prefix('*') {
        Button::Multi(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix('/') {
        Button::Div(v.parse().unwrap())
    } else if let Some((a, b)) = s.split_once("->") {
        Button::Repl(a.into(), b.into())
    } else {
        Button::Num(s.parse().unwrap())
    }
}

/// Press every button from `n`, recording each result, up to `depth` presses.
fn explore(buttons: &[Button], n: usize, depth: usize, results: &mut HashSet<usize>) {
    if depth == 0 {
        return;
    }
    for b in buttons {
        let next = b.press(n);
        if results.insert(next) {
            explore(buttons, next, depth - 1, results);
        }
    }
}

fn part_1(input: &[String]) -> String {
    let buttons: Vec<Button> = input.iter().map(|l| button_from_string(l)).collect();
    let mut outcomes = HashSet::new();
    explore(&buttons, 0, 3, &mut outcomes);
    outcomes.iter().sum::<usize>().to_string()
}

fn part_2(input: &[String]) -> String {
    let buttons: Vec<Button> = input.iter().map(|l| button_from_string(l)).collect();
    let mut outcomes = HashSet::new();
    explore(&buttons, 0, usize::MAX, &mut outcomes);
    outcomes.iter().sum::<usize>().to_string()
}

/// Reads and splits the file at `path`. Shared by `main` and the tests so both
/// go through exactly the same code path (change the delimiter in one place).
fn read(path: &str) -> Vec<String> {
    FileReader::new(path)
        .read(" ")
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
        assert_eq!(part_1(&read(EXAMPLE)), "4268");
    }

    #[test]
    fn part_2_example() {
        assert_eq!(part_2(&read(EXAMPLE)), "35332647");
    }
}
