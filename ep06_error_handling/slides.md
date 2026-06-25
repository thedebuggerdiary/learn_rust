---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Error Handling with Result & Option
### Episode 6 — Rust from Scratch
**The Debugger Diary**

---

# Two Kinds of Errors

Rust divides errors into two categories:

| Kind | Mechanism | Example |
|---|---|---|
| **Unrecoverable** | `panic!` | Index out of bounds, programmer bug |
| **Recoverable** | `Result<T, E>` | File not found, parse failure, network timeout |

Most errors are recoverable. Rust makes you handle them explicitly — there are no unchecked exceptions.

---

# `panic!` — Unrecoverable Errors

```rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);  // panics: index out of bounds

    panic!("something went very wrong: {}", 42);
}
```

`panic!` unwinds the stack (by default), prints a message, and exits.
Use it for **programmer errors** — cases that should never happen.

Run with `RUST_BACKTRACE=1` to see the full call stack on panic.

---

# `Result<T, E>` — Recoverable Errors

```rust
enum Result<T, E> {
    Ok(T),   // success — contains a value of type T
    Err(E),  // failure — contains an error of type E
}
```

A function that can fail returns `Result`:

```rust
fn parse_age(s: &str) -> Result<u32, String> {
    match s.parse::<u32>() {
        Ok(n)  => Ok(n),
        Err(e) => Err(format!("'{}' is not a valid age: {}", s, e)),
    }
}
```

The caller **must** handle the `Result` — ignoring it produces a compiler warning.

---

# Handling `Result` — `match`

```rust
match parse_age("30") {
    Ok(age) => println!("age is {}", age),
    Err(e)  => println!("error: {}", e),
}

match parse_age("abc") {
    Ok(age) => println!("age is {}", age),
    Err(e)  => println!("error: {}", e),  // error: 'abc' is not a valid age
}
```

`map` and `map_err` transform the `Ok` or `Err` value without unwrapping:

```rust
let doubled: Result<u32, String> = parse_age("21").map(|n| n * 2);
```

---

# `unwrap()` and `expect()`

```rust
let age: u32 = parse_age("25").unwrap();   // panics if Err

let age: u32 = parse_age("25")
    .expect("age must be a valid number");  // panics with custom message
```

**When is this acceptable?**

- Tests — a panic immediately tells you which assertion failed
- Prototypes — get it working first, handle errors later
- When logic guarantees `Ok` and the compiler can't see it

**Do not** use `unwrap()` in library code or production paths that can receive bad input.

---

# The `?` Operator — Propagate Without Boilerplate

`?` placed after a `Result` expression does this:
- If `Ok(value)` → unwraps and continues
- If `Err(e)` → immediately returns `Err(e)` from the current function

```rust
fn load_config(path: &str) -> Result<Config, std::io::Error> {
    let content = std::fs::read_to_string(path)?;  // return Err if read fails
    let config  = parse_config(&content)?;           // return Err if parse fails
    Ok(config)
}
```

Without `?`, each line would need its own `match`. With `?`, the happy path reads linearly.

---

# Chaining `?` — Clean Error Propagation

```rust
fn process(input: &str) -> Result<Report, AppError> {
    let record   = parse_record(input)?;     // AppError::ParseFailed
    let enriched = enrich(record)?;          // AppError::EnrichFailed
    let report   = build_report(enriched)?;  // AppError::ReportFailed
    Ok(report)
}
```

Each `?` either unwraps and continues, or returns immediately with the error. The function signature declares **what can go wrong** without cluttering the body.

The calling function can also use `?` — errors bubble up naturally.

---

# Custom Error Types

Strings work for quick demos. In real code, use an `enum`:

```rust
#[derive(Debug)]
enum ParseError {
    EmptyInput,
    MissingField(String),
    InvalidNumber { field: String, value: String },
}
```

Implement `std::fmt::Display` so the error prints nicely:

```rust
use std::fmt;

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::EmptyInput             => write!(f, "input is empty"),
            ParseError::MissingField(name)     => write!(f, "missing field: {}", name),
            ParseError::InvalidNumber { field, value } =>
                write!(f, "field '{}' has invalid number '{}'", field, value),
        }
    }
}
```

---

# `thiserror` — Derive Error Types

Writing `Display` and `Error` impls by hand is repetitive. `thiserror` generates them:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum ParseError {
    #[error("input is empty")]
    EmptyInput,

    #[error("missing field: {0}")]
    MissingField(String),

    #[error("field '{field}' has invalid number '{value}'")]
    InvalidNumber { field: String, value: String },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),  // #[from] auto-implements From<io::Error>
}
```

`#[from]` means `?` can auto-convert `io::Error` → `ParseError::Io`.

---

# `From` Trait — Automatic Error Conversion

`?` auto-converts error types using the `From` trait:

```rust
impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self {
        ParseError::InvalidNumber {
            field: "unknown".to_string(),
            value: e.to_string(),
        }
    }
}
```

Now `"42abc".parse::<i32>()?` in a function returning `Result<_, ParseError>` works automatically — the `ParseIntError` is converted to `ParseError::InvalidNumber` by `?`.

---

# `Box<dyn Error>` — The Easy Escape Hatch

When you have many different error types and don't need to inspect them programmatically:

```rust
use std::error::Error;

fn run() -> Result<(), Box<dyn Error>> {
    let s = std::fs::read_to_string("data.txt")?;  // io::Error auto-boxed
    let n: i32 = s.trim().parse()?;                 // ParseIntError auto-boxed
    println!("number: {}", n);
    Ok(())
}
```

`Box<dyn Error>` accepts any error type — no `From` impls needed. The trade-off: you can't match on the error variant.

---

# `Result` in `main`

`main` can return `Result` — errors are printed and the process exits with code 1:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;
    println!("parsed: {}", n);
    Ok(())
}
```

This is the idiomatic way to write quick programs that use `?` throughout.

---

# Key Takeaways

- `panic!` for unrecoverable bugs; `Result<T, E>` for expected failure modes
- `unwrap()` / `expect()` are fine in tests; avoid them in production error paths
- `?` propagates errors up the call stack — keeps the happy path linear
- Custom `enum` errors are more informative than `String` errors
- `thiserror` derives `Display` and `Error` — less boilerplate
- `#[from]` on a variant lets `?` auto-convert that error type
- `Box<dyn Error>` is the easiest multi-error escape hatch

---

# What's Next — Episode 7

**Real-World Rust: Traits, Generics & Async**

- Traits — defining shared behaviour, like interfaces
- Generics and trait bounds
- `async`/`await` — cooperative concurrency
- Tokio — the async runtime
- `serde` — serialise and deserialise JSON
- Where to go next: Axum, Actix, clap, embedded Rust

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
