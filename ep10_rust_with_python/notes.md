# Episode 10 — Rust with Python: Extension Modules with PyO3

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–7; Python 3.8+ and `maturin` installed (`pip install maturin`)

---

## Episode Overview

By the end of this episode you will have built a real Python extension module in
Rust, installed it into a Python environment with a single command, and called
it from a Python REPL as if it were any other import. Episode 9 called *into* a
C library from Rust and exposed a Rust function back to C. This episode goes the
other direction: Rust becomes the C library, and Python is the caller. You'll
use `PyO3` to generate the CPython glue code, `#[pyfunction]` and `#[pymodule]`
to mark the boundary between the two languages, `maturin` to build and install
the result, and you'll learn what the GIL is and why PyO3 functions hold it by
default. The episode closes with a direct comparison to writing a C extension by
hand — the traditional approach Python has supported for decades, and the class
of bugs PyO3 makes structurally impossible.

---

## Demo Program Overview

The demo is a small PyO3 extension module, `rust_py_ext`, with two functions:

- `is_prime(n: u64) -> bool` — trial-division primality test
- `count_primes(limit: u64) -> usize` — counts primes below `limit` by calling `is_prime` in a loop

Both are plain Rust functions under the hood. PyO3's job is to make them
callable from Python without you writing any CPython C-API code yourself. The
project has three files:

```
ep10_rust_with_python/code/
├── Cargo.toml         # declares the pyo3 dependency and cdylib crate type
├── pyproject.toml     # tells maturin how to build the project
└── src/
    └── lib.rs          # the extension module itself
```

Notice there's no `main.rs`. This crate is never run directly — it's compiled
to a dynamic library that Python's import system loads.

---

## Section 1: Why Combine Rust and Python

Python is extremely productive: dynamic typing, a huge ecosystem, and a REPL
that makes exploration fast. It is also slow for CPU-bound loops — the
reference interpreter (CPython) executes bytecode one instruction at a time,
and only one thread can run that bytecode at once (more on this in Section 7).
A tight numerical loop written in pure Python routinely runs 50–100x slower
than the equivalent loop in a compiled language.

The common pattern that has emerged across the Python ecosystem is: **Python
for orchestration, a compiled language for the hot loop.** You keep the parts
of your program that touch files, networks, configuration, and business logic
in Python, and drop into a compiled extension for the part that's actually
eating your CPU budget. This isn't a workaround — it's how most of the
scientific Python stack already works. NumPy's array operations are C.
pandas's core algorithms are C and Cython. The `cryptography` package's
primitives are Rust. You're not inventing a new pattern here; you're applying
the same one, with Rust instead of C.

Rust is a particularly good fit for this role because it has no garbage
collector to coordinate with Python's own memory management, compiles to a
plain native library with no runtime to bundle, and — as you'll see in Section
8 — its ownership system maps naturally onto the reference-counting rules the
CPython C-API requires you to follow by hand.

The alternative — rewriting the whole application in Rust — is usually not
worth it. Most programs are not CPU-bound end to end; they're CPU-bound in one
or two functions and I/O-bound or logic-bound everywhere else. Rewriting the
90% that's already fine just to speed up the 10% that isn't is a bad trade.
Extension modules let you speed up exactly the part that's slow and leave
everything else in Python.

---

## Section 2: PyO3 — Bridging Rust and CPython

`PyO3` is the crate that makes this practical. Without it, writing a Python
extension in Rust would mean calling the raw CPython C-API directly: managing
`PyObject*` pointers, incrementing and decrementing reference counts by hand,
and converting between Rust and Python representations of every value
yourself. That's exactly what C extension authors have always done, and it's
exactly what PyO3 exists to avoid.

PyO3 provides two things:

1. **Proc macros** — `#[pyfunction]`, `#[pymodule]`, `#[pyclass]`, and others —
   that generate the CPython C-API glue for you at compile time. You write
   normal-looking Rust; the macro expands into the actual C-API calls behind
   the scenes.
2. **Safe wrapper types** — `Bound<'py, T>`, `Py<T>`, `PyResult<T>` — that tie
   a Python object's lifetime and reference count to Rust's own ownership
   system, so the compiler enforces rules that the raw C-API only documents.

The result is that a PyO3 extension module reads like ordinary Rust. You don't
see a single raw pointer or manual `Py_INCREF` call in the demo code for this
episode — PyO3 is doing that work underneath the two macros you'll write.

---

## Section 3: `#[pyfunction]` — Exposing a Rust Function

`#[pyfunction]` turns a plain Rust function into one that's callable from
Python:

```rust
#[pyfunction]
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}
```

**`#[pyfunction]`** is a proc macro attribute. It generates a wrapper around
`is_prime` that speaks the CPython calling convention — unpacking the Python
arguments passed at call time, converting each one into the Rust type the
function expects, calling the real function, and converting the return value
back into a Python object.

**The automatic type conversion** is the part that makes this ergonomic.
PyO3 implements the `FromPyObject` and `IntoPy` traits for all the primitive
types you'd expect: `u64`, `i32`, `f64`, `bool`, `String`, `&str`, `Vec<T>`,
`Option<T>`, and tuples of these. Because `is_prime` takes a `u64` and returns
a `bool`, PyO3 already knows how to convert a Python `int` into a `u64` on the
way in and a Rust `bool` into a Python `bool` on the way out — you never write
that conversion code. If a caller passes something that can't convert (a
Python `str` where a `u64` is expected, or a negative number), PyO3 raises a
`TypeError` automatically before your function body even runs.

`count_primes` shows one plain Rust function calling another — there's nothing
special about calling `is_prime` from within `count_primes`; the `#[pyfunction]`
attribute only matters at the Python boundary:

```rust
#[pyfunction]
fn count_primes(limit: u64) -> usize {
    (2..limit).filter(|&n| is_prime(n)).count()
}
```

---

## Section 4: `#[pymodule]` — The Module Entry Point

A collection of `#[pyfunction]`s isn't importable on its own — Python needs a
single entry point that describes what the module exports. That's
`#[pymodule]`:

```rust
#[pymodule]
fn rust_py_ext(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(is_prime, m)?)?;
    m.add_function(wrap_pyfunction!(count_primes, m)?)?;
    Ok(())
}
```

Piece by piece:

**`fn rust_py_ext`** — the function name matters, not just as a label. When
Python imports a compiled extension, it looks for an initialization function
named `PyInit_<module_name>`. PyO3's `#[pymodule]` macro generates that
function from whatever name you give here, so this name must exactly match
the module name Python will `import` — which in turn must match the library
name in `Cargo.toml` and the project name in `pyproject.toml`. A mismatch
here is the single most common error when setting up a PyO3 project (see
Common Errors).

**`m: &Bound<'_, PyModule>`** — the module object being initialized, passed by
reference. `Bound<'py, T>` is PyO3 0.22's core wrapper type: it's a Python
object of type `T` (here, `PyModule`) whose lifetime `'py` is tied to an
active GIL token, and whose reference count PyO3 manages automatically as the
`Bound` is created and dropped. The elided lifetime (`'_`) just means the
compiler infers it from context — you don't need to name it explicitly here.

**`wrap_pyfunction!(is_prime, m)`** — a macro (not the `#[pyfunction]`
attribute itself) that takes the function you already annotated with
`#[pyfunction]` and produces a Python callable object bound to this specific
module. It needs the module reference `m` because the resulting function
object records which module it belongs to — that's what makes
`rust_py_ext.is_prime` resolve correctly on the Python side.

**`PyResult<()>`** — the return type of the module init function itself.
`wrap_pyfunction!(...)?` and `m.add_function(...)?` can each fail (for
example, if adding a function of the same name twice), and the `?` operator
propagates that failure. If module setup fails, Python's `import` raises the
corresponding exception instead of silently producing a broken module.

**`Ok(())`** — module setup succeeded; there's nothing more to return.

---

## Section 5: `crate-type = ["cdylib"]` — Building a Python Extension

```toml
[lib]
name = "rust_py_ext"
crate-type = ["cdylib"]
```

Every crate you've built so far in this series has used one of two crate
types, chosen implicitly by `cargo new`: **`bin`** for an executable (Episodes
1–8, anything with a `main.rs` and a `fn main`), or **`rlib`**, Rust's own
library format, for code meant to be linked into other Rust crates via
`Cargo.toml` dependencies. Episode 9 introduced a third: **`cdylib`**, a C
dynamic library — a `.so` on Linux, a `.dylib` on macOS, a `.dll` on Windows —
with a stable C ABI that any language's foreign-function interface can load,
not just Rust's.

Episode 9 used `cdylib` so a C program could load a Rust library with a plain
C compiler and linker. This episode uses it for the same underlying reason,
but a different loader: **Python's import system loads compiled extension
modules the same way an operating system loads any shared library** — it
calls `dlopen`/`LoadLibrary` on the file and looks up a well-known symbol
(`PyInit_rust_py_ext`) inside it. An `rlib` has no such symbol and no stable
ABI outside the Rust compiler that produced it, so it's useless here. `cdylib`
is not optional for a PyO3 extension — it's the only crate type Python's
loader can actually open.

One consequence: this project has no `main.rs` and no `[[bin]]` target. There
is nothing to `cargo run`. The only way to exercise this code is to build the
`cdylib` and load it from Python, which is exactly what `maturin` automates.

---

## Section 6: `maturin` — Build, Develop, and Package

`maturin` is the tool that turns the raw `cdylib` Cargo produces into
something Python can actually `pip install`. It reads `pyproject.toml`:

```toml
[build-system]
requires = ["maturin>=1.5,<2.0"]
build-backend = "maturin"

[project]
name = "rust_py_ext"
requires-python = ">=3.8"

[tool.maturin]
features = ["pyo3/extension-module"]
```

**`[build-system]`** follows the standard Python packaging metadata format
(PEP 517) — it tells `pip` or `maturin` itself which backend knows how to
build this project. **`[project]`** declares the package name Python will
`import` and the minimum interpreter version. **`[tool.maturin]`** passes
build flags through to `cargo build` — here, enabling PyO3's
`extension-module` feature, which tells PyO3 to link against Python
dynamically rather than statically (required for a module Python will load at
runtime).

`maturin` automates three things you'd otherwise do by hand:

1. **Builds the `cdylib`** by invoking `cargo build --release` under the hood.
2. **Renames the output** to the platform- and interpreter-specific filename
   Python's import machinery expects — for example
   `rust_py_ext.cp311-win_amd64.pyd` on Windows with CPython 3.11, or a
   similarly tagged `.so` on Linux/macOS. Cargo has no idea this naming
   convention exists; `maturin` is what bridges the gap.
3. **Installs or packages the result**, depending on which command you run:

```bash
# Build and install directly into the active virtualenv — fast local iteration
maturin develop

# Build an optimized, distributable wheel (target/wheels/*.whl)
maturin build --release
```

`maturin develop` is the workflow you'll use constantly while iterating: edit
`lib.rs`, run `maturin develop`, and the new build is immediately importable
in your current Python environment — no separate `pip install` step.
`maturin build --release` is what you'd run once you're ready to publish the
wheel to an internal package index or PyPI.

---

## Section 7: The GIL — Global Interpreter Lock

The GIL is CPython's global lock around interpreter state: **only one thread
can execute Python bytecode at a time**, even on a multi-core machine. It
exists because CPython's memory management (reference counting) isn't
thread-safe on its own, and the GIL is the simplest mechanism that makes it
safe without a much more invasive redesign. It's also the single biggest
reason pure-Python threads don't speed up CPU-bound work — they take turns,
not run in parallel.

**PyO3 functions hold the GIL by default.** When Python calls `is_prime`, the
calling thread already holds the GIL (it has to, to be running Python
bytecode at all), and your Rust function executes while that lock is still
held. This is usually fine and even desirable — it means your Rust code can
safely touch Python objects without racing another thread — but it also means
a long-running Rust computation blocks every other Python thread in the
process for its entire duration, exactly as a long pure-Python loop would.

For a computation that touches no Python objects — pure number-crunching like
`count_primes` — PyO3 gives you an escape hatch: **`py.allow_threads(...)`**.
It temporarily releases the GIL for the duration of a closure, lets other
Python threads run concurrently, and re-acquires the GIL automatically when
the closure returns:

```rust
#[pyfunction]
fn count_primes_parallel_friendly(py: Python<'_>, limit: u64) -> usize {
    py.allow_threads(|| (2..limit).filter(|&n| is_prime(n)).count())
}
```

The rule of thumb: if the work inside the closure never creates, reads, or
drops a Python object, it's safe to run with the GIL released. The demo
functions in this episode are simple enough to skip this — trial division on
plain integers has nothing to release the GIL *for* at this scale — but
`allow_threads` is exactly what you'd reach for once `count_primes` needed to
handle limits large enough to actually saturate a CPU core while a Python UI
thread stays responsive.

---

## Section 8: PyO3 vs Hand-Written C Extensions

Before PyO3 (and before Rust was a realistic option at all), a Python
extension meant writing directly against the CPython C-API in C. That API is
built around `PyObject*` — every Python value is a pointer to a heap-allocated
struct with a manually maintained reference count. Two operations sit at the
center of almost every bug in this world:

- **`Py_INCREF`/`Py_DECREF`** — you must increment a reference before storing
  a `PyObject*` somewhere it will outlive the current scope, and decrement it
  when you're done. Forget an `INCREF` and the object can be freed while you
  still hold a pointer to it (a use-after-free). Forget a `DECREF` and the
  object leaks forever. Double-`DECREF` it and you get a double-free.
- **`Py_BuildValue`** — the C-API function for constructing a Python value
  (a tuple, a dict, a string) from C data using a format-string mini-language.
  It's easy to typo the format string, and the compiler cannot catch it — the
  failure shows up as a crash or wrong value at runtime.

None of these mistakes are unusual in hand-written C extensions; they're the
default failure mode, which is exactly why the CPython C-API has a reputation
for being dangerous even for experienced C programmers.

**PyO3 ties Python object lifetimes to Rust's ownership system.** A `Bound<'py,
T>` performs its `Py_INCREF` when it's created and its `Py_DECREF` when it's
dropped — the same RAII pattern Episode 8 covered for C++ smart pointers, just
applied to Python's refcounts instead of heap memory. You cannot forget the
decrement; the compiler inserts it for you at scope exit. You cannot
use-after-free a Python object through a `Bound`, because the borrow checker
won't let a reference outlive the value it points to. And instead of a
format-string mini-language, `Py_BuildValue`'s job is done by the `IntoPy`
trait, checked at compile time against real Rust types. The same mistakes
that are silent runtime bugs in hand-written C become compile errors, or
simply don't compile in the first place, in PyO3.

**`ctypes` and `cffi`** are worth knowing about as the alternative on the
*pure-Python* side of this problem. Where PyO3 (like Episode 9's `bindgen` and
`extern "C"`) is about building or consuming a compiled extension, `ctypes`
and `cffi` let a Python program call into an *existing* compiled library —
Rust, C, or anything else with a C ABI — without writing any extension module
at all. You load the `.so`/`.dll` directly from Python and describe the
function signatures yourself. That's less setup for calling one or two simple
functions, but you lose PyO3's automatic type conversion and safety
guarantees entirely — every argument and return type conversion is manual and
unchecked, much like calling `extern "C"` functions from `unsafe` Rust in
Episode 9, except Python won't even give you a borrow checker to lean on.

---

## Section 9: Error Handling Across the Boundary — `PyResult<T>`

`PyResult<T>` is a type alias you've effectively already seen:

```rust
type PyResult<T> = Result<T, PyErr>;
```

It's ordinary `Result`, specialized to PyO3's error type, `PyErr`, which
represents a Python exception. The payoff is that everything Episode 6 taught
about `Result` and `?` carries over unchanged: a function returning
`PyResult<T>` propagates errors with `?` exactly like any other fallible Rust
function, and when that function is called from Python, a Rust `Err(PyErr)`
becomes a **raised Python exception** at the call site — automatically, with
no extra code from you.

Here's a short example (not part of today's demo module, but a natural
extension of it) showing the pattern:

```rust
use pyo3::exceptions::PyValueError;

#[pyfunction]
fn parse_positive(s: &str) -> PyResult<u64> {
    let n: u64 = s
        .parse()
        .map_err(|_| PyValueError::new_err(format!("'{}' is not a number", s)))?;
    if n == 0 {
        return Err(PyValueError::new_err("value must be positive"));
    }
    Ok(n)
}
```

Called from Python, a bad input doesn't crash the process or return a sentinel
value — it raises a normal, catchable exception:

```python
>>> rust_py_ext.parse_positive("abc")
Traceback (most recent call last):
    ...
ValueError: 'abc' is not a number
```

`PyValueError::new_err(...)` is one of several exception constructors PyO3
provides that mirror Python's built-in exception hierarchy —
`PyValueError`, `PyTypeError`, `PyIndexError`, `PyRuntimeError`, and others —
so the exception a Python caller catches is exactly the kind they'd expect
from an equivalent pure-Python function.

---

## Section 10: Full Demo Walkthrough

Putting it all together, the complete extension module for this episode:

```rust
use pyo3::prelude::*;

#[pyfunction]
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

#[pyfunction]
fn count_primes(limit: u64) -> usize {
    (2..limit).filter(|&n| is_prime(n)).count()
}

#[pymodule]
fn rust_py_ext(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(is_prime, m)?)?;
    m.add_function(wrap_pyfunction!(count_primes, m)?)?;
    Ok(())
}
```

`use pyo3::prelude::*;` pulls in the traits and types used above —
`PyModule`, `Bound`, `PyResult`, and the `#[pyfunction]`/`#[pymodule]` macros
— so you don't need to spell out each import individually.

The end-to-end workflow, from source to a running Python program:

```bash
# From inside ep10_rust_with_python/code
maturin develop
```

`maturin develop` compiles `lib.rs` into the `cdylib`, renames it to match
the active Python interpreter's ABI tag, and installs it directly into
whichever virtualenv is currently active — all in one command.

```bash
python -c "import rust_py_ext; print(rust_py_ext.count_primes(100))"
# 25
```

And from a normal Python script or REPL, the module behaves like any other
import — there's nothing about its origin in Rust visible from the Python
side:

```python
import rust_py_ext

print(rust_py_ext.is_prime(97))       # True
print(rust_py_ext.count_primes(100))  # 25
```

`is_prime(97)` returns `True` because 97 has no divisor other than 1 and
itself. `count_primes(100)` returns `25` — the count of primes in `2..100`
(2, 3, 5, 7, 11, ... up to 97) — computed entirely in compiled Rust, at native
speed, with the result crossing back into Python as a plain `int`.

---

## Key Takeaways

- Extension modules follow "Python for orchestration, Rust for the hot loop" — the same pattern behind NumPy, pandas, and `cryptography`
- `PyO3` generates the CPython C-API glue for you via proc macros — no manual `PyObject*` handling
- `#[pyfunction]` exposes a Rust function to Python with automatic type conversion for primitives
- `#[pymodule] fn rust_py_ext(m: &Bound<'_, PyModule>) -> PyResult<()>` is the module entry point; its name must match the module Python imports
- `crate-type = ["cdylib"]` is required — it's the only crate type Python's import system (and `dlopen`/`LoadLibrary`) can load
- `maturin develop` builds and installs into the active virtualenv in one step; `maturin build --release` produces a distributable wheel
- The GIL means only one thread runs Python bytecode at a time; PyO3 holds it by default, `py.allow_threads(...)` releases it for pure-Rust work
- `PyResult<T>` is `Result<T, PyErr>` — a Rust `Err` automatically becomes a raised Python exception
- PyO3 ties Python refcounts to Rust ownership (RAII), turning the leak/double-free bugs common in hand-written C extensions into compile errors

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `ImportError: dynamic module does not define module export function (PyInit_rust_py_ext)` | The `#[pymodule] fn` name doesn't match the crate/`pyproject.toml` project name | Make the function name in `lib.rs`, `[lib] name` in `Cargo.toml`, and `[project] name` in `pyproject.toml` all identical |
| `ModuleNotFoundError: No module named 'rust_py_ext'` | Built with `cargo build` instead of `maturin develop`, or installed into a different virtualenv than the one running Python | Run `maturin develop` from an active virtualenv, and confirm `python` resolves to that same environment |
| `ImportError: ... version 'GLIBC_2.xx' not found` or a linker/ABI mismatch on import | Extension built against a different Python ABI or OS than the one importing it (e.g. built for Python 3.11, imported under 3.9) | Rebuild with `maturin develop`/`maturin build` from the exact interpreter you intend to run it with |
| `error: linking with 'link.exe' failed` / `undefined symbol: PyInit_...` at build time | `extension-module` feature not enabled, or built without `maturin` (plain `cargo build` doesn't apply the linker flags PyO3 extensions need) | Ensure `pyo3 = { version = "0.22", features = ["extension-module"] }` in `Cargo.toml` and build via `maturin`, not raw `cargo build` |
| `TypeError: argument 'n': 'str' object cannot be interpreted as an integer` | Called `is_prime("97")` with a string instead of an int from Python | Pass a Python `int`; PyO3's automatic conversion won't coerce a `str` to `u64` |

---

## Further Reading

- pyo3.rs — the official PyO3 user guide, including the full `Bound<'py, T>` API
- maturin.rs — the official `maturin` guide, covering `develop`, `build`, and publishing to PyPI
- docs.python.org/3/extending — CPython's own guide to writing C extensions, useful context for what PyO3 is automating away
- Episode 11: Advanced Rust Topics — explicit lifetime annotations on structs, `Box<T>`/`Rc<T>`/`Arc<T>`, `RefCell<T>`/`Mutex<T>` for interior mutability, `unsafe fn` and raw pointers, and writing your own `macro_rules!` macro
