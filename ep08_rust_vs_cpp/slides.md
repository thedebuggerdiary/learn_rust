---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Rust vs C++: A Systems Language Comparison
### Episode 8 — Rust from Scratch
**The Debugger Diary**

---

# Two Systems Languages, Two Philosophies

- Both are **compiled, native-code, zero-cost-abstraction** languages — no garbage collector
- **C++:** trust the programmer — raw pointers, manual `new`/`delete`, safety is opt-in
- **Rust:** verify the programmer — compiler tracks ownership, rejects what it can't prove safe
- Rust still allows raw control — but only inside an explicit **`unsafe`** block
- Not "Rust is better" — **what does each compiler let you get away with, and when do you find out**

---

# Memory Management — Ownership vs. RAII

```cpp
// C++ — RAII
void use_resource() {
    std::unique_ptr<int> p = std::make_unique<int>(42);
    std::cout << *p << std::endl;
} // destructor runs here
```

```rust
// Rust — ownership
fn use_resource() {
    let p = Box::new(42);
    println!("{}", p);
} // p is dropped here
```

Same deterministic cleanup idea. C++ lets you also alias a raw pointer to the same memory — Rust's compiler tracks every reference, not just smart-pointer types.

---

# The Borrow Checker vs. Smart Pointers

| | C++ | Rust |
|---|---|---|
| Single ownership | `unique_ptr` (opt-in) | Default for every value |
| Shared ownership | `shared_ptr` (opt-in) | `Rc<T>` / `Arc<T>` (opt-in) |
| Enforcement | Convention + code review | Compiler, every reference |
| Escape hatch | Raw pointers, always available | `unsafe`, explicit and greppable |

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);              // error[E0502]: cannot borrow as mutable
println!("{first}");    //   because it is also borrowed as immutable
```

The Rust analogue of C++'s iterator-invalidation bug — caught at compile time.

---

# Undefined Behavior — The Core Divide

**UB** = the spec places no constraint on the outcome; the compiler may assume you never hit it.

| UB Source | Example |
|---|---|
| Use-after-free | Dereferencing after `delete` |
| Buffer overrun | `arr[size]` with no bounds check |
| Data race | Unsynchronized concurrent writes |
| Signed overflow | `INT_MAX + 1` |
| Dangling reference | Returning the address of a local |

**Safe Rust eliminates memory UB and data races by construction.**
`unsafe` Rust re-admits the same risks — but only inside a block you wrote the word in front of.

---

# The Demo — Dangling Reference in C++

```cpp
#include <iostream>

int* dangling_pointer() {
    int local = 42;
    return &local;  // address of a variable about to go out of scope
}

int main() {
    int* p = dangling_pointer();
    std::cout << "Value: " << *p << std::endl;  // undefined behavior
    return 0;
}
```

Compiles **cleanly** at default warning levels. `-Wall` adds a warning — not an error. The build succeeds either way.

---

# The Demo — Runtime Fate in C++

- Might print `42` — the memory hasn't been touched yet
- Might print garbage
- Might crash
- The answer can change between runs, optimization levels, or compilers

**This is exactly the kind of bug that ships to production** because it happened to work on the developer's machine.

---

# The Demo — Dangling Reference in Rust

```rust
fn dangling_reference() -> &i32 {
    let local = 42;
    &local
}
```

```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:29
  |
1 | fn dangling_reference() -> &i32 {
  |                             ^ expected named lifetime parameter
```

No lifetime fixes this — `local` doesn't live long enough. Forcing it surfaces a sharper error next.

---

# The Demo — No Valid Lifetime Exists

```
error[E0515]: cannot return value referencing local variable `local`
 --> src/main.rs:3:5
  |
3 |     &local
  |     ^^^^^^ returns a value referencing data owned by the current function
```

Rust doesn't just discourage this with a warning you can ignore — **it makes it a compile error, full stop.**

---

# The Demo — The Actual Fix

```rust
fn owned_value() -> i32 {
    let local = 42;
    local // returns an owned copy — no reference, no dangling possible
}

fn main() {
    let v = owned_value();
    println!("Value: {v}");

    let numbers = vec![1, 2, 3, 4, 5];
    println!("Sum: {}", numbers.iter().sum::<i32>());
}
```

Output:
```
Value: 42
Sum: 15
```

Return by value — the same fix works in C++ too. Rust just won't build until you do it.

---

# Zero-Cost Abstractions — Rough Parity

```cpp
// C++ — template, monomorphized at compile time
template <typename T>
T max_of(T a, T b) { return a > b ? a : b; }
```

```rust
// Rust — generic, also monomorphized at compile time
fn max_of<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

- Both compile to a **dedicated, fully inlined version per type** — no dynamic dispatch
- `rustc` and `clang` share **LLVM** as a backend
- Benchmarks land within noise of each other — the real difference is **what the compiler lets you ship**, not raw speed

---

# `Result<T, E>` vs. C++ Exceptions

```cpp
double divide(double a, double b) {
    if (b == 0.0) throw std::invalid_argument("cannot divide by zero");
    return a / b;
}
```

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { return Err("cannot divide by zero".to_string()); }
    Ok(a / b)
}
```

`throw` is invisible at the call site unless marked `noexcept`. `Result<f64, String>` is **part of the signature** — an unused `Result` is a compiler warning.

---

# Exceptions vs. `Result` — Compared

| | C++ Exceptions | Rust `Result<T, E>` |
|---|---|---|
| Visible in signature? | No (unless `noexcept`) | Yes |
| Cost when no error | Small but nonzero, hard to predict | None — just an enum |
| Ignoring the error | Compiles silently | Compiler warning |
| Propagation | Automatic stack unwinding | Explicit `?` per call |
| Unrecoverable bug | Uncaught exception → `terminate` | `panic!` → unwind/abort |

`panic!` is Rust's closer analogue to a **fatal, uncaught** C++ exception — both are for bugs, not expected failure.

---

# Tooling — Cargo vs. CMake/vcpkg

```bash
# Rust — one tool
cargo build      cargo test       cargo fmt
cargo run        cargo doc --open  cargo clippy
```

```bash
# C++ — assembled from several tools
cmake -B build -S .        # build system
vcpkg install fmt           # package manager
clang-format -i src/*.cpp    # formatter (separate)
clang-tidy src/*.cpp          # linter (separate)
```

Cargo is **build + test + deps + docs + format + lint** in one binary. C++ has no official build system or package manager — every team assembles its own.

---

# Move Semantics — Enforced vs. Opt-In

```cpp
// C++ — opt-in, moved-from is still legal to use
std::string a = "hello";
std::string b = std::move(a);
std::cout << a << std::endl;  // legal — "valid but unspecified"
```

```rust
// Rust — default, moved-from is a compile error to use
let a = String::from("hello");
let b = a;
println!("{a}");  // error[E0382]: borrow of moved value: `a`
```

```
error[E0382]: borrow of moved value: `a`
  |
2 |     let b = a;
  |             - value moved here
3 |     println!("{a}");
  |                ^ value borrowed here after move
```

---

# Move Semantics — Compared

| | C++ | Rust |
|---|---|---|
| When it happens | Opt-in via `std::move` | Default for non-`Copy` values |
| Source afterward | Valid but unspecified — legal to use | Compile error to use |
| Common bug | Reading a moved-from object | None — the compiler catches it |
| Explicit duplication | Copy constructor (often implicit) | `.clone()` — always explicit |

---

# When C++ Is Still the Right Choice

- **Existing codebases** — rewriting working code rarely pays for itself
- **Embedded / certification ecosystems** — decades of qualified toolchains and paperwork
- **Driver and OS work** — mature tooling and institutional expertise
- **Team reality** — a strong C++ team may ship safer code in the language they know

Rust removes a real category of bugs at compile time. That's not, on its own, a reason to rewrite every C++ project.

---

# Key Takeaways

- Ownership (Rust) enforces RAII's idea for **every** reference, not just opt-in smart pointers
- The borrow checker rejects iterator/reference invalidation at compile time — C++ compiles it clean
- Safe Rust eliminates memory UB and data races by construction; `unsafe` re-admits the same risks, explicitly
- The demo: C++ compiles the dangling pointer (warning at best); Rust hard-errors with `E0106`/`E0515`
- Both languages hit rough performance parity via LLVM and monomorphization
- `Result<T, E>` is part of the type signature; C++ exceptions are invisible unless `noexcept`
- Cargo is one tool for build/test/deps/docs/format/lint; C++ assembles several
- Rust moves are enforced — using a moved-from value is a compile error, not "unspecified"

---

# What's Next — Episode 9

**Rust with a C Library**

- `extern "C"` blocks and the C ABI
- `#[repr(C)]` for C-compatible struct layout
- Calling a hand-written C library from Rust with the `cc` crate and `build.rs`
- `CStr`/`CString` for string interop
- Exposing Rust functions to C with `#[no_mangle]` and a `cdylib`

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
