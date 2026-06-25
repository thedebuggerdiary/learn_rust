---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Functions & Closures
### Episode 3 — Rust from Scratch
**The Debugger Diary**

---

# Function Syntax

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b   // no semicolon — this is the return value
}

fn greet(name: &str) {
    println!("Hello, {name}!");
    // no return type = returns ()
}
```

- Every parameter must have an explicit type
- Return type comes after `->` (omit if the function returns `()`)
- All Rust types must be annotated — no inference in function signatures

---

# Expressions vs Statements

This is Rust's most surprising rule for newcomers.

```rust
fn double(x: i32) -> i32 {
    x * 2        // expression — no semicolon — this is returned
}

fn nothing(x: i32) {
    x * 2;       // statement — semicolon makes it a statement, discards the value
}
```

**Expression** — produces a value. No semicolon at the end.
**Statement** — performs an action. Has a semicolon. Returns `()`.

Adding `;` to the last line of a function changes its return type to `()`.

---

# Early Return

```rust
fn safe_divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;   // explicit early return with keyword
    }
    a / b   // expression return at the end
}

println!("{}", safe_divide(10.0, 2.0));  // 5
println!("{}", safe_divide(10.0, 0.0));  // 0
```

Use `return` only when returning early. The idiomatic final return is always the trailing expression.

---

# Multiple Return Values — Tuples

```rust
fn min_max(nums: &[i32]) -> (i32, i32) {
    let mut min = nums[0];
    let mut max = nums[0];
    for &n in nums {
        if n < min { min = n; }
        if n > max { max = n; }
    }
    (min, max)   // return tuple — no semicolon
}

let data = [3, 1, 4, 1, 5, 9, 2, 6];
let (lo, hi) = min_max(&data);
println!("min={lo} max={hi}");  // min=1 max=9
```

---

# Closures — Anonymous Functions

```rust
// Function
fn double(x: i32) -> i32 { x * 2 }

// Equivalent closure
let double = |x: i32| -> i32 { x * 2 };

// Rust infers types — usually no annotation needed
let double = |x| x * 2;

println!("{}", double(5));   // 10
```

`|params| body` — pipes delimit the parameter list.
Single-expression bodies don't need braces.
Type inference works for closure parameters in most contexts.

---

# Closures Capture Their Environment

Unlike functions, closures can reference variables from their surrounding scope.

```rust
let threshold = 5;   // captured by reference

let is_big = |x| x > threshold;

println!("{}", is_big(3));   // false
println!("{}", is_big(7));   // true
```

```rust
let prefix = String::from("Hello");
let greet = |name: &str| format!("{prefix}, {name}!");

println!("{}", greet("Alice"));   // Hello, Alice!
```

The closure "closes over" `threshold` and `prefix` — hence the name.

---

# `move` Closures — Capture by Value

```rust
let name = String::from("Alice");

// Without move: borrows name — name must outlive the closure
let greet = || println!("Hello, {name}!");

greet();
println!("{name}");   // name still valid — it was borrowed

// With move: takes ownership — needed for threads and returning closures
let greet = move || println!("Hello, {name}!");
greet();
// println!("{name}");  // error — name was moved into the closure
```

Use `move` when the closure will outlive the current scope (threads, async tasks, returning from a function).

---

# The Fn Trait Family

Closures implement one or more of these traits based on how they capture:

| Trait | Called | Captures |
|---|---|---|
| `FnOnce` | Once only | Takes ownership of captured values |
| `FnMut` | Multiple times | Mutates captured values |
| `Fn` | Multiple times | Reads captured values (or captures nothing) |

```rust
fn call_once(f: impl FnOnce()) { f(); }
fn call_many(f: impl Fn())     { f(); f(); f(); }
```

Every `Fn` is also `FnMut`; every `FnMut` is also `FnOnce`.
Most closures you write in practice implement `Fn`.

---

# Higher-Order Functions

Functions that accept or return other functions.

```rust
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

let double = |x| x * 2;
let square = |x| x * x;

println!("{}", apply(double, 5));   // 10
println!("{}", apply(square, 5));   // 25
println!("{}", apply(|x| x + 10, 5));   // 15
```

`impl Fn(i32) -> i32` — "any type that implements `Fn(i32) -> i32`".
This is zero-cost: the compiler monomorphizes (specializes) the function for each concrete closure.

---

# Returning Closures

```rust
// impl Fn — concrete return type known at compile time (preferred)
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

let add5 = make_adder(5);
let add10 = make_adder(10);

println!("{}", add5(3));    // 8
println!("{}", add10(3));   // 13
```

`impl Fn(...)` works when the function has a single return path.
If you need to return different closure types conditionally, use `Box<dyn Fn(...)>`.

---

# A Closure Pipeline

```rust
let data = vec![1, 2, 3, 4, 5, 6, 7, 8];
let threshold = 4;

let result: Vec<i32> = data
    .iter()
    .filter(|&&x| x > threshold)   // keep > 4
    .map(|&x| x * x)               // square each
    .collect();

println!("{result:?}");   // [25, 36, 49, 64]
```

`filter`, `map`, and `collect` are iterator adaptors that accept closures.
The entire chain is lazy — no allocation happens until `.collect()`.
We'll cover iterators fully in Episode 5.

---

# Key Takeaways

- All function parameters and return types must be explicitly annotated
- **Trailing expression without `;` = return value**. Adding `;` discards the value.
- Use `return` only for early exits — idiomatic Rust uses trailing expressions
- Closures: `|params| body` — types usually inferred
- Closures capture their environment by reference by default
- `move` closures capture by value — needed for threads and returning closures
- `Fn`: read-only capture; `FnMut`: mutable capture; `FnOnce`: consuming capture
- `impl Fn(...)` for function parameters and simple return types
- Higher-order functions are zero-cost — the compiler specialises them per closure

---

# What's Next — Episode 4

**Structs, Enums & Pattern Matching**

- `struct` — defining custom data types
- `impl` — adding methods
- `enum` — a type that is one of several variants
- `Option<T>` — Rust's replacement for null
- `match` — exhaustive pattern matching
- `if let` and `while let` — concise pattern matching
- Destructuring structs and enums

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
