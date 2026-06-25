# Episode 3 — Functions & Closures

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1 & 2 — Setup, Variables, Types & Ownership

---

## Episode Overview

Functions and closures are the primary building blocks of Rust programs. This episode covers how to declare functions, the critical distinction between expressions and statements, and how Rust's closures differ from functions by capturing their surrounding environment. By the end you will be able to write higher-order functions, build closure-based pipelines, and understand the `Fn`/`FnMut`/`FnOnce` trait family.

---

## Section 1: Function Declaration

Every function in Rust is declared with `fn`, a name, a parameter list, and an optional return type.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn nothing() {
    // implicitly returns ()
}
```

**Key rules:**
- Every parameter must have an explicit type annotation — there is no inference inside function signatures.
- The return type follows `->`. If the function returns nothing, omit the `->` entirely (the return type is `()` implicitly).
- Function names in Rust use `snake_case` by convention.
- Functions can be defined in any order in a file — Rust does not require forward declarations.

---

## Section 2: Parameters and Type Annotations

```rust
fn describe(name: &str, age: u32, active: bool) -> String {
    format!("{name} is {age} years old and is {}active", if active { "" } else { "in" })
}

println!("{}", describe("Alice", 30, true));
// Alice is 30 years old and is active
```

You must annotate every parameter. There is no inference of parameter types from call sites. This is deliberate — function signatures serve as the contract between caller and callee, and forcing explicit types makes that contract self-documenting.

If you have a parameter you intentionally ignore, prefix it with `_`:

```rust
fn always_zero(_x: i32, _y: i32) -> i32 {
    0
}
```

---

## Section 3: Expressions vs Statements — The Return Mechanism

This is Rust's most surprising rule for developers coming from other languages.

**Statement:** performs an action, produces no value, ends with `;`.
**Expression:** produces a value, does NOT end with `;`.

Rust is an expression-oriented language. Most constructs — `if`, `match`, blocks `{}`, function calls — are expressions that produce a value.

```rust
// The last expression in a block IS the block's value
fn double(x: i32) -> i32 {
    x * 2       // expression — no semicolon — this becomes the return value
}

// Adding a semicolon makes it a statement — it no longer returns the value
fn broken(x: i32) -> i32 {
    x * 2;      // error[E0308]: mismatched types — expected i32, found ()
}
```

The same rule applies to `if` as an expression:

```rust
let label = if x > 0 { "positive" } else { "non-positive" };
```

And to blocks used inside expressions:

```rust
let y = {
    let a = 3;
    let b = 4;
    a * a + b * b   // the value of this block — no semicolon
};
println!("{y}");    // 25
```

**Practical rule:** every function body is a block. The last expression in the block — the one without a trailing `;` — is the return value. If all lines end with `;`, the block evaluates to `()`.

---

## Section 4: Multiple Return Values with Tuples

Rust functions return exactly one value, but that value can be a tuple — which effectively gives you multiple return values.

```rust
fn min_max(nums: &[i32]) -> (i32, i32) {
    let mut min = nums[0];
    let mut max = nums[0];
    for &n in nums {
        if n < min { min = n; }
        if n > max { max = n; }
    }
    (min, max)
}

let data = [3, 1, 4, 1, 5, 9, 2, 6];
let (lo, hi) = min_max(&data);
println!("min={lo} max={hi}");  // min=1 max=9
```

Destructuring the returned tuple directly in the `let` binding is idiomatic. You can also index: `result.0`, `result.1`.

In Episode 6 (Error Handling) we'll see `Result<T, E>` — Rust's standard way to return either a value or an error.

---

## Section 5: Early Return

```rust
fn safe_divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;   // explicit early return
    }
    a / b   // trailing expression — implicit return
}
```

Use the `return` keyword only for early exits. Using `return` on the last line of a function is not idiomatic — just use a trailing expression.

Another early-return pattern with guard clauses:

```rust
fn process(name: &str, age: u32) -> String {
    if name.is_empty() {
        return String::from("Name required");
    }
    if age > 150 {
        return String::from("Age seems invalid");
    }
    format!("{name} is {age} years old")
}
```

---

## Section 6: Closures

A closure is an anonymous function that can capture variables from its surrounding scope.

### Basic syntax

```rust
// Named function
fn double(x: i32) -> i32 { x * 2 }

// Equivalent closure — verbose
let double = |x: i32| -> i32 { x * 2 };

// Closure — types inferred from context
let double = |x| x * 2;

println!("{}", double(5));   // 10
```

The pipe characters `|...|` delimit the parameter list. For a single-expression body you can omit the braces.

Type inference for closure parameters works when the closure is passed to a function that has a concrete signature, or when the compiler can infer the type from usage. If it cannot infer, you must annotate.

### Multi-line closure

```rust
let transform = |s: &str| {
    let trimmed = s.trim();
    let upper = trimmed.to_uppercase();
    format!("[{upper}]")
};

println!("{}", transform("  hello  "));   // [HELLO]
```

---

## Section 7: Closure Capture

The defining feature of closures is that they can reference variables from their enclosing scope.

### Capture by immutable reference (default for reads)

```rust
let threshold = 5;

let is_big = |x| x > threshold;   // threshold captured by &

println!("{}", is_big(3));   // false
println!("{}", is_big(7));   // true
println!("{threshold}");     // threshold still accessible
```

### Capture by mutable reference

```rust
let mut count = 0;

let mut increment = || {
    count += 1;   // count captured by &mut
    count
};

println!("{}", increment());   // 1
println!("{}", increment());   // 2
// println!("{count}");  // error — count is mutably borrowed while increment exists
println!("{}", increment());   // 3
```

### Capture by value — the `move` keyword

```rust
let name = String::from("Alice");

let greet = move || println!("Hello, {name}!");   // name moved into closure

greet();
// println!("{name}");  // error — name was moved
```

Use `move` when the closure must outlive the captured data's scope — for example, when spawning a thread or returning a closure from a function.

---

## Section 8: The Fn Trait Family

Closures don't have a concrete type you can name — each closure is a unique anonymous type. They are usable through the `Fn` family of traits.

| Trait | What it means | Called how many times |
|---|---|---|
| `FnOnce` | Closure may consume (take ownership of) captured values | Once — calling it again would use an already-moved value |
| `FnMut` | Closure mutates captured values | Multiple times, but requires `&mut` access to the closure |
| `Fn` | Closure only reads (or captures nothing) | Multiple times concurrently |

The relationship: `Fn: FnMut: FnOnce`. Every `Fn` closure also implements `FnMut` and `FnOnce`. Every `FnMut` implements `FnOnce`.

```rust
// FnOnce — consumes a String
let s = String::from("hello");
let consume = move || drop(s);   // FnOnce — s is moved into the closure and dropped on call
consume();
// consume();  // error — cannot call FnOnce twice

// FnMut — mutates captured data
let mut total = 0;
let mut add = |n| { total += n; };
add(5); add(10);
drop(add);   // end the mutable borrow
println!("{total}");   // 15

// Fn — read-only capture
let factor = 3;
let triple = |x| x * factor;   // Fn
println!("{} {}", triple(4), triple(5));   // 12 15
```

**When to use each in function parameters:**
- Accept `impl Fn(...)` when you call the closure multiple times and only read captures
- Accept `impl FnMut(...)` when you need to call it multiple times and it modifies state
- Accept `impl FnOnce(...)` when you only need to call it once (most permissive bound)

---

## Section 9: Higher-Order Functions

A higher-order function accepts a function or closure as a parameter, or returns one.

### Accepting a closure

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

// Using impl Fn syntax (equivalent, more readable)
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

println!("{}", apply(|x| x * 2, 5));    // 10
println!("{}", apply(|x| x + 10, 5));   // 15
```

### Transforming a collection with a higher-order function

```rust
fn transform(data: &[i32], f: impl Fn(i32) -> i32) -> Vec<i32> {
    data.iter().map(|&x| f(x)).collect()
}

let nums = vec![1, 2, 3, 4, 5];
let doubled = transform(&nums, |x| x * 2);
let squared = transform(&nums, |x| x * x);

println!("{doubled:?}");   // [2, 4, 6, 8, 10]
println!("{squared:?}");   // [1, 4, 9, 16, 25]
```

These calls are **monomorphized** — the compiler generates a separate specialized version of `transform` for each concrete closure type. The abstraction is truly zero-cost.

---

## Section 10: Returning Closures

### `impl Fn` — compile-time known type

When a function always returns the same closure type, use `impl Fn(...)`:

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n   // n is moved into the closure
}

let add5 = make_adder(5);
let add10 = make_adder(10);

println!("{}", add5(3));    // 8
println!("{}", add10(7));   // 17
```

### `Box<dyn Fn>` — runtime dispatch

When you need to return different closure types from different branches:

```rust
fn make_transform(double: bool) -> Box<dyn Fn(i32) -> i32> {
    if double {
        Box::new(|x| x * 2)
    } else {
        Box::new(|x| x + 100)
    }
}

let f = make_transform(true);
println!("{}", f(5));   // 10
```

`Box<dyn Fn(...)>` heap-allocates the closure and uses dynamic dispatch (a vtable call). Use `impl Fn` when possible — it's faster.

---

## Section 11: Pipeline Demo

Closures shine when chained with iterator methods. Here is a complete pipeline example that reads a list of scores, filters out low scores, normalizes them, and formats the output.

```rust
fn run_pipeline(scores: &[i32], cutoff: i32, max_score: i32) -> Vec<String> {
    scores
        .iter()
        .filter(|&&s| s >= cutoff)
        .map(|&s| {
            let pct = (s * 100) / max_score;
            format!("{s} ({pct}%)")
        })
        .collect()
}

fn main() {
    let scores = vec![45, 78, 23, 91, 67, 55, 88];
    let results = run_pipeline(&scores, 60, 100);
    for r in &results {
        println!("{r}");
    }
    // 78 (78%)
    // 91 (91%)
    // 67 (67%)
    // 88 (88%)
}
```

Each step in the chain is lazy — no work is done until `.collect()` pulls values through the iterator. We'll dive deeper into iterators in Episode 5.

---

## Key Takeaways

- Function signatures require explicit parameter and return types — no inference
- **No semicolon on last expression = return value**; `;` discards and returns `()`
- Use `return` only for early exits; use trailing expressions for normal returns
- Closures: `|params| body` — concise anonymous functions
- Closures capture their environment automatically; `move` forces capture by value
- `Fn`: read-only; `FnMut`: mutable; `FnOnce`: consuming — in order of restrictiveness
- Accept `impl Fn(...)` in parameters; use `Box<dyn Fn(...)>` when you need dynamic dispatch
- Returning closures: prefer `impl Fn(...)` over `Box<dyn Fn(...)>` when the type is known at compile time

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `mismatched types: expected i32, found ()` | Last line of a function has a `;` when it shouldn't | Remove the `;` from the last expression |
| `cannot infer type for type parameter` | Closure type cannot be inferred from context | Annotate the parameter: `\|x: i32\| ...` |
| `closure may outlive the current function` | Closure captures a reference that doesn't live long enough | Add `move` before `\|`: `move \|\| ...` |
| `cannot borrow as mutable because it is also borrowed as immutable` | Using a value while an `FnMut` closure that captured it is alive | Call `drop(closure)` or restructure scope |
| `expected a closure that implements Fn, found one that implements FnMut` | Passed an `FnMut` where `Fn` is required | Ensure the closure doesn't mutate captured values, or change the bound to `FnMut` |
| `cannot move out of `x`, as it is not declared as mutable` | `move` closure moved a non-`mut` captured value | Declare the original binding as `let mut` if mutation is needed |

---

## Further Reading

- doc.rust-lang.org/book/ch03-03-how-functions-work.html — functions chapter
- doc.rust-lang.org/book/ch13-01-closures.html — closures chapter
- doc.rust-lang.org/std/ops/trait.Fn.html — Fn trait documentation
- Episode 4: Structs, Enums & Pattern Matching — `struct`, `impl`, `enum`, `match`, `Option<T>`
