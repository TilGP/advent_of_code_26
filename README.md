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

Each day is its own Cargo crate in the workspace and contains both parts in a single executable:

```
day_XX/
├── Cargo.toml
├── README.md     # notes on the puzzle (part 1 and part 2)
├── input.txt     # my puzzle input
├── example.txt   # the example from the puzzle description
└── src/main.rs   # `part_1`, `part_2`, `main` and the example tests
```

## Running

Run a day (prints both parts) from the repository root:

```sh
cargo run -p day01
```

Crates are named `dayXX`. Run the example tests with `cargo test -p day01`.
