// Setup smoke test. Expected results when everything works:
//
//   cargo run        -> prints the sums below
//   cargo test       -> 2 tests pass
//   cargo clippy     -> no warnings
//   cargo fmt --check -> passes
//   rust-analyzer    -> hover over `numbers` shows `Vec<i32>`, inlay hints show types
//   debugger         -> breakpoint on the `total += n` line in `sum_all` works

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

// ---------------------------------------------------------------------------
// "Classes": a struct holds data, an `impl` block adds methods.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    value: u32,
}

impl Counter {
    /// Associated function (no `self`), like a static member. Called as `Counter::new()`.
    fn new() -> Self {
        Counter { value: 0 }
    }

    /// Takes `&mut self`, like a non-const member function that modifies state.
    fn increment(&mut self) {
        self.value += 1;
    }

    /// Takes `&self`, like a const member function.
    fn value(&self) -> u32 {
        self.value
    }
}

// ---------------------------------------------------------------------------
// Enums: one type, several variants, each with its own data.
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Square(f64),
    Rectangle { w: f64, h: f64 },
}

impl Shape {
    /// `match` must cover every variant; the compiler checks this.
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Square(side) => side * side,
            Shape::Rectangle { w, h } => w * h,
        }
    }
}

// ---------------------------------------------------------------------------
// No inheritance: traits give shared behavior, default methods act like a
// base-class method that subclasses may override.
// ---------------------------------------------------------------------------

trait Animal {
    fn name(&self) -> String;

    /// Default implementation, "inherited" by every implementor.
    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }
}

struct Dog; // unit struct: no fields

struct Cat {
    lives: u8,
}

impl Animal for Dog {
    fn name(&self) -> String {
        "Dog".to_string()
    }
    // `speak` is not written here, so the default is used.
}

impl Animal for Cat {
    fn name(&self) -> String {
        format!("Cat ({} lives)", self.lives)
    }

    /// Overrides the default, like an overridden virtual method.
    fn speak(&self) -> String {
        "Meow".to_string()
    }
}

/// `trait Pet: Animal` means every Pet must also be an Animal (interface
/// inheritance; there is no data or implementation inherited).
trait Pet: Animal {
    fn owner(&self) -> String;

    fn describe(&self) -> String {
        format!("{} owned by {}", self.name(), self.owner())
    }
}

impl Pet for Cat {
    fn owner(&self) -> String {
        "Alice".to_string()
    }
}

/// `dyn Animal` is a trait object: runtime dispatch, like C++ virtual functions.
fn animal_demo() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { lives: 9 })];
    for animal in &zoo {
        println!("{}", animal.speak());
    }
}

fn oop_demo() {
    let mut counter = Counter::new();
    counter.increment();
    counter.increment();
    println!("counter = {} ({:?})", counter.value(), counter);

    let shapes = [
        Shape::Circle { radius: 1.0 },
        Shape::Square(2.0),
        Shape::Rectangle { w: 2.0, h: 3.5 },
    ];
    for shape in &shapes {
        println!("{:?} area = {:.2}", shape, shape.area());
    }

    animal_demo();

    let cat = Cat { lives: 9 };
    println!("{}", cat.describe());
}

// Deliberately triggers clippy::needless_range_loop.
fn sum_all(values: &[i32]) -> i32 {
    let mut total = 0;
    (0..values.len()).for_each(|i: usize| {
        let n = values[i];
        total += n; // <- good breakpoint: inspect `n` and `total`
    });
    total
}

fn sum_even(values: &[i32]) -> i32 {
    values.iter().filter(|v| *v % 2 == 0).sum()
}

fn find_first_negative(values: &[i32]) -> Option<usize> {
    values.iter().position(|&v| v < 0)
}

fn main() {
    let numbers: Vec<i32> = vec![3, -4, 8, 1, -7, 10];
    let points = [Point { x: 1, y: -2 }, Point { x: -3, y: 4 }];

    println!("numbers       = {:?}", numbers);
    println!("sum_all       = {}", sum_all(&numbers));
    println!("sum_even      = {}", sum_even(&numbers));
    println!("first_neg     = {:?}", find_first_negative(&numbers));

    for p in &points {
        println!("{:?} manhattan = {}", p, p.manhattan());
    }

    oop_demo();

    let ugly = [1, 2, 3];
    println!("ugly = {:?}", ugly);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_are_correct() {
        let v = [1, 2, 3, 4];
        assert_eq!(sum_all(&v), 10);
        assert_eq!(sum_even(&v), 6);
    }

    #[test]
    fn first_negative_is_found() {
        assert_eq!(find_first_negative(&[1, -2, 3]), Some(1));
        assert_eq!(find_first_negative(&[1, 2, 3]), None);
        assert_ne!(find_first_negative(&[1, 2, -3]), Some(1));
    }
}
