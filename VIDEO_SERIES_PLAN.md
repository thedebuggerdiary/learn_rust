# Rust from Scratch
**Channel:** The Debugger Diary

## Series Goal

This series teaches Rust from the ground up, targeting developers who already know at least one language (Python, Kotlin, Java, C++, or similar) and want to become productive in Rust quickly. You will learn the language core — ownership, types, functions, structs, enums, collections, and error handling — and finish with practical real-world patterns: traits, generics, and async/await with Tokio. Each episode is standalone; you can watch them in order or jump to the topic you need.

---

## Episode Plan

| # | Title | Key Topics | Demo | Duration Est. |
|---|-------|-----------|------|--------------|
| 1 | Setup & Hello World | Install Rust via `rustup`, Cargo, `fn main`, `println!`, macros, running with `cargo run` | Hello World CLI program | 12–15 min |
| 2 | Variables, Types & Ownership | `let`/`mut`, scalar & compound types, ownership rules, move vs. copy, borrowing, references `&`/`&mut`, slices | Owned string transformer | 18–22 min |
| 3 | Functions & Closures | `fn`, parameters, return types, expressions vs. statements, closures `\|x\|`, `Fn`/`FnMut`/`FnOnce`, higher-order functions | Custom filter/transform pipeline | 15–18 min |
| 4 | Structs, Enums & Pattern Matching | `struct`, `impl`, methods, `enum`, `Option<T>`, `match`, `if let`, `while let`, destructuring | Shape hierarchy with pattern matching | 18–22 min |
| 5 | Collections & Iterators | `Vec<T>`, `HashMap<K,V>`, `HashSet<T>`, iterator adaptors (`map`, `filter`, `flat_map`, `fold`), `collect`, chaining | Employee dataset query pipeline | 15–18 min |
| 6 | Error Handling | `Result<T, E>`, `?` operator, `panic!`, `unwrap`/`expect`, custom error types, `thiserror` crate | Robust file parser with error propagation | 18–22 min |
| 7 | Real-World Rust | Traits, generics, trait bounds, `async`/`await`, `tokio::main`, `reqwest`, `serde` for JSON, Cargo workspaces | Async HTTP fetcher with JSON deserialization | 18–22 min |

**Total series:** ~114–139 minutes across 7 episodes

---

## Prerequisites

### Knowledge
- Basic programming experience in any language (Python, Kotlin, Java, JavaScript, C++)
- Understanding of what a function, variable, and struct/class is
- For Episode 2: some awareness of stack vs. heap helps but is not required
- For Episode 7: familiarity with the concept of async/threading helps but is not required

### Tools to Install

**Rust toolchain (rustup)**
- Linux/macOS/WSL: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Windows: download `rustup-init.exe` from rustup.rs
- Verify: `rustc --version` and `cargo --version`

**VS Code (recommended)**
- Install the `rust-analyzer` extension
- Gives you IntelliSense, inline type hints, real-time error highlighting, and debugger integration

**Cargo** (bundled with rustup)
- Package manager + build tool for Rust
- Verify: `cargo --version`

**Marp** (for slides)
- VS Code extension: "Marp for VS Code"
- Or CLI: `npm install -g @marp-team/marp-cli`

---

## Repository Structure

```
learn_rust/
├── VIDEO_SERIES_PLAN.md          ← You are here
├── README.md
├── ep01_setup_and_hello_world/
│   ├── slides.md                 ← Marp presentation
│   ├── notes.md                  ← Full reference + source code
│   └── code/
│       └── src/main.rs
├── ep02_variables_types_ownership/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       └── src/main.rs
├── ep03_functions_and_closures/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       └── src/main.rs
├── ep04_structs_enums_pattern_matching/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       └── src/main.rs
├── ep05_collections_and_iterators/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       └── src/main.rs
├── ep06_error_handling/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       └── src/main.rs
└── ep07_real_world_rust/
    ├── slides.md
    ├── notes.md
    └── code/
        ├── Cargo.toml
        └── src/main.rs
```

---

## How to Use This Repo

- **Slides** (`slides.md`): Open in VS Code with the Marp extension for a live preview. Export to PDF or HTML for recording.
- **Notes** (`notes.md`): Full script/reference. Read before recording. Contains all source code, explanations, and talking points.
- **Code** (`code/`): Runnable Rust projects for each episode. Run with `cargo run` from the `code/` directory, or open the folder in VS Code with `rust-analyzer` active.
