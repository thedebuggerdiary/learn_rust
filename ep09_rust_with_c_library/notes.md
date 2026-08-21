# Episode 9 — Rust with a C Library: FFI and the C ABI

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–7; a working C compiler installed (gcc/clang on Linux/macOS, MSVC Build Tools on Windows)

---

## Episode Overview

By the end of this episode you will have compiled a small hand-written C library as part of a normal `cargo build`, called its functions from safe Rust wrapper code, and exported a Rust function back out so that C code could call it too. Along the way you'll cover the C ABI and why Rust leans on it, `extern "C"` blocks and the promises they represent, why every FFI call is `unsafe`, the `build.rs` + `cc` crate pipeline that compiles C source alongside your Rust code, how primitive types map across the language boundary, raw pointers and the "unsafe core, safe shell" pattern, `CStr`/`CString` for real C string interop, `bindgen` for auto-generating bindings from real-world headers, and `#[no_mangle]` + `cdylib` for exposing Rust to C callers.

---

## Demo Program Overview

The demo is a tiny C math library, `clib/mathutils.c`, with two functions: `add`, which sums two integers, and `average`, which averages an array of doubles. Cargo's `build.rs` compiles this file with the system C compiler (via the `cc` crate) and links the result into the Rust binary — no separate Makefile, no manual linker flags. Rust declares the two functions in an `extern "C"` block, wraps each one in a safe function, and `main.rs` calls the safe wrappers. The crate also exports one function in the other direction, `rust_square`, marked `#[no_mangle] pub extern "C"` so a C program could link against this crate's `cdylib` output and call it directly.

---

## Section 1: Why FFI Exists

FFI stands for **Foreign Function Interface** — the mechanism a language uses to call code written in a different language. Rust's FFI is almost always about calling C, because C is the closest thing the software world has to a universal interchange format.

Decades of infrastructure are written in C and expose a C interface even when they're not implemented in C: **OpenSSL** for cryptography and TLS, **SQLite** for embedded databases, **zlib** for compression, and the operating system's own APIs (`libc`, Win32, POSIX). Every mainstream language — Python, Java, Go, Node, Rust — has some way to call into these libraries rather than reimplementing them, because reimplementing a battle-tested cryptography library is both enormous effort and a security liability.

Rust's story here is deliberately unglamorous: you don't get a special "Rust way" to talk to C. You get direct access to the same calling convention C itself uses, which means anything with a C interface — including libraries written in C++, Fortran, or Rust itself, as long as they expose a C-compatible surface — is reachable from Rust.

This episode's demo is intentionally small — one C file, two functions — so the mechanics stay visible. The same pipeline, `build.rs` compiling C sources and `extern "C"` declaring their signatures, is exactly what real crates use to wrap enormous libraries; only the number of declarations changes, not the approach.

---

## Section 2: The C ABI — A Lingua Franca

An **ABI** (Application Binary Interface) is the compiled-code-level contract between two pieces of software: how arguments are passed (registers vs. stack), how return values come back, how structs are laid out in memory, and how symbol names are encoded in the compiled object file.

**The C ABI** is the de facto standard ABI on every major platform, for two reasons:

- **No name mangling.** C++ compilers "mangle" function names to encode overloads, namespaces, and templates into the symbol name — and every compiler does it differently, so two C++ compilers can't reliably link against each other's output. C doesn't mangle names at all: a function `add` compiles to a symbol literally named `add` (or `_add` on some platforms), so any compiler and any language can find it by that exact name.
- **A fixed, simple calling convention.** C's rules for "how do arguments get passed, how does the return value come back" are simple enough that every compiler on a platform implements them identically. That agreement is what makes linking across compilers and languages possible at all.

**Rust has no stable ABI of its own.** The layout of a Rust `struct`, the calling convention for a plain Rust `fn`, and the internal representation of an `enum` are all unspecified and can change between compiler versions — even between two invocations of the same compiler with different flags. This is precisely *why* Rust borrows C's ABI for interop: it needs *some* stable, universally understood contract to hand to the outside world, and C's is the one every other language already speaks. When you write `extern "C"` in Rust, you are opting a function or a type out of Rust's own unstable layout rules and into C's stable ones.

---

## Section 3: `extern "C"` Blocks — Declaring Foreign Functions

To call a C function from Rust, you declare its signature inside an `extern "C"` block. Nothing in the block has a body — it's a declaration, not a definition:

```rust
extern "C" {
    fn add(a: c_int, b: c_int) -> c_int;
    fn average(values: *const c_double, len: usize) -> c_double;
}
```

**`extern "C"`**
Tells the compiler: these functions exist somewhere, they follow the C calling convention, and their symbol names are not mangled. `"C"` is the ABI specifier — it's what tells `rustc` to generate calls that match what a C compiler would produce.

**Everything inside is a promise you make to the compiler.** Rust cannot see the C source, cannot verify the parameter types match what the C function actually expects, and cannot verify the return type is right. If you write `fn add(a: c_int, b: c_int) -> c_int` but the real C function takes three arguments, the compiler will not catch it — the mismatch surfaces at runtime as corrupted arguments, a crash, or silent garbage, not as a compile error. This is exactly why calling anything declared inside an `extern "C"` block requires `unsafe`: the compiler is trusting you, not verifying you.

### Compare to C++'s `extern "C"`

C++ programmers have already seen this exact keyword, for a related reason:

```cpp
// C++ — prevents the C++ compiler from mangling this function's name,
// so C code (or Rust) can find it by its plain symbol name
extern "C" {
    int add(int a, int b);
}
```

Both languages use `extern "C"` to opt out of their own default symbol handling and into C's stable, unmangled naming. The difference is direction and trust: in C++ it's usually applied to a function you're *defining*, to make your own C++ code callable from C. In the Rust snippet above, it's applied to a *declaration* of something defined elsewhere, so Rust can call it. Rust's version also carries a consequence C++'s doesn't: because Rust's borrow checker can't see across the boundary, every call site needs `unsafe`. C++ has no equivalent opt-in — it trusts the declaration silently, which is part of why C++ interop bugs are so often invisible until they crash.

---

## Section 4: Why Every FFI Call Needs `unsafe`

Rust's safety guarantees — no data races, no dangling references, no aliased mutable memory — are enforced by the borrow checker analyzing Rust code. C code participates in none of that analysis. The compiler cannot inspect `mathutils.c` and confirm it doesn't stash a pointer past its valid lifetime, doesn't mutate memory through two aliases at once, or doesn't read past the end of a buffer.

Because the compiler cannot verify any of Rust's rules hold on the other side of the boundary, calling a foreign function is always `unsafe`, even when the function is something as harmless as `add`:

```rust
pub fn safe_add(a: i32, b: i32) -> i32 {
    unsafe { add(a, b) }
}
```

The `unsafe` block is not "turn off safety checks" — it's you, the programmer, personally certifying that this specific call upholds Rust's invariants even though the compiler can't check it for you. If that certification is wrong, the result is **undefined behavior**, not a clean panic. Getting this wrong with `average`, for instance — passing a pointer to a shorter buffer than `len` claims — would read out-of-bounds memory with no runtime bounds check to stop it.

---

## Section 5: `build.rs` and the `cc` Crate

Cargo supports a **build script** — a file named `build.rs` at the crate root that Cargo compiles and runs *before* compiling the rest of your crate. It's the standard place to do things a plain `cargo build` can't: generate code, compile a native library, or emit linker instructions.

```rust
fn main() {
    cc::Build::new()
        .file("clib/mathutils.c")
        .compile("mathutils");
}
```

**`cc::Build::new()`**
The `cc` crate is a thin wrapper around invoking the system C compiler (`gcc`, `clang`, or `cl.exe` on Windows) with the right flags for the current platform. `cc::Build` is its builder type.

**`.file("clib/mathutils.c")`**
Adds a C source file to compile. You can call `.file(...)` multiple times for a library made of several `.c` files.

**`.compile("mathutils")`**
Compiles the added source files into a static library (`libmathutils.a` on Unix, `mathutils.lib` on Windows) and emits the Cargo directives (`cargo:rustc-link-lib=...`, `cargo:rustc-link-search=...`) that tell the Rust linker where to find it and to link it in. You never write those directives by hand — `.compile()` does it for you.

Add `cc` as a **build dependency**, not a normal dependency, since it only runs during the build step and isn't part of the compiled program:

```toml
[build-dependencies]
cc = "1"
```

The net effect: `cargo build` transparently compiles `mathutils.c` with your system's C compiler and links it into the Rust binary. There is no separate "build the C part" step for the person running `cargo build` — it's all one command.

---

## Section 6: Primitive Type Mapping

C and Rust don't agree on type names, and worse, some C types (`int`, `long`) don't even have a fixed size across platforms. Rust's `std::os::raw` module (and the equivalent `libc` crate) provides types guaranteed to match the C type of the same width on the current platform:

| C type | Rust FFI type | Typical native Rust equivalent |
|---|---|---|
| `int` | `std::os::raw::c_int` | `i32` (usually) |
| `unsigned int` | `std::os::raw::c_uint` | `u32` (usually) |
| `double` | `std::os::raw::c_double` | `f64` |
| `float` | `std::os::raw::c_float` | `f32` |
| `char` | `std::os::raw::c_char` | `i8` or `u8` (platform-dependent signedness) |
| `size_t` | `usize` | `usize` — Rust's `usize` is defined to match the platform's pointer width, same as `size_t` |
| `void *` | `*mut c_void` | raw pointer, `std::os::raw::c_void` |

The demo uses `c_int` and `c_double` for `add` and `average`, and plain `usize` for the C `size_t` length parameter — `usize` is already ABI-compatible with `size_t` on every platform Rust supports, so no wrapper type is needed there.

**Why not just use `i32` and `f64` directly everywhere?** On the platforms Rust targets today, `c_int` is in fact always `i32` and `c_double` is always `f64` — but the `std::os::raw` aliases exist so your FFI code stays correct if that ever weren't true, and so the signature documents *why* the type was chosen, not just what it happens to be.

---

## Section 7: Raw Pointers Crossing the Boundary

C has no concept of Rust's `&`/`&mut` references — it has pointers, and FFI signatures use Rust's raw pointer types to match: `*const T` for a read-only pointer, `*mut T` for a writable one.

```rust
extern "C" {
    fn average(values: *const c_double, len: usize) -> c_double;
}

pub fn safe_average(values: &[f64]) -> f64 {
    unsafe { average(values.as_ptr(), values.len()) }
}
```

**`*const c_double`**
A raw, unchecked pointer to a `double`. Unlike a Rust reference, it carries no lifetime, no guarantee of non-null, and no guarantee of pointing at valid memory — the compiler will let you construct and pass one that's completely invalid without complaint.

**`.as_ptr()`**
Converts a Rust slice `&[f64]` into a raw pointer to its first element. The slice still owns the memory; `as_ptr()` just hands out a view of the address, matching what `average`'s signature expects.

**The "unsafe core, safe shell" pattern.** Notice `safe_average` itself is not marked `unsafe` — the `unsafe` block is contained entirely inside it. This is the standard shape for FFI wrappers: do the dangerous, unverifiable call inside a small `unsafe` block, then wrap it in an ordinary safe function whose signature (`&[f64] -> f64`) makes it impossible for a caller to misuse. The caller of `safe_average` never writes `unsafe` at all — the crate author absorbed the risk once, at the one point where it's actually needed, and verified by hand that the pointer and length passed to `average` are always valid together. This is exactly how the standard library and most FFI-wrapping crates present C libraries to safe Rust code.

---

## Section 8: `CStr` and `CString` — C String Interop

The demo's C functions only deal with numbers, so it never needs a C string. But most real C libraries do — file paths, error messages, configuration keys are all `char *` in C. Rust's `String` is not compatible with `char *`: it isn't null-terminated and it isn't guaranteed to contain valid UTF-8-free-of-interior-nulls, both of which C string handling assumes.

Two types bridge the gap:

**`CString`** — an owned, null-terminated byte buffer you build on the Rust side to *pass into* C:

```rust
use std::ffi::CString;

let greeting = CString::new("hello").unwrap();
let ptr: *const std::os::raw::c_char = greeting.as_ptr();
// pass `ptr` to a C function expecting `const char *`
```

`CString::new` fails (`.unwrap()` would panic) only if the input contains an interior null byte, since C strings can't represent embedded nulls.

**`CStr`** — a *borrowed* view of a null-terminated buffer, used to *read a string coming from* C:

```rust
use std::ffi::CStr;

unsafe {
    let c_str: &CStr = CStr::from_ptr(some_char_ptr);
    let rust_str: &str = c_str.to_str().unwrap();
}
```

**`CStr::from_ptr`**
Takes a raw `*const c_char` — typically a pointer handed back by a C function — and scans forward until it finds the null terminator, producing a borrowed `&CStr`. It's `unsafe` for the same reason every raw-pointer dereference is: Rust has no way to verify the pointer is valid or that a null terminator actually exists within bounds.

**`.to_str()`**
Converts the `&CStr`'s bytes into a Rust `&str`, failing if the bytes aren't valid UTF-8 — C strings carry no such guarantee, Rust strings do.

The pattern in both directions: `CString` when Rust owns the data and C is borrowing it; `CStr` when C owns the data and Rust is borrowing it.

---

## Section 9: `bindgen` — Generating Bindings from Real Headers

Hand-writing `extern "C"` blocks works fine for a library with two functions, like this episode's demo. It stops being reasonable the moment you're binding against a real library — OpenSSL's headers declare hundreds of functions, dozens of structs, and countless constants, and copying each declaration by hand is both tedious and a source of exactly the kind of mismatch Section 3 warned about.

**`bindgen`** solves this by parsing the library's actual `.h` header file and generating the matching Rust `extern "C"` declarations, structs, and constants automatically — reading the ground truth instead of a hand-transcribed copy of it. It's typically driven from `build.rs`:

```rust
// Conceptual shape only — not used in this episode's demo
fn main() {
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .generate()
        .expect("failed to generate bindings");

    bindings
        .write_to_file("src/bindings.rs")
        .expect("failed to write bindings");
}
```

`bindgen::Builder` points at a header, parses it (using the same `libclang` that powers Clang), and emits a `.rs` file with the corresponding Rust declarations, which you then `include!()` into your crate.

**This demo skips `bindgen` deliberately** — `mathutils.c` has exactly two functions, and hand-writing the `extern "C"` block for them is simpler and clearer than pulling in a header-parsing dependency. Reach for `bindgen` when the C library ships real `.h` headers and has more than a handful of declarations to bind — roughly, when transcribing by hand starts to feel risky or repetitive.

---

## Section 10: Going the Other Direction — Exposing Rust to C

FFI runs both ways. A Rust function can be made callable *from* C by combining three things: `#[no_mangle]`, `extern "C"`, and a `cdylib` crate type.

```rust
#[no_mangle]
pub extern "C" fn rust_square(x: c_int) -> c_int {
    x * x
}
```

**`#[no_mangle]`**
By default, `rustc` mangles every function's symbol name (to encode module paths and support overload-like generics internally) — the same problem Section 2 described for C++. `#[no_mangle]` disables that for this function, so it's exported under the literal symbol name `rust_square`, which is what lets C's linker find it by that name.

**`pub extern "C" fn`**
`extern "C"` here means the opposite of Section 3's usage: instead of declaring a foreign function, it tells the compiler to *generate* this function using the C calling convention, so a C caller's assumptions about how arguments arrive and the result comes back are met. `pub` makes it visible outside the crate.

**`crate-type = ["cdylib", "rlib"]`** in `Cargo.toml`:

```toml
[lib]
name = "ep09_rust_with_c_library"
crate-type = ["cdylib", "rlib"]
```

`cdylib` tells Cargo to produce a C-compatible dynamic library (`.dll`, `.so`, or `.dylib`) with a clean exported symbol table instead of Rust's usual metadata-laden output — this is the artifact a C program would actually link against. `rlib` is kept alongside it so the crate can still be used as an ordinary Rust library (which is what lets `src/main.rs` in this same crate depend on `safe_add`/`safe_average` via a normal `use` statement).

**`cbindgen`** is `bindgen`'s mirror image: instead of generating Rust bindings from a C header, it scans your Rust crate's `#[no_mangle] pub extern "C"` functions and generates a `.h` header file that C code can `#include` to get correctly-typed declarations for them. For a crate with more than one or two exported functions, `cbindgen` keeps the hand side of the boundary honest the same way `bindgen` keeps the C side honest.

---

## Key Takeaways

- FFI lets Rust reuse existing C libraries (OpenSSL, SQLite, zlib, system APIs) instead of reimplementing them
- The **C ABI** has no name mangling and a fixed calling convention, making it the universal interchange format; Rust has no stable ABI of its own and borrows C's for interop
- `extern "C"` blocks declare foreign functions — the compiler trusts the signature you write, it cannot verify it against the actual C code
- Every FFI call is `unsafe` because the compiler cannot confirm the C side upholds Rust's aliasing and lifetime rules
- `build.rs` + the `cc` crate compile a C source file with the system compiler and link it in automatically as part of `cargo build`
- `c_int`, `c_double`, `c_char` (from `std::os::raw`) and `usize` (for `size_t`) map Rust types to their exact C counterparts
- Wrap `unsafe` FFI calls in safe functions at the boundary — "unsafe core, safe shell" — so callers never need `unsafe` themselves
- `CString` builds a null-terminated string to hand to C; `CStr::from_ptr` borrows a null-terminated string coming from C
- `bindgen` auto-generates `extern "C"` bindings from a real `.h` header; `cbindgen` generates a `.h` header from Rust's exported functions
- `#[no_mangle] pub extern "C" fn` plus `crate-type = ["cdylib"]` exposes a Rust function for C code to call

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `undefined reference to `add`` (or `LNK2019 unresolved external symbol add` on MSVC) | The C file was never compiled/linked — `build.rs` is missing, misconfigured, or `cc` isn't a build-dependency | Confirm `build.rs` calls `cc::Build::new().file(...).compile(...)` and `cc` is listed under `[build-dependencies]` |
| `error[E0133]: call to unsafe function is unsafe and requires unsafe function or block` | Called an `extern "C"` function outside an `unsafe` block | Wrap the call in `unsafe { ... }`, ideally inside a small safe wrapper function |
| `error[E0425]: cannot find function `add` in this scope` | The `extern "C"` block declaring `add` wasn't in scope, or the function name doesn't match the C source exactly | Check the `extern "C"` declaration is present and the name matches the C function's name character for character |
| `error: linking with `cc` failed: exit status: 1` with compiler diagnostics from `mathutils.c` | The C source itself has a syntax error, or the platform's C compiler isn't installed | Fix the C source, or install a C compiler (gcc/clang, or MSVC Build Tools on Windows) and re-run `cargo build` |
| `error[E0308]: mismatched types` when passing a `&[f64]` where `*const c_double` is expected | Passed a slice directly instead of converting it to a raw pointer | Call `.as_ptr()` on the slice, and pass `.len()` separately as the length argument |
| segmentation fault / access violation at runtime, no compiler error | The `unsafe` block's contract was violated — e.g. a pointer/length mismatch passed to `average`, or a dangling pointer | Re-check the `unsafe` invariants by hand: pointer validity, buffer length agreement, lifetime of the memory being pointed to |

---

## Further Reading

- doc.rust-lang.org/nomicon/ffi.html — The Rustonomicon's FFI chapter
- doc.rust-lang.org/std/ffi — `std::ffi` module reference (`CStr`, `CString`, `OsStr`)
- docs.rs/cc — the `cc` crate documentation
- rust-lang.github.io/rust-bindgen — `bindgen` user guide
- github.com/mozilla/cbindgen — `cbindgen` documentation
- Episode 10: Rust with Python — `PyO3`, `#[pyfunction]`/`#[pymodule]`, building and installing with `maturin`, the `cdylib` crate type for Python extensions, and the GIL
