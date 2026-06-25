---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Setup & Hello World
### Episode 1 — Rust from Scratch
**The Debugger Diary**

---

# Why Rust?

- **Memory safety** without a garbage collector
- **Zero-cost abstractions** — high-level code, C-speed binaries
- **No null, no data races** — caught at compile time, not runtime
- Loved by systems, WebAssembly, embedded, and backend developers
- Six years running: **#1 Most Loved Language** on Stack Overflow surveys

---

# What Rust Replaces

```c
// C — manual memory, undefined behavior possible
char *name = malloc(32);
strcpy(name, "hello");
free(name);
printf("%s\n", name);  // use-after-free: undefined behavior
```

```rust
// Rust — compiler prevents this entirely
let name = String::from("hello");
println!("{name}");
// name is automatically freed here — no free(), no leak, no crash
```

No GC pause. No segfault. No data race. The compiler enforces it.

---

# Step 1: Install Rust via rustup

**Linux / macOS / WSL:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Windows:** Download `rustup-init.exe` from [rustup.rs](https://rustup.rs) and run it.

Verify the install:
```bash
rustc --version
# rustc 1.78.0 (9b00956e5 2024-04-29)

cargo --version
# cargo 1.78.0 (54d8815d0 2024-03-26)
```

`rustup` also manages toolchain updates: `rustup update`

---

# Step 2: Create a Project with Cargo

```bash
cargo new hello_world
cd hello_world
```

Cargo creates:
```
hello_world/
├── Cargo.toml   ← manifest: name, version, dependencies
└── src/
    └── main.rs  ← your code starts here
```

```toml
# Cargo.toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2021"
```

---

# Hello World — Anatomy

```rust
fn main() {
    println!("Hello, World!");
}
```

| Piece | What it does |
|---|---|
| `fn` | Declares a function |
| `main` | Entry point — Rust starts here |
| `println!` | A **macro** (note the `!`) — expands at compile time |
| `"Hello, World!"` | A string literal (`&str`) |
| `;` | Statement terminator |

The `!` means macro, not function. Macros are checked at compile time.

---

# cargo run

```bash
cargo run
```

```
   Compiling hello_world v0.1.0 (.../hello_world)
    Finished dev [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/hello_world`
Hello, World!
```

Three modes:

| Command | Output | Use for |
|---|---|---|
| `cargo run` | `target/debug/` binary | Development |
| `cargo build` | Same, no run | CI / checking |
| `cargo build --release` | `target/release/` binary | Production |

---

# Formatting with `println!` and `format!`

```rust
fn main() {
    let name = "Debugger Diary";
    let version = 1;

    // {} — Display: human-readable
    println!("Hello, {}!", name);
    println!("Episode {}", version);

    // {:?} — Debug: inspect any type
    let nums = vec![1, 2, 3];
    println!("{:?}", nums);   // [1, 2, 3]
    println!("{:#?}", nums);  // pretty-printed

    // format! — build a String
    let greeting = format!("Hello, {}!", name);
    println!("{greeting}");   // Rust 1.58+ inline variable
}
```

---

# Command-Line Arguments

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: hello <name>");
        return;
    }

    let name = &args[1];
    println!("Hello, {name}!");
}
```

```bash
cargo run -- Alice
# Hello, Alice!
```

`args[0]` is the program name. User args start at `args[1]`.

---

# VS Code + rust-analyzer

1. Install **VS Code**
2. Install the **rust-analyzer** extension
3. Open your Cargo project folder: `code .`

You get:
- Inline type hints on every binding
- Real-time error highlighting (same errors as `cargo check`)
- Auto-complete for methods, fields, and traits
- **Run** button in the gutter of `main.rs`
- Hover docs for any function

`cargo check` (no binary output) — fastest way to verify the code compiles.

---

# Key Takeaways

- Install via `rustup` — manages the toolchain for you
- `cargo new` — one command to scaffold a complete project
- `fn main()` — entry point, no class wrapper needed
- `println!` — macro (the `!`), not a function
- `{}` for Display, `{:?}` for Debug, `{:#?}` for pretty Debug
- `cargo run` — compile + run in one step
- `cargo build --release` — optimised binary for production
- `rust-analyzer` in VS Code gives you a full IDE experience

---

# What's Next — Episode 2

**Variables, Types & Ownership**

- `let` vs `let mut` — immutable by default
- Scalar types: `i32`, `u64`, `f64`, `bool`, `char`
- Compound types: tuples and arrays
- **Ownership** — Rust's defining feature
- Move vs Copy semantics
- Borrowing with `&` and `&mut`
- `String` vs `&str`

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
