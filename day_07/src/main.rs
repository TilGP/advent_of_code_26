use std::collections::{BTreeMap, HashMap};

use file_reader::FileReader;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

type Point = (i64, i64);

/// One instruction line. A name may be described by several of them.
enum Fact<'a> {
    At(&'a str, Point),
    From(&'a str, Point, &'a str),
    Between(&'a str, &'a str, &'a str),
}

fn parse_point(s: &str) -> Point {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("bad coordinates {s:?}"));
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(line: &str) -> Fact<'_> {
    let (name, rest) = line
        .split_once(" is ")
        .unwrap_or_else(|| panic!("bad line {line:?}"));
    if let Some(point) = rest.strip_prefix("at ") {
        Fact::At(name, parse_point(point))
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair
            .split_once(" and ")
            .unwrap_or_else(|| panic!("bad line {line:?}"));
        Fact::Between(name, a, b)
    } else {
        let (offset, from) = rest
            .split_once(" from ")
            .unwrap_or_else(|| panic!("bad line {line:?}"));
        Fact::From(name, parse_point(offset), from)
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// Linear equation `sum(coeff * position[var]) = rhs`, for x and y at once
/// (both coordinates share the coefficients).
struct Equation {
    coeffs: BTreeMap<usize, i128>,
    rhs: (i128, i128),
}

impl Equation {
    fn new(terms: &[(usize, i128)], (x, y): Point) -> Self {
        let mut eq = Equation {
            coeffs: BTreeMap::new(),
            rhs: (x.into(), y.into()),
        };
        for &(var, c) in terms {
            eq.add(var, c);
        }
        eq
    }

    fn add(&mut self, var: usize, c: i128) {
        let entry = self.coeffs.entry(var).or_insert(0);
        *entry += c;
        if *entry == 0 {
            self.coeffs.remove(&var);
        }
    }

    /// Removes `var` using `pivot`, scaling instead of dividing to stay in integers.
    fn eliminate(&mut self, var: usize, pivot: &Equation) {
        let Some(&c) = self.coeffs.get(&var) else {
            return;
        };
        let p = pivot.coeffs[&var];
        for v in self.coeffs.values_mut() {
            *v *= p;
        }
        for (&k, &pc) in &pivot.coeffs {
            self.add(k, -c * pc);
        }
        self.rhs = (
            self.rhs.0 * p - c * pivot.rhs.0,
            self.rhs.1 * p - c * pivot.rhs.1,
        );
        let g = self
            .coeffs
            .values()
            .fold(gcd(self.rhs.0, self.rhs.1), |g, &v| gcd(g, v));
        if g > 1 {
            self.coeffs.values_mut().for_each(|v| *v /= g);
            self.rhs = (self.rhs.0 / g, self.rhs.1 / g);
        }
    }
}

/// Every whole-coordinate position that is uniquely determined by the
/// instructions, found by Gauss-Jordan elimination over all of them.
fn solve(input: &[String]) -> HashMap<&str, Point> {
    let mut names: Vec<&str> = Vec::new();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut id = |name| {
        *ids.entry(name).or_insert_with(|| {
            names.push(name);
            names.len() - 1
        })
    };
    let equations: Vec<Equation> = input
        .iter()
        .map(|line| match parse(line) {
            Fact::At(name, point) => Equation::new(&[(id(name), 1)], point),
            Fact::From(name, offset, from) => {
                Equation::new(&[(id(name), 1), (id(from), -1)], offset)
            }
            Fact::Between(name, a, b) => {
                Equation::new(&[(id(name), 2), (id(a), -1), (id(b), -1)], (0, 0))
            }
        })
        .collect();

    // Each pivot variable appears in its own equation only.
    let mut pivots: Vec<(usize, Equation)> = Vec::new();
    for mut eq in equations {
        for (var, pivot) in &pivots {
            eq.eliminate(*var, pivot);
        }
        let Some(&var) = eq.coeffs.keys().next() else {
            assert_eq!(eq.rhs, (0, 0), "contradicting instructions");
            continue;
        };
        for (_, other) in &mut pivots {
            other.eliminate(var, &eq);
        }
        pivots.push((var, eq));
    }

    pivots
        .into_iter()
        .filter_map(|(var, eq)| {
            // More than one variable left means it depends on an undetermined one.
            let [(_, &c)] = eq.coeffs.iter().collect::<Vec<_>>()[..] else {
                return None;
            };
            let (x, y) = eq.rhs;
            (x % c == 0 && y % c == 0).then(|| (names[var], ((x / c) as i64, (y / c) as i64)))
        })
        .collect()
}

fn locate(input: &[String], name: &str) -> String {
    let (x, y) = solve(input)
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("position of {name} cannot be determined"));
    format!("{x},{y}")
}

fn part_1(input: &[String]) -> String {
    locate(input, "SHOVEL")
}

fn part_2(input: &[String]) -> String {
    locate(input, "X")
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
        assert_eq!(part_1(&read(EXAMPLE)), "10185,13797");
    }

    /// `X` and `R` are both between the undefined `J` and `K`; `R` is also
    /// -21,-4 from `W` (10384,13885). Expected value is constructed, not from the
    /// puzzle text.
    #[test]
    fn part_2_example() {
        assert_eq!(part_2(&read(EXAMPLE)), "10363,13881");
    }
}
