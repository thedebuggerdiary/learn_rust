# Episode 6 — Error Handling with Result & Option

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–5 (ownership, functions, structs, enums, collections)

---

## Episode Overview

Rust has no exceptions. All recoverable errors are represented as values — specifically as `Result<T, E>`. This episode covers the full error-handling toolkit: `panic!` for unrecoverable bugs, `Result` for expected failure modes, the `?` operator for clean propagation, custom error types, and the `thiserror` crate. The demo is a record parser that reads structured CSV-like data from a string slice and surfaces meaningful errors through the call stack.

---

## Section 1: Recoverable vs Unrecoverable Errors

Rust distinguishes two classes of error:

**Unrecoverable errors** terminate the program. They represent programmer mistakes — conditions that should never occur in correct code. The mechanism is `panic!`.

**Recoverable errors** are expected failure modes — bad input, missing files, network timeouts. The mechanism is `Result<T, E>`. The type system forces every caller to decide what to do with a failure.

This distinction means there are no "surprise" failures: if a function can fail, its signature says so. If a function returns a plain `T`, it cannot fail at the type level.

---

## Section 2: `panic!` — Unrecoverable Errors

`panic!` immediately stops the current thread:

```rust
fn main() {
    panic!("something went badly wrong");
}
```

Common causes of implicit panics:
- `v[i]` when `i >= v.len()`
- `unwrap()` on `None` or `Err`
- integer overflow in debug builds
- `todo!()`, `unimplemented!()`, `unreachable!()`

**When to use `panic!` explicitly:**
- A precondition was violated — the caller passed something impossible
- A programmer invariant was broken (e.g., an index that must always be in range)
- Test assertions (`assert!`, `assert_eq!`)

**When NOT to use it:**
- User provides bad input (use `Result` instead)
- External file is missing or malformed (use `Result`)
- Any recoverable failure your caller might want to handle

**Backtraces:** set `RUST_BACKTRACE=1` in the environment before running to see a full stack trace when a panic occurs.

---

## Section 3: `Result<T, E>` — Returning Recoverable Errors

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

A function that might fail returns `Result`:

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}
```

The caller receives a `Result` and must decide what to do:

```rust
match divide(10.0, 2.0) {
    Ok(result) => println!("result: {}", result),
    Err(e)     => println!("error: {}", e),
}
```

Ignoring a `Result` produces a compiler warning (`unused Result that must be used`). Rust makes it structurally difficult to silently swallow errors.

---

## Section 4: Matching on `Result` — `map`, `map_err`

Full `match` is always available, but `Result` also has combinator methods:

```rust
let result: Result<i32, String> = "42".parse::<i32>().map_err(|e| e.to_string());

// map — transform the Ok value
let doubled: Result<i32, String> = result.map(|n| n * 2);

// map_err — transform the Err value
let remapped = result.map_err(|e| format!("parse failed: {}", e));

// and_then — chain operations that return Result
let chained = "10".parse::<i32>()
    .map_err(|e| e.to_string())
    .and_then(|n| if n > 0 { Ok(n) } else { Err("must be positive".to_string()) });

// is_ok / is_err
println!("{}", result.is_ok());
```

---

## Section 5: `unwrap()` and `expect()`

`unwrap()` returns the `Ok` value or panics on `Err`:

```rust
let n: i32 = "42".parse().unwrap();          // fine
let n: i32 = "abc".parse().unwrap();         // panics
```

`expect()` is identical but adds a message:

```rust
let n: i32 = "abc".parse().expect("input must be a number");
// thread 'main' panicked at 'input must be a number: ...'
```

**Acceptable uses:**
- Tests — a panic immediately surfaces the failure
- Prototypes and example code
- After a logic check proves the value must be `Ok`, but the compiler can't prove it

**Avoid in:**
- Library code that callers depend on
- Any path that handles user input or external data

---

## Section 6: The `?` Operator — Propagating Errors

`?` is syntactic sugar for "return early with the error if this is `Err`":

```rust
// Without ?
fn read_username(path: &str) -> Result<String, std::io::Error> {
    let content = match std::fs::read_to_string(path) {
        Ok(s)  => s,
        Err(e) => return Err(e),
    };
    Ok(content.trim().to_string())
}

// With ?
fn read_username(path: &str) -> Result<String, std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    Ok(content.trim().to_string())
}
```

`?` can only be used in functions that return `Result` (or `Option`). Using it in a function that returns `()` is a compile error.

**What `?` actually does:**

```rust
value?
// expands roughly to:
match value {
    Ok(v)  => v,
    Err(e) => return Err(From::from(e)),
}
```

The `From::from(e)` call is how `?` auto-converts error types — explained in Section 10.

---

## Section 7: Chaining `?` Through Multiple Calls

The real power of `?` is how it flattens deeply nested error handling:

```rust
fn process_file(path: &str) -> Result<Report, AppError> {
    let raw     = std::fs::read_to_string(path)?;  // io::Error → AppError
    let records = parse_records(&raw)?;              // ParseError → AppError
    let report  = build_report(records)?;            // ReportError → AppError
    Ok(report)
}
```

Each `?` either produces a value and continues, or immediately returns an error to the caller. The function body reads like the happy path — errors are not visible unless you look at the return type.

---

## Section 8: Custom Error Enums (Without `thiserror`)

Strings as errors are simple but not inspectable. Custom enums give callers the ability to match on error cases:

```rust
use std::fmt;

#[derive(Debug)]
enum ParseError {
    EmptyInput,
    MissingField(String),
    InvalidNumber { field: String, value: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyInput => write!(f, "input is empty"),
            ParseError::MissingField(name) => write!(f, "missing required field: {}", name),
            ParseError::InvalidNumber { field, value } =>
                write!(f, "field '{}' contains invalid number '{}'", field, value),
        }
    }
}

impl std::error::Error for ParseError {}
```

Implementing `std::error::Error` makes your type compatible with the rest of the ecosystem — `Box<dyn Error>`, logging libraries, etc.

---

## Section 9: `thiserror` — Derived Error Types

`thiserror` is a lightweight proc-macro crate that generates `Display` and `Error` impls:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum ParseError {
    #[error("input is empty")]
    EmptyInput,

    #[error("missing required field: {0}")]
    MissingField(String),

    #[error("field '{field}' contains invalid number '{value}'")]
    InvalidNumber { field: String, value: String },

    #[error("io error")]
    Io(#[from] std::io::Error),
}
```

`#[error("...")]` generates the `Display` impl — `{0}` refers to the first unnamed field, `{field}` refers to named fields.

`#[from]` generates a `From<io::Error>` impl so that `?` can auto-convert `io::Error` into `ParseError::Io`.

---

## Section 10: `Box<dyn Error>` — The Easy Escape Hatch

When a function uses many different error types and the caller doesn't need to distinguish them, `Box<dyn std::error::Error>` is convenient:

```rust
use std::error::Error;

fn run() -> Result<(), Box<dyn Error>> {
    let content = std::fs::read_to_string("data.txt")?;  // io::Error → Box
    let n: i32  = content.trim().parse()?;                // ParseIntError → Box
    println!("n = {}", n);
    Ok(())
}
```

Any type that implements `std::error::Error` is automatically coerced into `Box<dyn Error>` by `?`. The trade-off: at the call site you cannot match on which error occurred — you can only display or log it.

For applications and scripts, `Box<dyn Error>` is often the right choice. For libraries, prefer a concrete error type so callers can handle specific cases.

---

## Section 11: `Result` in `main`

`main` is allowed to return `Result<(), E>` where `E: Debug`. The runtime prints the error and exits with status code 1:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;
    println!("parsed: {}", n);
    Ok(())
}
```

This is the idiomatic pattern for command-line tools and scripts that use `?` throughout.

---

## Key Takeaways

- `panic!` for unrecoverable programmer errors; `Result<T, E>` for expected failures
- `unwrap()` / `expect()` panic on `Err` — fine in tests, dangerous in production paths
- `?` propagates errors without boilerplate; requires the function to return `Result`
- Custom `enum` errors are more useful than `String` errors — callers can match on variants
- `thiserror` generates `Display` + `Error` impls via `#[derive(Error)]`
- `#[from]` lets `?` auto-convert a foreign error type into your enum variant
- `Box<dyn Error>` is the easiest multi-error escape hatch; use in binaries, not libraries

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `the ? operator can only be used in a function that returns Result` | Used `?` in `fn main()` returning `()` | Change to `fn main() -> Result<(), Box<dyn Error>>` |
| `the trait bound E: From<OtherError> is not satisfied` | `?` can't convert error types | Implement `From<OtherError> for E` or use `map_err()` |
| `cannot use the ? operator in a closure` | `?` inside a closure that doesn't return `Result` | Use `match` inside the closure, or return `Result` from the closure |
| `mismatched types: expected Result<T, E1>, found Result<T, E2>` | Two branches return different error types | Use `map_err` to unify, or define a combined error enum |
| unused `Result` that must be used | Called a fallible function and discarded the result | Bind to `_` (`let _ = f()?;`) or handle with `match`/`?` |

---

## Further Reading

- doc.rust-lang.org/book/ch09-00-error-handling — The Rust Book, Chapter 9
- doc.rust-lang.org/std/result — `Result<T, E>` API reference
- doc.rust-lang.org/std/error/trait.Error — `Error` trait
- docs.rs/thiserror — `thiserror` crate documentation
- docs.rs/anyhow — `anyhow` crate: ergonomic `Box<dyn Error>` for application code
- Episode 7: Real-World Rust — traits, generics, async/await, serde
