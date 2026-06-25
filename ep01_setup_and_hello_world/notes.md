# Episode 1 — Setup & Hello World

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Basic programming experience in any language

---

## Episode Overview

This is the starting point for the Rust from Scratch series. By the end of this episode you will have Rust installed, a working Hello World program running from the command line, and an understanding of what makes Rust worth learning. You will also see how to format output with `println!`, read command-line arguments, and set up VS Code for a productive Rust workflow.

---

## Section 1: Why Rust?

Rust is a systems programming language that gives you the performance of C with memory safety guaranteed at compile time — no garbage collector, no runtime, no null pointer exceptions, no data races.

**The problems Rust solves:**

- **Memory safety:** C and C++ programs are responsible for allocating and freeing memory manually. Use-after-free bugs, buffer overflows, and double-frees are common sources of crashes and security vulnerabilities. Rust's ownership system makes these impossible at compile time.
- **Null:** Most languages have a null value that can be stored in any reference type. Rust eliminates null from the type system — `Option<T>` is the explicit alternative.
- **Data races:** In multi-threaded C++ code, two threads can read and write the same memory simultaneously, producing unpredictable results. Rust's borrow checker prevents this at compile time.
- **Zero-cost abstractions:** Rust's high-level features (iterators, closures, generics) compile down to the same machine code a C programmer would write by hand. You don't pay for abstractions you don't use.

**Where Rust is used:**
- Operating systems and kernels (Linux kernel now accepts Rust drivers)
- WebAssembly — Rust compiles to compact, fast `.wasm` binaries
- Command-line tools — `ripgrep`, `bat`, `fd`, `exa` are all written in Rust
- Web backends — `axum`, `actix-web`, `warp`
- Game engines — `Bevy`
- Embedded systems — Rust runs on microcontrollers without an OS

**Stack Overflow Developer Survey:** Rust has been the most-admired programming language every year from 2016 through 2024.

---

## Section 2: Install Rust

Rust is installed through `rustup`, an official toolchain manager. It installs the compiler (`rustc`), the package manager and build tool (`cargo`), the standard library, and documentation.

### Linux / macOS / WSL

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The installer will ask which installation type you want. Choose **1 (default)**. It modifies your shell profile to add `~/.cargo/bin` to your `PATH`. Restart your terminal or run:

```bash
source "$HOME/.cargo/env"
```

### Windows

Download `rustup-init.exe` from [rustup.rs](https://rustup.rs) and run it. It installs into `%USERPROFILE%\.cargo\bin`. Restart your terminal after installation.

**Note for Windows:** Rust on Windows requires the MSVC C++ build tools. If you don't have Visual Studio, the installer will prompt you to install the "Build Tools for Visual Studio" — a free download from Microsoft.

### Verify the install

```bash
rustc --version
# rustc 1.78.0 (9b00956e5 2024-04-29)

cargo --version
# cargo 1.78.0 (54d8815d0 2024-03-26)
```

### Update the toolchain

```bash
rustup update
```

Run this periodically — Rust releases a new stable version every six weeks.

### What got installed

- `rustc` — the Rust compiler
- `cargo` — build tool and package manager (you'll use this almost exclusively)
- `rustup` — the toolchain manager itself
- `rustdoc` — documentation generator
- `clippy` — the official linter (`cargo clippy`)
- `rustfmt` — the official formatter (`cargo fmt`)

---

## Section 3: Create a Project with Cargo

Cargo is the official Rust build tool and package manager. Every Rust project you write should be a Cargo project.

```bash
cargo new hello_world
cd hello_world
```

This creates:

```
hello_world/
├── .git/           ← Cargo initializes a git repo automatically
├── .gitignore      ← ignores target/ (the build output directory)
├── Cargo.toml      ← the project manifest
└── src/
    └── main.rs     ← your entry point
```

The generated `Cargo.toml`:

```toml
[package]
name = "hello_world"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `name` — the crate name; becomes the binary name
- `version` — semantic version
- `edition` — the Rust edition (2021 is current; editions are backwards-compatible)
- `[dependencies]` — third-party crates go here (we'll add some in later episodes)

The generated `src/main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

Cargo gives you a working program before you've written a single line.

---

## Section 4: Anatomy of fn main() and println!

### fn main()

```rust
fn main() {
    println!("Hello, World!");
}
```

**`fn`** is the keyword for declaring a function. **`main`** is the name of the program's entry point — the operating system calls `main` when your binary starts. Parentheses `()` hold parameters (none here). The body is enclosed in `{ }`.

Unlike C, there is no `int main()` return type. Rust's `main` returns `()` (the unit type, analogous to `void`) by default. You can change it to `fn main() -> Result<(), Box<dyn Error>>` to propagate errors from main, which we'll cover in Episode 6.

### println!

`println!` is a **macro**, not a function. The `!` is how you tell them apart. Macros in Rust are compile-time code transformations — `println!` expands into code that formats the string and writes it to stdout. You cannot pass `println!` as a function pointer, but you can call it with a variable number of arguments, which regular functions in Rust cannot do.

`println!` always appends a newline. For output without a newline, use `print!`.

---

## Section 5: Compile vs Run

### cargo run

```bash
cargo run
```

Compiles your project (if anything changed) and immediately runs the resulting binary. Output goes to the terminal. This is what you'll use during development.

### cargo build

```bash
cargo build
```

Compiles but does not run. Produces a binary at `target/debug/<name>`. Use this when you want to distribute the binary or run it manually.

### cargo build --release

```bash
cargo build --release
```

Compiles with full optimizations. Produces a binary at `target/release/<name>`. Takes longer to compile but the binary runs significantly faster. Use this for any binary you ship to users.

### cargo check

```bash
cargo check
```

Type-checks and borrow-checks your code without producing a binary. This is the fastest way to verify that your code compiles — you'll use it constantly when editing. `rust-analyzer` runs `cargo check` in the background automatically.

---

## Section 6: Formatting with println! and format!

Rust's formatting system uses `{}` as a placeholder, similar to Python's f-strings or Kotlin's string templates.

```rust
fn main() {
    let name = "Debugger Diary";
    let episode = 1;

    // {} — calls the Display trait: human-readable output
    println!("Series: {}", name);
    println!("Episode: {}", episode);

    // Named placeholders (Rust 1.58+)
    println!("Hello, {name}!");

    // Multiple arguments
    println!("{} — Episode {}", name, episode);

    // {:?} — calls the Debug trait: machine-readable representation
    let scores = vec![10, 20, 30];
    println!("{:?}", scores);   // [10, 20, 30]

    // {:#?} — pretty Debug: indented, multi-line
    println!("{:#?}", scores);
    // [
    //     10,
    //     20,
    //     30,
    // ]

    // format! — same syntax as println! but returns a String
    let greeting = format!("Hello, {}!", name);
    println!("{greeting}");
}
```

**Display vs Debug:**
- `{}` uses the `Display` trait — meant for end-user output. You must implement `Display` manually for your own types, or use `#[derive(Debug)]`.
- `{:?}` uses the `Debug` trait — meant for developer inspection. You can derive it automatically with `#[derive(Debug)]` on any struct or enum.

---

## Section 7: Command-Line Arguments

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    println!("Total arguments: {}", args.len());

    if args.len() < 2 {
        println!("Usage: {} <name>", args[0]);
        return;
    }

    let name = &args[1];
    println!("Hello, {name}!");
}
```

Run with arguments by passing them after `--` in `cargo run`:

```bash
cargo run -- Alice
# Total arguments: 2
# Hello, Alice!

cargo run
# Total arguments: 1
# Usage: hello_world <name>
```

**Key points:**
- `env::args()` returns an iterator over the arguments. `.collect()` gathers them into a `Vec<String>`.
- `args[0]` is always the path to the binary itself.
- User-provided arguments start at `args[1]`.
- `&args[1]` is a reference to the string — we borrow it rather than moving it out of the vector (more on this in Episode 2).

---

## Section 8: VS Code + rust-analyzer

`rust-analyzer` is the official Rust language server. It gives you a full IDE experience inside VS Code.

**Setup:**
1. Install [VS Code](https://code.visualstudio.com)
2. Open the Extensions panel (Ctrl+Shift+X)
3. Search for **rust-analyzer** and install it
4. Open your Cargo project: `code .` from the project root

**What you get:**
- Inline type annotations on every `let` binding
- Real-time errors and warnings (same diagnostics as `cargo check`)
- Auto-complete for methods, fields, macros, and crate items
- Hover documentation for any identifier
- Go-to-definition across your code and into the standard library
- Automatic import suggestions
- **Run** and **Debug** buttons in the gutter above `fn main()`

**Recommended settings (`settings.json`):**
```json
{
    "rust-analyzer.checkOnSave.command": "clippy",
    "editor.formatOnSave": true
}
```

This runs the linter (`clippy`) on every save instead of just `cargo check`.

---

## Key Takeaways

- Install Rust with `rustup` — one command handles the compiler, Cargo, and tools
- `cargo new` scaffolds a complete project with a manifest and entry point
- `fn main()` is the entry point — no class wrapper, no boilerplate
- `println!` is a macro (note the `!`) — format with `{}` (Display) or `{:?}` (Debug)
- `format!` builds a `String` instead of printing
- `cargo run` compiles and runs; `cargo build --release` for production binaries
- `cargo check` is the fastest way to verify code compiles (no binary)
- `rust-analyzer` gives you inline types, real-time errors, and autocomplete

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `rustc: command not found` | Rust not on PATH | Re-open terminal, or run `source "$HOME/.cargo/env"` |
| `error[E0277]: ... doesn't implement Display` | Used `{}` with a type that hasn't implemented Display | Switch to `{:?}` or add `#[derive(Debug)]` to your type |
| `error: package ... not found in workspace` | Running `cargo run` outside the project directory | `cd` into the directory containing `Cargo.toml` first |
| `linker cc not found` (Linux) | C linker missing | Install `build-essential` (Debian/Ubuntu) or `gcc` |
| `error LNK1181` (Windows) | MSVC build tools missing | Install "Build Tools for Visual Studio" from Microsoft |
| `warning: unused variable` | Variable declared but never read | Prefix with `_`: `let _name = ...` |

---

## Further Reading

- doc.rust-lang.org/book — The Rust Programming Language ("the Book") — free online
- doc.rust-lang.org/std — standard library documentation
- play.rust-lang.org — browser-based Rust REPL for quick experiments
- doc.rust-lang.org/cargo — The Cargo Book — full Cargo reference
- Episode 2: Variables, Types & Ownership — `let`/`mut`, scalar types, and the ownership model
