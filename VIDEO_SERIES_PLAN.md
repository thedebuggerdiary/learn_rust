# Rust from Scratch
**Channel:** The Debugger Diary

## Series Goal

This series teaches Rust from the ground up, targeting developers who already know at least one language (Python, Kotlin, Java, C++, or similar) and want to become productive in Rust quickly. You will learn the language core — ownership, types, functions, structs, enums, collections, and error handling — move into real-world patterns with traits, generics, and async/await, then go further: how Rust compares to C++ as a systems language, how to call into a C library and into Python from Rust (and back), the advanced tools reserved for library authors (lifetimes, smart pointers, `unsafe`), and a tour of the standard library modules the earlier episodes didn't reach. Each episode is standalone; you can watch them in order or jump to the topic you need.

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
| 8 | Rust vs C++ | Ownership vs. RAII, borrow checker vs. smart pointers, undefined behavior, zero-cost abstractions, Cargo vs. CMake/vcpkg, exceptions vs. `Result` | Same dangling-reference bug: rejected at compile time by Rust, compiles (and crashes) in C++ | 15–18 min |
| 9 | Rust with a C Library | `extern "C"`, `#[repr(C)]`, `unsafe`, `build.rs` + the `cc` crate, `CStr`/`CString`, `bindgen`, exposing Rust to C with `#[no_mangle]` and `cdylib` | Call a hand-written C math library from Rust, then export a Rust function back to C | 18–22 min |
| 10 | Rust with Python | `PyO3`, `#[pyfunction]`/`#[pymodule]`, `maturin`, `cdylib` for Python extensions, the GIL, comparison to C extensions (`ctypes`/`cffi`) | A PyO3 extension module exposing a fast Rust function, imported and called from Python | 18–22 min |
| 11 | Advanced Rust Topics | Explicit lifetime annotations on structs, `Box<T>`, `Rc<T>`/`Arc<T>`, `RefCell<T>`/`Mutex<T>`, `unsafe fn`, raw pointers, `macro_rules!` | Shared mutable tree built with `Rc<RefCell<T>>`, then ported to `Arc<Mutex<T>>` for threads | 20–24 min |
| 12 | The Rust Standard Library | `std::fs`, `std::io`, `std::env`, `std::time`, `std::process`, `Path`/`PathBuf`, `String` vs. `&str` internals | A file-stats CLI tool built entirely from `std` — no external crates | 15–18 min |

**Total series:** ~200–243 minutes across 12 episodes

---

## Prerequisites

### Knowledge
- Basic programming experience in any language (Python, Kotlin, Java, JavaScript, C++)
- Understanding of what a function, variable, and struct/class is
- For Episode 2: some awareness of stack vs. heap helps but is not required
- For Episode 7: familiarity with the concept of async/threading helps but is not required
- For Episode 8: prior exposure to C++ (classes, pointers, `new`/`delete`) helps but is not required
- For Episode 9: a working C compiler — required
- For Episode 10: Python 3.8+ installed — required
- For Episode 11: comfort with Episode 2's ownership/borrowing model is assumed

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

**C compiler** (for Episode 9)
- Linux: `gcc` or `clang` via your package manager
- macOS: Xcode Command Line Tools — `xcode-select --install`
- Windows: "Desktop development with C++" workload from the Visual Studio Build Tools installer
- Verify: `gcc --version` or `cl` (Windows, from a Developer Command Prompt)

**Python 3.8+ and maturin** (for Episode 10)
- Install Python from python.org or your package manager
- `pip install maturin` — builds and installs PyO3 extension modules
- Verify: `python --version` and `maturin --version`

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
├── ep07_real_world_rust/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       └── src/main.rs
├── ep08_rust_vs_cpp/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       ├── src/main.rs             ← the Rust side of the comparison
│       └── cpp/dangling.cpp        ← the C++ side of the comparison
├── ep09_rust_with_c_library/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       ├── build.rs                ← compiles clib/mathutils.c via the `cc` crate
│       ├── clib/mathutils.c
│       └── src/main.rs
├── ep10_rust_with_python/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       ├── pyproject.toml          ← maturin project config
│       └── src/lib.rs              ← the PyO3 extension module
├── ep11_advanced_rust_topics/
│   ├── slides.md
│   ├── notes.md
│   └── code/
│       ├── Cargo.toml
│       └── src/main.rs
└── ep12_rust_standard_library/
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
