---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Structs, Enums & Pattern Matching
### Episode 4 — Rust from Scratch
**The Debugger Diary**

---

# Structs — Named Data

```rust
struct Point {
    x: f64,
    y: f64,
}

let origin = Point { x: 0.0, y: 0.0 };
let p      = Point { x: 3.0, y: 4.0 };

println!("({}, {})", p.x, p.y);   // (3, 4)
```

Structs group related fields under one name.
Field access uses `.` — same as every other language.

---

# `impl` — Adding Behavior

```rust
impl Point {
    // Associated function — no self — called as Point::origin()
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    // Method — borrows self
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    // Mutable method — needs &mut self
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}
```

`&self` = read-only borrow. `&mut self` = mutable borrow. No `self` = associated function (like a static method).

---

# Derived Traits

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

let p1 = Point { x: 1.0, y: 2.0 };
let p2 = p1.clone();

println!("{:?}", p1);    // Point { x: 1.0, y: 2.0 }
println!("{}", p1 == p2); // true
```

| Derive | What it gives you |
|---|---|
| `Debug` | `{:?}` and `{:#?}` printing |
| `Clone` | `.clone()` method |
| `PartialEq` | `==` and `!=` operators |

---

# Enums — A Type With Variants

```rust
enum Direction {
    North,
    South,
    East,
    West,
}

let heading = Direction::North;
```

Variants can also carry data:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },   // struct variant
    Write(String),               // tuple variant
    Color(u8, u8, u8),          // tuple variant
}
```

One enum, four completely different shapes of data.

---

# `Option<T>` — No Null

Rust has no `null`. Instead: `Option<T>`.

```rust
enum Option<T> {
    Some(T),   // there is a value
    None,      // there is no value
}
```

```rust
let name: Option<String> = Some("Alice".to_string());
let empty: Option<String> = None;

println!("{}", name.is_some());   // true
println!("{}", name.unwrap_or("Anonymous".to_string()));

// Transform the value inside Some without unwrapping:
let length: Option<usize> = name.as_ref().map(|s| s.len());
println!("{:?}", length);  // Some(5)
```

---

# `match` — Exhaustive Pattern Matching

```rust
let n = 7;

let label = match n {
    1       => "one",
    2 | 3   => "two or three",
    4..=9   => "four through nine",
    _       => "something else",
};

println!("{}", label);  // four through nine
```

- Every arm uses `=>`
- `_` is the wildcard (catch-all)
- **All cases must be covered** — the compiler enforces this

---

# `match` on Enums With Data

```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r)          => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h)   => w * h,
    }
}
```

The compiler knows every `Shape` variant. Add one without handling it → compile error.

---

# `if let` — Single-Variant Match

When you only care about one variant, `if let` beats a full `match`.

```rust
let maybe_name: Option<String> = Some("Alice".to_string());

// verbose
match &maybe_name {
    Some(name) => println!("Hello, {}!", name),
    None => {}
}

// concise
if let Some(name) = &maybe_name {
    println!("Hello, {}!", name);
}
```

Use `if let` when the "else" case is a no-op.

---

# `while let` — Loop Until Pattern Fails

```rust
let mut stack = vec![1, 2, 3];

while let Some(top) = stack.pop() {
    println!("{}", top);  // 3, 2, 1
}
```

`Vec::pop()` returns `Option<T>` — `Some` while items remain, `None` when empty.
`while let` keeps looping as long as the pattern matches.

---

# Destructuring

Patterns work anywhere Rust binds a name.

```rust
// In let bindings
let point = Point { x: 3.0, y: 4.0 };
let Point { x, y } = point;
println!("{} {}", x, y);  // 3 4

// Tuple struct
let pair = (10, "hello");
let (num, word) = pair;

// Function parameters
fn print_point(&Point { x, y }: &Point) {
    println!("({}, {})", x, y);
}
```

---

# Key Takeaways

- `struct` groups named fields; `impl` adds methods and associated functions
- `&self` = read, `&mut self` = write, no `self` = associated function
- `#[derive(Debug, Clone, PartialEq)]` auto-generates common trait impls
- `enum` variants can hold different shapes of data
- `Option<T>` replaces `null` — `Some(value)` or `None`
- `match` is exhaustive — every case must be handled
- `if let` for single-variant matching; `while let` for loop-until-None
- Destructuring unpacks structs, enums, and tuples in any binding

---

# What's Next — Episode 5

**Collections & Iterators**

- `Vec<T>` — the go-to growable list
- `HashMap<K, V>` and `HashSet<T>`
- `.iter()`, `.into_iter()`, `.iter_mut()` — what's the difference?
- `map`, `filter`, `flat_map`, `fold` — iterator adaptors
- `collect()` — turning an iterator back into a collection
- Chaining adaptors into a data pipeline

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
