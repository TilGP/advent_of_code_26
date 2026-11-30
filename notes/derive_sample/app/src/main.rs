// Using the custom derive. The trait must be in scope to call `.describe()`.
use describe::Describe;

#[derive(Describe)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Describe)]
struct Pair(i32, String);

#[derive(Describe)]
struct Marker;

#[derive(Describe)]
struct Wrapper<T> {
    inner: T,
}

// Enums are rejected by the macro with a compile error:
// #[derive(Describe)]
// enum Nope { A, B }

fn main() {
    println!("{}", Point { x: 1, y: 2 }.describe());
    println!("{}", Pair(7, "seven".to_string()).describe());
    println!("{}", Marker.describe());
    println!("{}", Wrapper { inner: vec![1, 2] }.describe());
}
