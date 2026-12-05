---
name: fill-day-template
description: Fills the scaffolding of an Advent of Code day crate (day_XX) from a pasted puzzle description, without solving it. Use when the user pastes a puzzle text and asks to fill, prepare, or set up the template for a day.
disable-model-invocation: true
---

# Fill the template of a day

The user solves every puzzle themselves (see root `README.md`: no AI for finding or implementing solutions). This skill only prepares the day. **Never write solution logic, parsers, helper types, or algorithm hints.**

## Layout of `day_XX/`

```
Cargo.toml    # already exists, don't touch
README.md     # "# Day N" / "# Part 1" / "# Part 2" headings
example.txt   # example input from the puzzle text
input.txt     # user's puzzle input (pasted by user, never fetched)
src/main.rs   # template with todo!() in part_1 / part_2
```

## Steps

1. Determine the day number from the pasted text (`--- Day N: Title ---`) and open `day_NN/` (zero-padded). Read the existing files first; don't overwrite non-empty files without need.
2. Example files: write the example input as the puzzle shows it (raw input only, no commentary). Adapt them to the quiz: if the puzzle has several distinct examples, use descriptive names (`example_1.txt`, `example_2.txt`, or e.g. `example_1_1_square.txt` as in `day_03`), and split/reformat examples when that fits the quiz better (e.g. one file per grid, or the puzzle's inline example written as input lines). Keep `example.txt` for the main example.
3. `README.md`: replace `# Day N` with `# Day N: Title`, and add a 1-3 line neutral summary of the task under `# Part 1`, including the example's expected answer. Leave `# Part 2` empty until the user pastes part 2.
4. `src/main.rs`: keep the non-test code as is (`todo!()` bodies, `read`, `main`). Adapt the `tests` module to the quiz:
   - `part_1_example` asserts the example answer from the puzzle text (a string). Use several tests, a per-example constant, or a small `check(&[(input, expected)])` helper (like `day_04`) if the puzzle gives multiple examples or per-item expected values.
   - Leave `part_2_example` as `"TODO"`. Mark it `#[ignore = "part 2 not unlocked yet"]` while part 2 is unknown.
   - Test data may only come from the puzzle text (examples, intermediate values it states). Don't add tests that need the solution's own types or functions beyond `part_1`/`part_2`.
5. Leave `input.txt` alone. If it's empty, tell the user to paste their input (it can't be fetched).
6. Do not run `cargo run`. `cargo test` is expected to fail with `todo!()` on part 1; that's fine, but don't "fix" it.

## Part 2

When the user pastes part 2: add its summary under `# Part 2` in the README, add `example` data if new, set the `part_2_example` expected value, and remove the `#[ignore]`. Still no solution code.

## Final message

Short list of what was filled, plus a reminder that `input.txt` is empty if so.
