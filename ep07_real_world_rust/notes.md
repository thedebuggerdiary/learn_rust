# Episode 7 — Real-World Rust: Traits, Generics & Async

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–6 (all prior episodes)

---

## Episode Overview

This episode bridges the language fundamentals from earlier episodes with the patterns you encounter in real Rust projects. Traits and generics let you write code that is both type-safe and reusable. Async/await (powered by Tokio) enables high-concurrency programs without threads. `serde` makes working with JSON (and many other data formats) nearly effortless. The demo wires all three together: a program that defines a generic trait, uses async functions, and deserialises JSON with `serde_json`.

---

## Section 1: What Traits Are and Why Rust Uses Them Instead of Inheritance

Most object-oriented languages share behaviour through class inheritance. Rust has no inheritance. Instead, shared behaviour is defined through traits.

A trait is a set of method signatures (and optional default implementations) that any type can choose to implement. Two unrelated types can implement the same trait — they do not need to share a common base class.

This gives you:
- **Polymorphism** without the fragile base class problem
- **Multiple "interfaces"** — a type can implement as many traits as needed
- **Blanket implementations** — implement a trait for all types that satisfy some constraint

```rust
trait Area {
    fn area(&self) -> f64;
}

// Circle and Rectangle are unrelated structs — no shared base class needed
struct Circle    { radius: f64 }
struct Rectangle { width: f64, height: f64 }

impl Area for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
}

impl Area for Rectangle {
    fn area(&self) -> f64 { self.width * self.height }
}
```

---

## Section 2: Defining and Implementing a Trait

```rust
trait Describable {
    fn describe(&self) -> String;
}
```

Implement it for any type:

```rust
struct Article {
    title:  String,
    author: String,
}

impl Describable for Article {
    fn describe(&self) -> String {
        format!("Article: '{}' by {}", self.title, self.author)
    }
}

struct User {
    name:  String,
    email: String,
}

impl Describable for User {
    fn describe(&self) -> String {
        format!("User: {} <{}>", self.name, self.email)
    }
}
```

Call trait methods the same way you call any method:

```rust
let a = Article { title: "Rust Traits".into(), author: "Alice".into() };
println!("{}", a.describe());
```

---

## Section 3: Default Method Implementations

A trait can provide default implementations. Types that implement the trait inherit them for free and can override if needed:

```rust
trait Summary {
    fn title(&self)  -> &str;   // required — no default
    fn author(&self) -> &str;   // required — no default

    // optional — default uses required methods
    fn headline(&self) -> String {
        format!("{} — by {}", self.title(), self.author())
    }

    fn blurb(&self) -> String {
        format!("Read '{}' today!", self.title())
    }
}
```

A type implementing `Summary` must provide `title` and `author`, and automatically gets `headline` and `blurb` unless it overrides them.

---

## Section 4: Generics in Functions and Structs

Generics let you write a single function or type that works for many types:

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest { largest = item; }
    }
    largest
}

let numbers = vec![34, 50, 25, 100, 65];
let chars   = vec!['y', 'm', 'a', 'q'];
println!("{}", largest(&numbers));  // 100
println!("{}", largest(&chars));    // y
```

Generic structs:

```rust
struct Pair<T> {
    first:  T,
    second: T,
}

impl<T: std::fmt::Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.first >= self.second {
            println!("First is larger: {}", self.first);
        } else {
            println!("Second is larger: {}", self.second);
        }
    }
}
```

The compiler monomorphises generics at compile time — there is no runtime overhead. A call to `largest(&[i32])` generates code specialised for `i32`.

---

## Section 5: Trait Bounds — Inline and `where`

Trait bounds constrain which types are allowed for a generic parameter:

```rust
// Inline — readable for one or two bounds
fn print_twice<T: std::fmt::Display>(item: &T) {
    println!("{} {}", item, item);
}

// where clause — cleaner when bounds are long or multiple
fn compare_and_print<T, U>(t: T, u: U)
where
    T: std::fmt::Display + Clone,
    U: std::fmt::Debug,
{
    println!("t={}, u={:?}", t.clone(), u);
}

// impl Trait shorthand — in argument position
fn summarise(item: &impl Summary) {
    println!("{}", item.headline());
}

// impl Trait in return position — returns some type that implements Summary
fn make_summary() -> impl Summary {
    Article { title: "News".into(), author: "Reporter".into() }
}
```

---

## Section 6: Standard Library Traits Worth Knowing

These traits appear constantly in Rust code:

| Trait | Where to implement | What it enables |
|---|---|---|
| `Display` | `impl fmt::Display for T` | `println!("{}", t)` |
| `Debug` | `#[derive(Debug)]` | `println!("{:?}", t)` |
| `Clone` | `#[derive(Clone)]` or manual | `.clone()` |
| `Copy` | `#[derive(Copy, Clone)]` (stack-only) | Implicit copy, no move |
| `From<U>` | `impl From<U> for T` | `T::from(u)`, enables `?` conversion |
| `Into<T>` | Free when `From` is impl'd | `u.into()` |
| `Iterator` | `impl Iterator for T { type Item=...; fn next(...) }` | All iterator adaptors |
| `Default` | `#[derive(Default)]` | `T::default()` zero/empty value |
| `PartialEq` | `#[derive(PartialEq)]` | `==` and `!=` |
| `PartialOrd` | `#[derive(PartialOrd)]` | `<`, `>`, `<=`, `>=` |
| `Hash` | `#[derive(Hash)]` | Use as `HashMap` key |

---

## Section 7: Async in Rust — How It Works

Rust's async system is built on **Futures**. A `Future<Output = T>` is a value representing a computation that will eventually produce a `T`.

```rust
// This function returns impl Future<Output = String>
async fn fetch() -> String {
    "data".to_string()
}
```

`.await` suspends the current task until the future is ready, giving up the thread so other work can proceed:

```rust
let result = fetch().await;
```

**Key properties:**
- Async is **zero-cost** — if you never `.await`, no overhead
- Futures are **lazy** — they do nothing until polled
- There is **no runtime in std** — you must bring one (Tokio, async-std, smol)

This is different from Go (goroutines built in), JavaScript (event loop in V8), or Java (virtual threads in the JVM). Rust gives you full control over the runtime.

---

## Section 8: Tokio — The Async Runtime

Tokio is the most widely used async runtime for Rust. It provides:
- A multi-threaded work-stealing scheduler
- Async I/O (files, TCP, UDP)
- Timers and delays
- Channels for task communication
- Synchronisation primitives

Add to `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

`#[tokio::main]` is a proc-macro that rewrites `async fn main` into a normal `main` that starts the Tokio executor:

```rust
#[tokio::main]
async fn main() {
    println!("running in tokio!");
}
```

For tests: `#[tokio::test]` does the same for async test functions.

---

## Section 9: Writing Async Functions and Using `.await`

```rust
async fn compute(n: u32) -> u32 {
    // In real code: tokio::time::sleep, reqwest, sqlx queries, etc.
    n * n
}

#[tokio::main]
async fn main() {
    let result = compute(5).await;
    println!("5² = {}", result);

    // Sequential awaits — each waits for the previous to complete
    let a = compute(3).await;
    let b = compute(4).await;
    println!("a={}, b={}", a, b);
}
```

Sequential `.await` calls run one after another. To run concurrently, use `tokio::join!` or `tokio::spawn`.

---

## Section 10: `tokio::join!` for Concurrent Tasks

`tokio::join!` runs multiple futures concurrently on the same task and waits for all to complete:

```rust
#[tokio::main]
async fn main() {
    let (a, b, c) = tokio::join!(
        compute(10),
        compute(20),
        compute(30),
    );
    println!("{} {} {}", a, b, c);  // 100 400 900
}
```

For tasks that should run on separate threads (true parallelism):

```rust
let handle = tokio::spawn(async {
    compute(42).await
});
let result = handle.await.unwrap();
```

`tokio::spawn` returns a `JoinHandle` — `.await` on it gets the task's result.

---

## Section 11: serde — Serialise and Deserialise

`serde` is a framework, not a format. It provides `Serialize` and `Deserialize` traits. Format crates (`serde_json`, `serde_yaml`, `bincode`, etc.) use these traits to encode/decode data.

```toml
[dependencies]
serde      = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
struct Article {
    id:     u32,
    title:  String,
    author: String,
    tags:   Vec<String>,
}
```

The `derive` feature flag on `serde` is required for `#[derive(Serialize, Deserialize)]`.

---

## Section 12: `serde_json` — from_str, to_string, Value

**Deserialise from a JSON string:**

```rust
let json = r#"{"id": 1, "title": "Ownership", "author": "Alice", "tags": ["rust"]}"#;
let article: Article = serde_json::from_str(json)?;
println!("{:?}", article);
```

**Serialise to a JSON string:**

```rust
let json_string = serde_json::to_string(&article)?;
println!("{}", json_string);

// Pretty-printed
let pretty = serde_json::to_string_pretty(&article)?;
println!("{}", pretty);
```

**Untyped access via `Value`:**

```rust
use serde_json::Value;
let v: Value = serde_json::from_str(json)?;
println!("{}", v["title"]);  // "Ownership"
```

---

## Section 13: Full Demo Walkthrough

The `code/src/main.rs` for this episode ties everything together:

1. **`Describable` trait** with a default `describe_verbose` method
2. **`Article` and `User` structs** that implement `Describable`
3. **`print_all<T: Describable>`** — a generic function that works on any slice of `Describable`
4. **`serde::Deserialize` on `Article`** — so JSON can be parsed into it
5. **`async fn parse_articles`** — parses a JSON string into `Vec<Article>`
6. **`#[tokio::main] async fn main`** — drives everything with a hard-coded JSON string

The JSON parsing is done offline (no HTTP calls) so the demo compiles and runs without network access.

---

## Section 14: Where to Go Next

After this series, explore these directions:

**Web APIs:**
- `axum` — ergonomic, modular web framework built on Tokio. Start here.
- `actix-web` — high-performance alternative with actor-based architecture.

**CLI tools:**
- `clap` — declarative argument parsing; derive macros make it concise.

**Databases:**
- `sqlx` — async SQL with compile-time query checking.
- `diesel` — synchronous ORM with a strong migration system.

**Embedded / no_std:**
- `embassy` — async embedded Rust; runs on microcontrollers.
- `no_std` crates — Rust without the standard library for resource-constrained targets.

**WebAssembly:**
- `wasm-bindgen` — call JavaScript from Rust and vice versa.
- `leptos` or `Yew` — front-end web frameworks in Rust.

---

## Further Reading

- doc.rust-lang.org/book — The Rust Book (chapters 10, 17, 20)
- doc.rust-lang.org/std/trait — full standard trait index
- tokio.rs — Tokio documentation and tutorials
- serde.rs — serde documentation
- docs.rs/axum — Axum web framework
- docs.rs/clap — CLI argument parsing
- blessed.rs — community-curated list of recommended crates by category
- github.com/rust-lang/rustlings — hands-on exercises for all topics in this series
- Episode 8: Rust vs C++ — ownership vs. RAII, borrow checker vs. smart pointers, undefined behavior, and how the tooling compares
