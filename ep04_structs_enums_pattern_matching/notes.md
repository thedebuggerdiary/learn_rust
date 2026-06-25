# Episode 4 — Structs, Enums & Pattern Matching

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–3 (setup, ownership, functions & closures)

---

## Episode Overview

Rust organises data with structs and enums rather than class hierarchies. This episode covers how to define and implement structs, how enums carry data (not just names), and how Rust's `match` expression — combined with `Option<T>` — replaces both `null` and `switch`/`when` from other languages. By the end you will have a working shape hierarchy built with these primitives.

---

## Section 1: Struct Definition and Instantiation

A struct is a named collection of fields, each with its own type.

```rust
struct Point {
    x: f64,
    y: f64,
}
```

Create an instance by providing every field:

```rust
let origin = Point { x: 0.0, y: 0.0 };
let p      = Point { x: 3.0, y: 4.0 };
```

Fields are accessed with `.`:

```rust
println!("x={}, y={}", p.x, p.y);
```

**Struct update syntax** — copy remaining fields from another instance:

```rust
let p2 = Point { x: 10.0, ..p };  // y copied from p
```

**Tuple structs** — fields are positional, not named:

```rust
struct Color(u8, u8, u8);

let red = Color(255, 0, 0);
println!("{}", red.0);  // 255
```

**Unit structs** — no fields; useful as marker types:

```rust
struct Marker;
```

---

## Section 2: `impl` Blocks — Methods and Associated Functions

Behaviour is attached to a struct in an `impl` block.

```rust
impl Point {
    // Associated function — no self parameter
    // Called as Point::origin()
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    // Method — immutable borrow of self
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    // Method — mutable borrow of self
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}
```

**`&self`** borrows the instance read-only. The caller retains ownership.
**`&mut self`** borrows mutably — the instance must have been declared `mut`.
**No `self`** — an associated function (equivalent to a static method). Called via `Point::origin()`.

You can have multiple `impl` blocks for the same type — the compiler merges them.

---

## Section 3: Derived Traits

Rust traits define shared behaviour. Many common ones can be auto-generated with `#[derive(...)]`:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}
```

| Derive | What it gives you |
|---|---|
| `Debug` | `println!("{:?}", p)` and `println!("{:#?}", p)` (pretty-print) |
| `Clone` | `p.clone()` — deep copy |
| `Copy` | Implicit copy on assignment (only for stack-only types) |
| `PartialEq` | `p1 == p2` and `p1 != p2` by field comparison |
| `Eq` | Total equality (requires `PartialEq`; add when no NaN-like edge cases) |
| `Hash` | Required to use the type as a `HashMap` key |
| `Default` | `Point::default()` — zeroes out all fields |

`Debug` is the most commonly derived. Always add it while developing so you can print values with `{:?}`.

---

## Section 4: Enums — Variants With and Without Data

An enum defines a type with a fixed set of variants:

```rust
enum Direction {
    North,
    South,
    East,
    West,
}

let heading = Direction::North;
```

**Variants can carry data.** Each variant can have a different shape:

```rust
enum Message {
    Quit,                        // no data
    Move { x: i32, y: i32 },   // struct variant
    Write(String),               // tuple variant (one field)
    Color(u8, u8, u8),          // tuple variant (three fields)
}
```

This is an algebraic data type — a tagged union. The enum value knows which variant it is at runtime, and the compiler tracks this.

```rust
let m = Message::Move { x: 10, y: 20 };
```

---

## Section 5: `Option<T>` — Rust's Answer to Null

Rust has no `null`, `nil`, or `None` pointer. Instead, the possibility of absence is encoded in the type system via `Option<T>`:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

`Option<String>` is a fundamentally different type from `String`. You cannot accidentally use an `Option<String>` where a `String` is required — the compiler stops you.

```rust
let name: Option<String> = Some("Alice".to_string());
let empty: Option<String> = None;
```

**Common methods:**

```rust
name.is_some()              // true if Some
name.is_none()              // true if None
name.unwrap()               // panics if None — avoid in production
name.unwrap_or("default".to_string())   // fallback value
name.unwrap_or_else(|| compute_default())
name.as_ref()               // Option<&T> from &Option<T>
name.map(|s| s.len())       // transform the inner value; None passes through
name.and_then(|s| lookup(s)) // chain operations that return Option
```

The `map` method is particularly useful — it transforms the value inside `Some` without unwrapping:

```rust
let name: Option<String> = Some("Alice".to_string());
let length: Option<usize> = name.as_ref().map(|s| s.len());
// Some(5)
```

---

## Section 6: `match` — Exhaustive Pattern Matching

`match` is an expression that compares a value against a series of patterns:

```rust
let n = 7;

let label = match n {
    1       => "one",
    2 | 3   => "two or three",   // | is "or"
    4..=9   => "four through nine", // inclusive range
    _       => "something else",    // wildcard
};
```

**Every arm is `pattern => expression`.** The result of the matched arm is the result of the whole `match`.

**Exhaustiveness:** the compiler verifies all possible values are covered. Remove the `_` arm above and it will fail to compile if any integer is unaccounted for.

**Match guards** — add an `if` condition to an arm:

```rust
match n {
    x if x < 0  => println!("negative: {}", x),
    x if x == 0 => println!("zero"),
    x            => println!("positive: {}", x),
}
```

---

## Section 7: Match on Enums With Data

When matching an enum variant that carries data, you destructure it in the pattern:

```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r)        => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h)  => w * h,
        Shape::Triangle(b, h)   => 0.5 * b * h,
    }
}
```

**Adding a new variant to `Shape` immediately causes a compile error in every non-exhaustive `match`.** This is the key advantage over string/integer dispatch: the compiler catches every missed case.

Matching struct variants:

```rust
enum Message {
    Move { x: i32, y: i32 },
}

match msg {
    Message::Move { x, y } => println!("move to {},{}", x, y),
}
```

---

## Section 8: `if let` — Single-Variant Matching

When you only care about one pattern and want to ignore the rest, `if let` is cleaner than `match`:

```rust
let opt: Option<i32> = Some(42);

// match — verbose when you don't care about None
match opt {
    Some(n) => println!("got {}", n),
    None => {}
}

// if let — reads like "if the value is Some(n)"
if let Some(n) = opt {
    println!("got {}", n);
}
```

`if let` accepts an `else` branch:

```rust
if let Some(n) = opt {
    println!("got {}", n);
} else {
    println!("nothing");
}
```

Works with any pattern, not just `Option`:

```rust
if let Shape::Circle(r) = shape {
    println!("it's a circle with radius {}", r);
}
```

---

## Section 9: `while let` — Loop Until Pattern Fails

`while let` keeps looping as long as the pattern matches:

```rust
let mut stack: Vec<i32> = vec![1, 2, 3];

while let Some(top) = stack.pop() {
    println!("{}", top);  // prints 3, then 2, then 1
}
// stack is now empty; pop() returned None, loop exits
```

`Vec::pop()` returns `Option<T>` — `Some(value)` when an element is removed, `None` when the vector is empty. This is the idiomatic pattern for draining a stack.

---

## Section 10: Destructuring in Patterns

Patterns appear anywhere Rust binds a name — not just in `match`.

**In `let` bindings:**

```rust
let point = Point { x: 3.0, y: 4.0 };
let Point { x, y } = point;
println!("{} {}", x, y);  // 3 4

let pair = (10, "hello");
let (num, word) = pair;
```

**In function parameters:**

```rust
fn distance(Point { x: x1, y: y1 }: &Point,
            Point { x: x2, y: y2 }: &Point) -> f64 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}
```

**In `for` loops:**

```rust
let pairs = vec![(1, 'a'), (2, 'b'), (3, 'c')];
for (n, c) in &pairs {
    println!("{}: {}", n, c);
}
```

**Ignoring fields with `..`:**

```rust
let Point { x, .. } = point;  // bind only x, ignore the rest
```

---

## Key Takeaways

- `struct` groups named fields; `impl` adds methods and associated functions
- `&self` = read-only borrow, `&mut self` = mutable borrow, no `self` = associated function
- `#[derive(Debug, Clone, PartialEq)]` auto-generates common trait impls
- Enum variants can hold different shapes of data — tagged unions
- `Option<T>` replaces `null`: `Some(value)` or `None`
- `match` is exhaustive — missing a case is a compile error
- `if let` for a single variant; `while let` for loop-until-None
- Destructuring works in `let`, `for`, function parameters, and all pattern positions

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `non-exhaustive patterns` | `match` doesn't cover all variants | Add missing arms or use `_` wildcard |
| `cannot move out of ... which is behind a shared reference` | Tried to move a value out of a `match` arm on a reference | Match on `&shape` and bind by reference, or use `.clone()` |
| `use of moved value` in `match` | Matched an owned enum twice | Match on a reference `&my_enum` or clone before matching |
| `expected struct X, found enum variant X::Y` | Used `X::Y { }` where pattern syntax differs | Use `X::Y(fields)` for tuple variants, `X::Y { field }` for struct variants |
| `mismatched types: expected Option<T>, found T` | Forgot to wrap a value in `Some(...)` | Return `Some(value)` or use `?` |

---

## Further Reading

- doc.rust-lang.org/book/ch05-00-structs — The Rust Book, Chapter 5
- doc.rust-lang.org/book/ch06-00-enums — The Rust Book, Chapter 6 (enums & match)
- doc.rust-lang.org/std/option — `Option<T>` API reference
- doc.rust-lang.org/book/ch18-00-patterns — Patterns and matching (advanced)
- Episode 5: Collections & Iterators — `Vec`, `HashMap`, iterator adaptors
