# Notes

This folder holds my general Rust notes and experiments. It's where I go to learn Rust while working on the Advent of Code solutions
## Contents

- `rust_starter.md`: a starting point for Rust coming from C++. It covers Cargo, crates, and the main language differences.
- `sandbox/`: a small program for checking that the toolchain, linter, rust-analyzer, and debugger work. It also has examples of structs, enums, traits, and tests.
- `derive_sample/`: a custom `#[derive(Describe)]` macro and the three crates it needs: the trait, the derive, and an app that uses it.

## Getting started

1. Read `rust_starter.md` first.
2. Read the Rust Book, chapters 1 to 10: https://doc.rust-lang.org/book/
3. Run `cargo run` and `cargo test` in `sandbox/` to check the setup.
4. Use `cargo clippy` after writing code to find more idiomatic patterns.

I'm not using AI to write solutions. Documentation lookups are fine.
