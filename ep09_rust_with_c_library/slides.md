---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Rust with a C Library: FFI and the C ABI
### Episode 9 — Rust from Scratch
**The Debugger Diary**

---

# Why FFI Exists

**FFI** — Foreign Function Interface — calling code written in another language.

Decades of infrastructure is C, or exposes a C interface:

- **OpenSSL** — cryptography and TLS
- **SQLite** — embedded databases
- **zlib** — compression
- **libc** / **Win32** / **POSIX** — the operating system itself

Rewriting battle-tested C libraries is effort and a security liability. FFI lets Rust **reuse** them instead.

---

# The C ABI — A Lingua Franca

An **ABI** is the compiled-code contract: argument passing, return values, struct layout, symbol names.

The **C ABI** won as the universal standard because:

- **No name mangling** — a C function `add` compiles to the symbol `add`, findable by any compiler, any language
- **Fixed calling convention** — every compiler on a platform agrees on how arguments move

**Rust has no stable ABI of its own.** Struct layout and calling convention can change between compiler versions — that's *why* Rust borrows C's stable ABI for interop.

---

# `extern "C"` Blocks

```rust
extern "C" {
    fn add(a: c_int, b: c_int) -> c_int;
    fn average(values: *const c_double, len: usize) -> c_double;
}
```

`extern "C"` — these functions exist elsewhere, follow the C calling convention, symbols aren't mangled.

**No body — a declaration, not a definition.**

Everything inside is a **promise to the compiler**. Rust cannot see the C source or verify the signature matches. A wrong promise means silent corruption, not a compile error.

---

# Why FFI Calls Need `unsafe`

Rust's guarantees — no data races, no dangling references, no aliased mutation — come from the borrow checker analyzing **Rust** code.

C code participates in **none** of that analysis.

```rust
pub fn safe_add(a: i32, b: i32) -> i32 {
    unsafe { add(a, b) }
}
```

`unsafe` is not "turn off checks" — it's you **certifying by hand** that this call upholds Rust's invariants. Getting it wrong is undefined behavior, not a clean panic.

---

# `build.rs` and the `cc` Crate

Cargo runs `build.rs` **before** compiling the rest of the crate.

```rust
fn main() {
    cc::Build::new()
        .file("clib/mathutils.c")
        .compile("mathutils");
}
```

- `cc::Build::new()` — wraps the system C compiler (gcc/clang/`cl.exe`)
- `.file(...)` — add a C source file (repeatable)
- `.compile("mathutils")` — compiles + emits the link directives Cargo needs

```toml
[build-dependencies]
cc = "1"
```

---

# Primitive Type Mapping

| C type | Rust FFI type | Native equivalent |
|---|---|---|
| `int` | `c_int` | `i32` |
| `unsigned int` | `c_uint` | `u32` |
| `double` | `c_double` | `f64` |
| `float` | `c_float` | `f32` |
| `char` | `c_char` | `i8`/`u8` (platform-dependent) |
| `size_t` | `usize` | `usize` |
| `void *` | `*mut c_void` | raw pointer |

Types come from `std::os::raw` — guaranteed to match the C type's width on the current platform.

---

# Raw Pointers Crossing the Boundary

```rust
extern "C" {
    fn average(values: *const c_double, len: usize) -> c_double;
}

pub fn safe_average(values: &[f64]) -> f64 {
    unsafe { average(values.as_ptr(), values.len()) }
}
```

`*const T` / `*mut T` — no lifetime, no non-null guarantee, no validity guarantee.

`.as_ptr()` — slice's first-element address, matching what C expects.

**Unsafe core, safe shell** — the `unsafe` block stays inside `safe_average`; callers never write `unsafe` themselves.

---

# `CStr` and `CString` — C String Interop

C strings are null-terminated `char *`. Rust's `String` isn't compatible directly.

```rust
use std::ffi::CString;

let greeting = CString::new("hello").unwrap();
let ptr = greeting.as_ptr();  // pass to C as `const char *`
```

```rust
use std::ffi::CStr;

unsafe {
    let c_str = CStr::from_ptr(some_char_ptr);
    let rust_str: &str = c_str.to_str().unwrap();
}
```

`CString` — Rust owns it, C borrows it. `CStr` — C owns it, Rust borrows it.

---

# `bindgen` — Bindings from Real Headers

Hand-writing `extern "C"` doesn't scale past a handful of functions — real libraries (OpenSSL) declare hundreds.

```rust
// Conceptual shape — not used in this episode
fn main() {
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .generate()
        .expect("failed to generate bindings");

    bindings.write_to_file("src/bindings.rs")
        .expect("failed to write bindings");
}
```

Parses the real `.h` header, generates matching Rust declarations.

**This demo skips it** — `mathutils.c` has two functions; hand-writing is simpler here.

---

# Going the Other Direction — Rust to C

```rust
#[no_mangle]
pub extern "C" fn rust_square(x: c_int) -> c_int {
    x * x
}
```

- `#[no_mangle]` — export under the literal symbol `rust_square`
- `extern "C"` — generate this function with the C calling convention
- `pub` — visible outside the crate

```toml
[lib]
crate-type = ["cdylib", "rlib"]
```

`cdylib` — a C-linkable dynamic library. `cbindgen` mirrors `bindgen`: generates a `.h` header from your exported Rust functions.

---

# The Demo — `mathutils.c`

```c
#include <stddef.h>

int add(int a, int b) {
    return a + b;
}

double average(const double *values, size_t len) {
    if (len == 0) {
        return 0.0;
    }
    double sum = 0.0;
    for (size_t i = 0; i < len; i++) {
        sum += values[i];
    }
    return sum / (double)len;
}
```

Compiled by `build.rs` via the `cc` crate — no separate build step for the viewer.

---

# The Demo — Calling It from Rust

```rust
use ep09_rust_with_c_library::{safe_add, safe_average};

fn main() {
    let sum = safe_add(4, 7);
    println!("add(4, 7) = {sum}");

    let values = [1.0, 2.0, 3.0, 4.0, 5.0];
    let avg = safe_average(&values);
    println!("average(&values) = {avg}");
}
```

Output:
```
add(4, 7) = 11
average(&values) = 3
```

`average` returns `3.0` as `f64` — Rust's default `{}` display drops a trailing `.0`, so `3` here is correct, not a typo.

---

# Key Takeaways

- FFI reuses existing C libraries instead of reimplementing them
- The **C ABI** has no name mangling and a fixed convention — Rust borrows it since it has no stable ABI of its own
- `extern "C"` blocks are promises the compiler cannot verify against the real C code
- Every FFI call is `unsafe` — the compiler can't confirm C honors Rust's rules
- `build.rs` + `cc` compile and link a C source file as part of `cargo build`
- `c_int`, `c_double`, `c_char`, `usize` map Rust types to their C counterparts
- Wrap `unsafe` calls in safe functions — **unsafe core, safe shell**
- `CString` sends strings to C; `CStr::from_ptr` reads strings from C
- `bindgen` generates bindings from headers; `cbindgen` generates headers from Rust
- `#[no_mangle] pub extern "C" fn` + `cdylib` exposes Rust to C callers

---

# What's Next — Episode 10

**Rust with Python**

- `PyO3` and writing a Python extension module in Rust
- `#[pyfunction]` and `#[pymodule]`
- Building and installing with `maturin`
- `cdylib` crate type for Python extensions
- The GIL, and how PyO3's ownership rules interact with it

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
