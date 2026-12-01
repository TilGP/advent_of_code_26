# Advent of Code 2026 in Rust

My solutions for [Advent of Code 2026](https://adventofcode.com/2026/), written in Rust.

I'm using Advent of Code as a personal challenge and as a way to learn Rust.

## Rules I'm setting for myself

- The solutions are my own. I don't use AI to find or implement solutions.
- AI Usage:
  - documentation lookups
  - Code-Review after I have solved the quiz successfully
  - syntax and semantics explanation

## Layout

Each day has two parts, and each part is its own Cargo crate in the workspace:

```
day_XX/
├── 1/   # part 1
└── 2/   # part 2
```

Each part folder contains:

- `src/main.rs`: the solution
- `input.txt`: my puzzle input
- `example.txt`: the example from the puzzle description
- `README.md`: notes on the puzzle

## Running

Run a single part from the repository root:

```sh
cargo run -p day01_part1
```

Crates are named `dayXX_partN`.
