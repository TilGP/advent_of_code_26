# Rust starter notes (coming from C++)

## Cargo

Cargo is Rust's build system and package manager in one tool. Think CMake + a package manager (vcpkg/Conan) + a test runner, all built in.

- `Cargo.toml`: the manifest (name, version, edition, dependencies). Like your CMakeLists plus dependency list.
- `Cargo.lock`: exact resolved versions of everything. Commit it for binaries (as we do here).
- `target/`: build output. Gitignored.

Commands you'll use most:

| Command | What it does |
| --- | --- |
| `cargo new name` | Create a new package |
| `cargo build` | Compile (debug by default) |
| `cargo build --release` | Optimized build |
| `cargo run -p day01_part1` | Build and run a workspace member |
| `cargo test` | Run tests (`#[test]` functions, plus doc tests) |
| `cargo check` | Type-check only, much faster than build |
| `cargo clippy` | Linter (very good at teaching idiomatic Rust) |
| `cargo fmt` | Formatter (rustfmt), no style debates |
| `cargo doc --open` | Build and open docs for your code and dependencies |

Tooling is installed via `rustup`. You'll also want the `rust-analyzer` extension in your editor.

## Crates

- A **crate** is the unit of compilation, roughly a library or executable target. A **package** is a directory with a `Cargo.toml` that contains one or more crates.
- A **dependency** is another crate from crates.io. You declare it in `Cargo.toml` and Cargo downloads, compiles, and links it. There is no `#include` plus manual linking.
- In this repo, the root `Cargo.toml` is a **workspace**. Each `day_XX/Y` folder is a separate package/binary crate, all built together.
- The standard library (`std`) is itself a crate that is always available.

## Important differences from C++

**Modules, not headers**
- No `#include`, no header/source split, no header guards.
- A file is a module. Declare with `mod name;` and import with `use crate::name::Thing;`.
- Everything is private by default. Use `pub` to export.

**Ownership and borrowing (the big one)**
- Every value has exactly one owner. When the owner goes out of scope, the value is dropped (this is RAII, like destructors).
- Assignment and passing by value **move** by default. The old variable can't be used anymore. Types that are cheap to copy opt in with `Copy`. Deep copies need an explicit `.clone()`.
- References: `&T` (shared, read-only) or `&mut T` (exclusive, mutable). The compiler enforces: many `&` or exactly one `&mut`, never both at once. This is what prevents dangling pointers and data races at compile time.
- Lifetimes (`'a`) are how the compiler checks that references stay valid. You will meet them, but you can ignore them for a while.

**Variables are immutable by default**
- `let x = 5;` cannot be changed. `let mut x = 5;` can.

**No null, no exceptions**
- `Option<T>` (`Some(v)` / `None`) replaces nullable pointers.
- `Result<T, E>` (`Ok(v)` / `Err(e)`) replaces most exceptions. The `?` operator propagates errors up.
- `panic!` is for unrecoverable bugs (similar to `abort`).

**Enums carry data and `match` is exhaustive**
- `enum Shape { Circle(f64), Rect { w: f64, h: f64 } }`. Use `match` to handle every case; the compiler forces you to cover them all.

**No classes or inheritance**
- Data lives in `struct`s. Behavior is added with `impl` blocks.
- Polymorphism uses `trait`s (like interfaces or pure virtual classes). Generics use trait bounds instead of duck-typed templates.

**Strings**
- `String` is owned and growable (like `std::string`).
- `&str` is a borrowed slice (like `std::string_view`).

**Iterators over raw loops**
- `v.iter().filter(|x| **x > 3).map(|x| x * 2).sum::<i32>()` is lazy and typically compiles to the same code as a hand-written loop.

**Expressions**
- The last expression in a block without a `;` is its return value. `return` is only needed for early exits.
- Blocks, `if`, and `match` are all expressions.

**Safety defaults**
- Array/vector indexing is bounds-checked (panics on out-of-range).
- Integer overflow panics in debug builds and wraps in release builds.
- No undefined behavior in safe code. `unsafe` blocks exist, but you won't need them for AoC.

**Macros use `!`**
- `println!("{}", x)`, `vec![1, 2]`, `assert_eq!(a, b)`. Formatting uses `{}` (Display) and `{:?}` (Debug).

## Quick C++ to Rust map

| C++ | Rust |
| --- | --- |
| `std::vector<T>` | `Vec<T>` |
| `std::unordered_map` | `HashMap<K, V>` |
| `std::optional<T>` | `Option<T>` |
| `std::string_view` | `&str` |
| `std::unique_ptr<T>` | `Box<T>` |
| `const T&` | `&T` |
| `T&` | `&mut T` |
| `auto` | `let` (type inference) |
| `virtual` / abstract class | `trait` / `dyn Trait` |
| `std::cin >> x` | `std::io::stdin().read_line(&mut s)` |

## Learning resources

- The Rust Book: https://doc.rust-lang.org/book/ (best starting point, read chapters 1–10 first)
- Rustlings: small exercises that fix broken code, `cargo install rustlings`
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Std library docs: https://doc.rust-lang.org/std/ (use this for the minimal documentation lookups)

## Suggested order for AoC

1. Read the Book through chapters on ownership, structs/enums, and collections.
2. Solve day 1 part 1 with `String`, `Vec`, `lines()`, `parse::<i32>()`.
3. Learn `Option`/`Result` and `?` as soon as you need to parse input.
4. Use `cargo clippy` after each solution to pick up idiomatic patterns.
