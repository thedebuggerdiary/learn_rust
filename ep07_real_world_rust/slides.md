---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Real-World Rust: Traits, Generics & Async
### Episode 7 — Rust from Scratch
**The Debugger Diary**

---

# Traits — Shared Behaviour

A trait defines a set of methods any type can implement. Think of it as a contract.

```rust
trait Greet {
    fn greet(&self) -> String;

    // Default implementation — overridable
    fn greet_loudly(&self) -> String {
        self.greet().to_uppercase()
    }
}

struct Person { name: String }
struct Robot  { id:   u32 }

impl Greet for Person {
    fn greet(&self) -> String { format!("Hi, I'm {}!", self.name) }
}

impl Greet for Robot {
    fn greet(&self) -> String { format!("UNIT-{} online.", self.id) }
}
```

---

# Implementing Traits

```rust
let p = Person { name: "Alice".to_string() };
let r = Robot  { id: 42 };

println!("{}", p.greet());         // Hi, I'm Alice!
println!("{}", r.greet());         // UNIT-42 online.
println!("{}", p.greet_loudly());  // HI, I'M ALICE!
println!("{}", r.greet_loudly());  // UNIT-42 ONLINE.
```

`greet_loudly` is inherited from the trait's default.
`Robot` could override it if needed — just add the method to `impl Greet for Robot`.

---

# Default Trait Methods

```rust
trait Summary {
    fn title(&self) -> &str;
    fn author(&self) -> &str;

    // Default uses the required methods above
    fn headline(&self) -> String {
        format!("{} by {}", self.title(), self.author())
    }
}
```

Required methods (`title`, `author`) must be implemented.
Default methods (`headline`) are optional to override.

This lets you define a rich trait with only a minimal implementation surface.

---

# Generics — Write Once, Use for Any Type

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest { largest = item; }
    }
    largest
}

println!("{}", largest(&[34, 50, 25, 100, 65]));  // 100
println!("{}", largest(&["mango", "apple", "pear"]));  // pear
```

`T: PartialOrd` is a **trait bound** — `T` can be any type that supports `>`.

Generic structs work the same way:

```rust
struct Stack<T> {
    items: Vec<T>,
}
```

---

# Trait Bounds

Constrain what types `T` can be:

```rust
// Inline syntax
fn print_item<T: std::fmt::Display>(item: T) {
    println!("{}", item);
}

// where clause — cleaner for multiple bounds
fn compare_and_print<T>(a: T, b: T)
where
    T: PartialOrd + std::fmt::Display,
{
    if a > b { println!("{} > {}", a, b); }
    else      { println!("{} <= {}", a, b); }
}

// impl Trait — shorthand in argument position
fn double_display(item: &impl std::fmt::Display) {
    println!("{} {}", item, item);
}
```

---

# Standard Library Traits Worth Knowing

| Trait | What it enables |
|---|---|
| `Display` | `println!("{}", val)` |
| `Debug` | `println!("{:?}", val)` |
| `Clone` | `.clone()` |
| `Copy` | Implicit copy on assign (stack-only) |
| `From<T>` / `Into<T>` | Type conversions, used by `?` |
| `Iterator` | `for` loops, all iterator adaptors |
| `Default` | `T::default()` zero value |
| `PartialEq` / `Eq` | `==` and `!=` |
| `PartialOrd` / `Ord` | `<`, `>`, `.sort()` |

---

# Async in Rust — Cooperative Concurrency

Rust's async model is based on `Future`s — a value that represents a computation that may not have completed yet.

```rust
async fn fetch_data() -> String {
    // ... does async work ...
    "result".to_string()
}
```

`async fn` returns `impl Future<Output = T>`.
`.await` suspends the current task until the future completes.

**Key difference from other languages:** Rust's standard library ships no async runtime. You bring your own. The most popular choice is **Tokio**.

---

# Tokio — The Async Runtime

Add to `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

`#[tokio::main]` transforms `async fn main` into a normal `main` that starts the Tokio reactor:

```rust
#[tokio::main]
async fn main() {
    let result = fetch_data().await;
    println!("{}", result);
}
```

---

# `async fn` and `.await`

```rust
async fn greet_after_delay(name: &str) -> String {
    // tokio::time::sleep(Duration::from_millis(100)).await;
    format!("Hello, {}!", name)
}

#[tokio::main]
async fn main() {
    let msg = greet_after_delay("Alice").await;
    println!("{}", msg);

    // Run two tasks concurrently
    let (a, b) = tokio::join!(
        greet_after_delay("Alice"),
        greet_after_delay("Bob"),
    );
    println!("{}\n{}", a, b);
}
```

`tokio::join!` runs futures concurrently and waits for all to complete.

---

# serde — Serialise and Deserialise

`serde` is Rust's de-facto serialisation framework. Add to `Cargo.toml`:

```toml
[dependencies]
serde      = { version = "1", features = ["derive"] }
serde_json = "1"
```

Derive the traits on your types:

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Article {
    id:    u32,
    title: String,
    tags:  Vec<String>,
}
```

---

# Parsing JSON with `serde_json`

```rust
use serde_json;

let json = r#"[
    {"id": 1, "title": "Rust Ownership", "tags": ["rust", "memory"]},
    {"id": 2, "title": "Async Deep Dive", "tags": ["rust", "async"]}
]"#;

let articles: Vec<Article> = serde_json::from_str(json).unwrap();

for a in &articles {
    println!("[{}] {} ({:?})", a.id, a.title, a.tags);
}

// Serialise back to JSON
// (requires #[derive(Serialize)] too)
```

---

# Where to Go from Here

| Goal | Crate / tool |
|---|---|
| Web API server | `axum` or `actix-web` |
| CLI tool | `clap` |
| Database (async) | `sqlx` |
| HTTP client | `reqwest` |
| Serialisation | `serde` + `serde_json` / `serde_yaml` |
| Error handling | `thiserror` (libraries), `anyhow` (binaries) |
| Embedded / no_std | `embassy` |
| WebAssembly | `wasm-bindgen` |

Resources: **The Rust Book** (doc.rust-lang.org/book), **Rustlings** (github.com/rust-lang/rustlings), **blessed.rs** for recommended crates.

---

# Key Takeaways

- **Traits** define shared behaviour — like interfaces, but more powerful
- **Generics** + trait bounds: write once, use for any compatible type
- **async/await** is zero-cost cooperative concurrency — bring your own runtime (Tokio)
- **serde** makes JSON (and many other formats) trivial
- Rust's type system, ownership, and traits work together to make safe, fast code the default

---

# What's Next — Episode 8

**Rust vs C++**

- Ownership vs. RAII — who frees the memory, and when
- The borrow checker vs. `unique_ptr`/`shared_ptr` discipline
- Undefined behavior in C++ vs. a compile error in Rust
- Zero-cost abstractions in both languages — where the performance parity actually holds
- Tooling: Cargo vs. CMake/vcpkg, `Result` vs. exceptions

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
