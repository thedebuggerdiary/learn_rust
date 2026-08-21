# Rust from Scratch

A YouTube video series by **The Debugger Diary** that teaches Rust from the ground up, targeting developers who already know at least one language and want to learn Rust quickly.

You will learn variables and ownership, functions and closures, structs and enums, collections, error handling, and a practical introduction to real-world Rust with traits, generics, and async. From there the series goes further: how Rust stacks up against C++, how to call into a C library and into Python from Rust (and back), the advanced tools reserved for library authors — lifetimes, smart pointers, `unsafe` — and a tour of the standard library modules the earlier episodes didn't reach.

---

## Who This Is For

- Python, Kotlin, Java, or C++ developers who want to add Rust to their toolkit
- Systems programmers curious about memory safety without garbage collection
- Backend developers who want to understand what makes Rust's ownership model and zero-cost abstractions special

No prior Rust knowledge needed. Basic programming experience in any language is enough to follow from Episode 1.

---

## Episodes

| # | Folder | Title |
|---|--------|-------|
| 1 | [ep01_setup_and_hello_world](ep01_setup_and_hello_world/) | Setup & Hello World |
| 2 | [ep02_variables_types_ownership](ep02_variables_types_ownership/) | Variables, Types & Ownership |
| 3 | [ep03_functions_and_closures](ep03_functions_and_closures/) | Functions & Closures |
| 4 | [ep04_structs_enums_pattern_matching](ep04_structs_enums_pattern_matching/) | Structs, Enums & Pattern Matching |
| 5 | [ep05_collections_and_iterators](ep05_collections_and_iterators/) | Collections & Iterators |
| 6 | [ep06_error_handling](ep06_error_handling/) | Error Handling with Result & Option |
| 7 | [ep07_real_world_rust](ep07_real_world_rust/) | Real-World Rust: Traits, Generics & Async |
| 8 | [ep08_rust_vs_cpp](ep08_rust_vs_cpp/) | Rust vs C++: A Systems Language Comparison |
| 9 | [ep09_rust_with_c_library](ep09_rust_with_c_library/) | Rust with a C Library: FFI and the C ABI |
| 10 | [ep10_rust_with_python](ep10_rust_with_python/) | Rust with Python: Extension Modules with PyO3 |
| 11 | [ep11_advanced_rust_topics](ep11_advanced_rust_topics/) | Advanced Rust: Lifetimes, Smart Pointers & Unsafe |
| 12 | [ep12_rust_standard_library](ep12_rust_standard_library/) | The Rust Standard Library: A Tour |

---

## How to Use This Repo

Each episode folder contains:

- **`slides.md`** — Marp Markdown presentation. Open in VS Code with the [Marp for VS Code](https://marketplace.visualstudio.com/items?itemName=marp-team.marp-vscode) extension for a live slide preview. Export to PDF/HTML for screen recording.
- **`notes.md`** — Complete reference document with full explanations, all source code, talking points, and further reading.
- **`code/`** — Runnable Rust source files for the episode.

---

## Setup

### Install Rust

Install `rustup`, the official Rust toolchain manager:

**Linux/macOS/WSL:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Windows:** Download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs).

Verify:
```bash
rustc --version
# rustc 1.x.x (...)
cargo --version
# cargo 1.x.x (...)
```

### Create a new project

Rust projects are managed with Cargo:

```bash
cargo new hello_world
cd hello_world
```

This creates a `src/main.rs` with a Hello World program and a `Cargo.toml` manifest.

### Run a Rust project

```bash
cargo run
# Compiling hello_world v0.1.0
# Hello, world!
```

Or build and run the binary separately:

```bash
cargo build --release
./target/release/hello_world
```

### C compiler (for Episode 9)

Rust's FFI episode links against a small C library, so you need a C toolchain:

- **Linux:** `sudo apt install build-essential` (or your distro's equivalent)
- **macOS:** `xcode-select --install`
- **Windows:** install the "Desktop development with C++" workload from the [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio) installer

Verify:
```bash
gcc --version
```

### Python and maturin (for Episode 10)

Episode 10 builds a PyO3 extension module, published to Python with [maturin](https://www.maturin.rs/):

```bash
python --version
# Python 3.8 or newer
pip install maturin
maturin --version
```

### Marp (for slides)

Install the **Marp for VS Code** extension, or use the CLI:

```bash
npm install -g @marp-team/marp-cli
marp ep01_setup_and_hello_world/slides.md --pdf
```

---

## See Also

- `VIDEO_SERIES_PLAN.md` — full episode breakdown with topics, demos, and duration estimates
