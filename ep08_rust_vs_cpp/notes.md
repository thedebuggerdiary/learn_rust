# Episode 8 — Rust vs C++: A Systems Language Comparison

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–7 (the core language and ownership model); prior exposure to C++ helps but is not required

---

## Episode Overview

By the end of this episode you will understand where Rust and C++ genuinely agree — both are compiled, native-code, zero-cost-abstraction systems languages with no garbage collector — and where they diverge in ways that actually matter day to day: memory management, error handling, tooling, and move semantics. This episode covers ownership versus RAII, the borrow checker versus smart-pointer discipline, undefined behavior in C++ versus compile-time rejection in Rust, zero-cost abstractions in both languages, Cargo versus CMake/vcpkg, `Result<T, E>` versus exceptions, and Rust's enforced moves versus C++'s opt-in `std::move`. The demo is the same bug shown twice: a dangling reference. C++ compiles it — with at most a warning — and the bug becomes undefined behavior at runtime. Rust's borrow checker refuses to compile the equivalent code at all.

---

## Section 1: Two Systems Languages, Two Philosophies

Rust and C++ solve the same problem — give programmers control over memory layout and avoid a garbage collector — with opposite defaults.

**C++'s philosophy** is trust the programmer. The language gives you raw pointers, manual `new`/`delete`, and a standard library built on top of those primitives. Modern C++ (RAII, smart pointers, the ranges library) adds safety on an opt-in basis, but nothing stops you from reaching past it.

**Rust's philosophy** is verify the programmer. The compiler tracks ownership of every value and rejects programs it cannot prove are memory-safe. You can still drop down to raw pointers and manual control, but only inside an `unsafe` block — a keyword that is easy to search for in a codebase and easy to flag in a code review.

Neither philosophy is free. C++ trades compile-time guarantees for flexibility and a smaller mental model per line of code. Rust trades a steeper learning curve and a stricter compiler for confidence that whole bug classes cannot occur in the code the compiler accepted. This episode is not "Rust is better" — it's "here is what each language actually lets you get away with, and at what point in the development cycle you find out."

---

## Section 2: Memory Management — Ownership vs. RAII

Both languages manage memory without a garbage collector, and both rely on deterministic destruction — a value's cleanup code runs at a known point, not whenever a collector gets around to it. The mechanisms differ.

**C++ uses RAII** (Resource Acquisition Is Initialization): a resource is acquired in a constructor and released in a destructor. `std::unique_ptr`, `std::shared_ptr`, and `std::vector` are all RAII types — they free their memory when they go out of scope.

```cpp
// C++
void use_resource() {
    std::unique_ptr<int> p = std::make_unique<int>(42);
    std::cout << *p << std::endl;
} // p's destructor runs here, freeing the int
```

**Rust uses ownership**, which is RAII's underlying idea taken further and enforced by the compiler rather than by convention. Every value has exactly one owner; when the owner goes out of scope, `drop` runs automatically.

```rust
// Rust
fn use_resource() {
    let p = Box::new(42);
    println!("{}", p);
} // p is dropped here, freeing the Box's heap allocation
```

The difference is not the mechanism — it's the escape hatches. In C++, nothing prevents you from also holding a raw `int*` alias to the same memory, calling `delete` twice, or reading a `unique_ptr` after it has been moved from. In Rust, the compiler tracks aliasing and lifetime for every reference; the equivalent mistakes are compile errors, not runtime surprises. `unsafe` Rust can still do all the same unsafe things C++ does by default — the difference is that in Rust you have to opt in, one block at a time.

---

## Section 3: The Borrow Checker vs. Smart-Pointer Discipline

**`unique_ptr`** models single ownership, moved but never copied:

```cpp
// C++
std::unique_ptr<int> a = std::make_unique<int>(10);
std::unique_ptr<int> b = std::move(a);
// a is now empty (nullptr) — using *a here is legal C++ but a logic bug
```

**`shared_ptr`** models shared ownership via reference counting, and **`weak_ptr`** breaks reference cycles by not incrementing the count. Both are correct, well-designed tools — but nothing in the type system stops you from also keeping a raw pointer or iterator into the same data, and that raw pointer does not know when the owning `shared_ptr` frees the memory.

**Rust's borrow checker** enforces the same discipline — one owner, or many readers, or one writer, never a mix — as a compile-time rule, for every reference in the language, not just the smart-pointer types you opt into:

```rust
// Rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);              // error[E0502]: cannot borrow `v` as mutable
println!("{first}");    //   because it is also borrowed as immutable
```

This program is the Rust analogue of the classic C++ "iterator invalidation" bug: `v.push(4)` may reallocate the vector's backing storage, which would leave `first` pointing at freed memory. In C++, this compiles cleanly and the bug shows up (or doesn't) at runtime, depending on capacity and luck. In Rust, the borrow checker sees that `first` is still alive across the `push` call and refuses to compile the program.

| | C++ | Rust |
|---|---|---|
| Single ownership | `unique_ptr` (opt-in) | Default for every value |
| Shared ownership | `shared_ptr` (opt-in, refcounted) | `Rc<T>` / `Arc<T>` (opt-in, same idea) |
| Enforcement | Convention + code review | Compiler, for every reference |
| Escape hatch | Raw pointers, always available | `unsafe` block, explicit and greppable |

---

## Section 4: Undefined Behavior — The Core Divide

**Undefined behavior (UB)** means the language specification places no constraint on what the program does. It is not "an error" — it is a promise the compiler is allowed to assume you never break, which means the compiler can optimize on that assumption and produce any result at all when you do break it.

C++ has many UB sources:

| UB Source | Example |
|---|---|
| Use-after-free | Dereferencing a pointer after `delete` |
| Buffer overrun | `arr[size]` with no bounds check |
| Data race | Two threads writing the same variable unsynchronized |
| Signed integer overflow | `INT_MAX + 1` |
| Uninitialized read | Reading a local variable before assigning it |
| Dangling reference | Returning the address of a local (this episode's demo) |

**Safe Rust eliminates memory UB and data races by construction.** Bounds checks are inserted automatically (`arr[i]` panics rather than reading out of bounds), the borrow checker prevents use-after-free and aliasing violations, and the `Send`/`Sync` traits prevent handing non-thread-safe types across threads without synchronization. This is a compile-time guarantee, not a best-effort convention — code that compiles in safe Rust cannot exhibit these specific classes of UB.

**`unsafe` Rust re-admits some of the same risks** — raw pointer dereferences, calling `extern "C"` functions, implementing certain traits — but only inside a block you explicitly wrote the word `unsafe` in front of. The guarantee shifts from "the compiler proved this is safe" to "a human asserted this is safe, and you know exactly which nine lines to audit."

---

## Section 5: The Demo — A Dangling Reference, Two Outcomes

This is the core demonstration of the episode: the same bug, expressed in both languages, with two very different fates.

### The C++ version — compiles, and it's undefined behavior

```cpp
#include <iostream>

int* dangling_pointer() {
    int local = 42;
    return &local;  // returns the address of a variable that is about to go out of scope
}

int main() {
    int* p = dangling_pointer();
    std::cout << "Value: " << *p << std::endl;  // undefined behavior: reads freed stack memory
    return 0;
}
```

`local` is a stack variable that lives only for the duration of `dangling_pointer()`. `&local` takes its address, but by the time `main` dereferences `p`, that stack frame has been popped — the memory `p` points to may already have been overwritten by something else.

Compile this with g++ or clang++ and, at default warning levels, it builds *silently*. Turn on `-Wall` and you get a warning — `-Wreturn-local-addr` on g++, `-Wreturn-stack-address` on clang++ — but a warning is not an error. The build succeeds either way, and nothing stops this binary from shipping.

At runtime, the behavior is undefined: it might print `42` (the stack memory hasn't been touched yet), it might print garbage, it might crash, and the answer can change between runs, between optimization levels, or between compilers. This is exactly the kind of bug that ships to production because it happened to work on the developer's machine.

### The Rust version — refused at compile time

```rust
fn dangling_reference() -> &i32 {
    let local = 42;
    &local
}
```

This does not compile. rustc rejects it immediately:

```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:29
  |
1 | fn dangling_reference() -> &i32 {
  |                             ^ expected named lifetime parameter
```

The compiler is telling you it can't figure out how long the returned reference is valid for — every reference in a function signature needs a lifetime, explicit or inferred. But this isn't a case where adding a lifetime annotation fixes things. There is no valid lifetime you could name here: `local` is destroyed at the end of the function, so no reference to it can outlive the function that created it. If you tried to silence the first error by adding a lifetime parameter, the compiler would reject the function body instead, with a more specific error:

```
error[E0515]: cannot return value referencing local variable `local`
 --> src/main.rs:3:5
  |
3 |     &local
  |     ^^^^^^ returns a value referencing data owned by the current function
```

**The teaching point:** Rust doesn't just discourage this pattern with a warning you can ignore — it makes it a compile error, full stop. There is no build output to ship, warning or otherwise, until the function is rewritten to not do this.

### The fix — return an owned value

The actual runnable code for this episode (`code/src/main.rs`) sidesteps the whole problem the idiomatic way: return the value itself, not a reference to it.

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

`i32` is `Copy`, so `local` is copied out by value on return — there's no reference involved at all, and therefore nothing that could dangle. This is the same fix that applies in C++: return by value instead of returning a pointer or reference to a local. C++ *allows* you to do the wrong thing; Rust doesn't let you build until you've done the right thing.

---

## Section 6: Zero-Cost Abstractions — Where Performance Parity Holds

A "zero-cost abstraction" is a high-level construct that compiles down to the same machine code as the hand-written low-level equivalent — you don't pay a runtime cost for the readability.

Both languages deliver on this promise, and both compile to native machine code:

```cpp
// C++ — template, monomorphized per type at compile time
template <typename T>
T max_of(T a, T b) { return a > b ? a : b; }
```

```rust
// Rust — generic, also monomorphized per type at compile time
fn max_of<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
```

Both `max_of<int>` and `max_of::<i32>` get compiled into a dedicated, fully inlined version for each concrete type used — there's no dynamic dispatch, no boxing, no runtime type check. The same holds for iterators: a chain of `.iter().filter(...).map(...).sum()` in Rust compiles to a tight loop indistinguishable from hand-written C++, and `rustc` shares LLVM as a backend with `clang`, so both languages are ultimately handed to the same optimizer.

In published microbenchmarks, well-written Rust and well-written C++ land within noise of each other — rough parity, not a clear winner either way. The meaningful difference in this episode isn't raw speed. It's what the compiler *lets you get away with* on the way to that speed: C++ will happily compile a version of your program with a buffer overrun in it and hand you a fast binary that's also wrong; Rust either compiles a version with the same performance characteristics and no buffer overrun, or it refuses to compile at all.

---

## Section 7: `Result<T, E>` vs. C++ Exceptions

**C++ error handling** is built on exceptions: `throw` an object, and the stack unwinds — running destructors along the way — until a matching `catch` block is found, or the program terminates if none is.

```cpp
// C++
#include <stdexcept>

double divide(double a, double b) {
    if (b == 0.0) {
        throw std::invalid_argument("cannot divide by zero");
    }
    return a / b;
}

int main() {
    try {
        double r = divide(10.0, 0.0);
    } catch (const std::invalid_argument& e) {
        std::cerr << "error: " << e.what() << std::endl;
    }
}
```

Nothing in `divide`'s signature says it can throw — `throw std::invalid_argument` is invisible at the call site unless you already know to look, or unless the function is marked `noexcept` (a promise it *won't* throw, checked partially at compile time and partially by calling `std::terminate` if broken at runtime).

**Rust error handling** is built on values, covered in full in Episode 6:

```rust
// Rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("cannot divide by zero".to_string());
    }
    Ok(a / b)
}

fn main() {
    match divide(10.0, 0.0) {
        Ok(r) => println!("result: {r}"),
        Err(e) => eprintln!("error: {e}"),
    }
}
```

The return type `Result<f64, String>` is part of the function's signature — the caller cannot call `divide` and ignore the possibility of failure without the compiler noticing (an unused `Result` is a warning). There is no stack unwinding by default and no hidden control-flow path; `?` propagates the error value explicitly, one function call at a time.

Rust does have `panic!`, and it's the closer analogue to a *fatal*, unhandled C++ exception: both terminate the current thread (by default; C++ terminates the process unless caught, Rust's panic can be caught with `catch_unwind` but this is rare and not idiomatic). The difference in philosophy is which path is the *normal* one. In C++, exceptions are the standard mechanism for both "expected failure" and "unrecoverable bug." In Rust, `Result` handles the expected failures and `panic!` is reserved for bugs — and the type system, not a runtime `catch` clause, forces the caller to acknowledge the error path.

| | C++ Exceptions | Rust `Result<T, E>` |
|---|---|---|
| Visible in signature? | No (unless `noexcept`) | Yes — part of the return type |
| Cost when no error occurs | Small in modern ABIs, but nonzero and hard to predict | None — it's just an enum |
| Ignoring the error path | Compiles silently | Compiler warning (unused `Result`) |
| Propagation | Automatic stack unwinding | Explicit `?` per call site |
| Unrecoverable bug | Uncaught exception → `terminate` | `panic!` → thread unwinds/aborts |

---

## Section 8: Tooling — Cargo vs. CMake/vcpkg

**Cargo** is Rust's one tool for nearly everything: dependency resolution, building, testing, documentation generation, formatting, and linting are all subcommands of a single binary that ships with `rustup`.

```bash
cargo new my_project      # scaffold a new project
cargo build                # compile
cargo run                  # compile and run
cargo test                 # run tests
cargo fmt                  # format source — one canonical style, no config wars
cargo clippy                # lint — catches idiom violations and common bugs
cargo doc --open            # generate and view API docs
```

`Cargo.toml` declares dependencies by name and version, and `cargo build` fetches, resolves, and compiles them — no separate package manager, no manual `-I`/`-L` flags.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
```

**C++'s tooling is fragmented by design** — the language has no official build system or package manager, so the ecosystem assembled its own, and most nontrivial C++ projects combine several:

```bash
# A typical C++ project's toolchain
cmake -B build -S .          # generate build files (CMake)
cmake --build build           # invoke the underlying build tool (Make/Ninja)
vcpkg install fmt              # fetch a dependency (or Conan, or system packages)
clang-format -i src/*.cpp      # format (not built in — a separate tool)
clang-tidy src/*.cpp            # lint (also separate)
```

`clang-format` and `clang-tidy` are excellent tools and close the gap in practice, but they're not part of the compiler or a single blessed toolchain — every team configures its own combination, and a project's `CMakeLists.txt` plus its choice of package manager is often more idiosyncratic than its actual C++ code.

| | Cargo (Rust) | C++ |
|---|---|---|
| Build system | Cargo (universal) | CMake, Make, Bazel, Meson, others |
| Package manager | Cargo (built in) | vcpkg, Conan, system packages, or vendored |
| Formatter | `cargo fmt` (built in, one style) | `clang-format` (separate tool, configurable style) |
| Linter | `cargo clippy` (built in) | `clang-tidy` (separate tool) |
| Docs generator | `cargo doc` (built in) | Doxygen (separate tool) |
| New project | `cargo new` | Varies by team/CMake template |

---

## Section 9: Move Semantics Compared

Both languages move resources instead of copying them when a value is no longer needed at its old location — the difference is whether the compiler enforces the "no longer needed" part.

**C++ moves are opt-in.** A move happens when you call `std::move` (which is really just a cast to an rvalue reference) or when the compiler can prove a value is a temporary. Critically, the moved-from object still exists and is still legal to use afterward — the standard only guarantees it's left in a "valid but unspecified state."

```cpp
// C++
std::string a = "hello";
std::string b = std::move(a);
std::cout << a << std::endl;  // legal C++ — a is valid but unspecified
                                // (in practice, likely empty — but that's not guaranteed)
```

Nothing stops you from reading `a` after moving from it. It compiles. It might even seem to work, most of the time, for `std::string`'s particular implementation — which is exactly why this is a well-known source of subtle bugs when the type or the standard library implementation changes.

**Rust moves are the default and enforced by the compiler.** Assigning a non-`Copy` value to a new binding, or passing it by value to a function, moves it — and the compiler tracks that the old binding is no longer valid.

```rust
// Rust
let a = String::from("hello");
let b = a;                      // a is moved into b
println!("{a}");                // error[E0382]: borrow of moved value: `a`
```

```
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:3:20
  |
2 |     let b = a;
  |             - value moved here
3 |     println!("{a}");
  |                ^ value borrowed here after move
```

Using `a` after the move isn't "unspecified behavior you probably shouldn't rely on" — it's a compile error, full stop, before the program is ever built. If you need `a` again, you clone it explicitly (`let b = a.clone();`) — an intentional, visible cost — or you pass a reference instead of moving ownership.

| | C++ | Rust |
|---|---|---|
| When does a move happen | Opt-in via `std::move` or compiler-inferred for temporaries | Default for any non-`Copy` value, on assignment or by-value pass |
| State of the source afterward | "Valid but unspecified" — legal to use | Compile error to use |
| Common bug | Reading a moved-from object, relying on incidental behavior | None — the compiler catches it |
| Explicit duplication | Copy constructor (often implicit) | `.clone()` — always explicit |

---

## Section 10: When C++ Is Still the Right Choice

This episode isn't a case for abandoning C++. There are real reasons to reach for it over Rust today:

- **Existing codebases.** Millions of lines of mature, well-tested C++ run the world's infrastructure. Rewriting working code in a new language is rarely justified by language ergonomics alone.
- **Embedded and certification ecosystems.** Some safety-certified domains (avionics, automotive ISO 26262, medical devices) have decades of qualified C++ toolchains, static analyzers, and certification paperwork that Rust's ecosystem is still catching up to.
- **Driver and OS work with mature tooling.** Kernel and driver development has deep, long-standing C/C++ tooling, debugger support, and institutional expertise, even as Rust makes inroads (the Linux kernel's Rust support being one example).
- **Team and hiring reality.** A team that knows C++ deeply and has no Rust experience may ship safer, faster software in the language they already know well than in a new one they're still learning.

The honest framing: Rust removes an entire category of bugs at compile time that C++ leaves to discipline, review, and tooling like sanitizers and static analyzers. That's a real, measurable advantage for new projects where memory safety is a priority. It is not, on its own, a reason every C++ project should be rewritten.

---

## Key Takeaways

- Ownership (Rust) and RAII (C++) both give deterministic, scope-based cleanup — Rust's version is enforced by the compiler for every reference, not just opt-in smart-pointer types
- The borrow checker rejects iterator/reference invalidation bugs at compile time that C++ compiles cleanly and only surfaces at runtime
- Safe Rust eliminates memory UB and data races by construction; `unsafe` Rust re-admits the same risks C++ has by default, but only inside an explicit, greppable block
- The dangling-reference demo: C++ compiles it with at most a warning and it's UB at runtime; Rust rejects it with `error[E0106]` (and `E0515` if you try to work around it) — a hard compile error, not a warning
- Both languages deliver genuine zero-cost abstractions via LLVM and monomorphization — rough performance parity; the real difference is what each compiler lets you ship
- `Result<T, E>` makes the error path part of a function's type signature; C++ exceptions are invisible at the call site unless you already know to look
- Cargo is one tool for build, test, deps, docs, format, and lint; C++ assembles the same capabilities from several independently maintained tools
- Rust moves are the enforced default — using a moved-from value is a compile error; C++ moves are opt-in via `std::move` and a moved-from object is still legal (if unspecified) to use

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `error[E0106]: missing lifetime specifier` | A function returns a reference (`&T`) without stating how long it's valid for | Add a lifetime parameter if one truly exists, or return an owned value instead |
| `error[E0515]: cannot return value referencing local variable` | A function returns a reference to data owned by that function's own stack frame | Return an owned value (`T`, not `&T`) — there is no lifetime that fixes this |
| `error[E0502]: cannot borrow ... as mutable because it is also borrowed as immutable` | An existing shared reference is still alive when a mutable borrow is attempted | Narrow the shared reference's scope, or restructure so the borrows don't overlap |
| `error[E0382]: borrow of moved value` | A non-`Copy` value was used after being moved into a new binding or passed by value | Clone before the move (`.clone()`) if you need both, or restructure to avoid the move |
| `warning: control reaches end of non-void function [-Wreturn-type]` (g++) | A C++ function with a non-`void` return type has a code path that falls off the end without returning | Add an explicit `return` on every path, or make the missing case impossible |
| `Segmentation fault (core dumped)` | Dereferencing a dangling, null, or otherwise invalid pointer in C++ at runtime | Rebuild with AddressSanitizer (`-fsanitize=address`) to localize it; in new code, prefer RAII types over raw pointers |

---

## Further Reading

- doc.rust-lang.org/book/ch04-00-understanding-ownership.html — The Rust Book, Chapter 4: ownership, borrowing, and lifetimes
- doc.rust-lang.org/nomicon — The Rustonomicon: what `unsafe` actually permits and where UB can creep back in
- en.cppreference.com/w/cpp/language/raii — cppreference's RAII reference, the canonical description of C++'s idiom
- doc.rust-lang.org/error_codes/E0106.html and E0515.html — official explanations for the two compiler errors shown in this episode's demo
- Episode 9: Rust with a C Library — `extern "C"` blocks and the C ABI, `#[repr(C)]` for C-compatible struct layout, calling a hand-written C library from Rust via the `cc` crate and `build.rs`, `CStr`/`CString` for string interop, and exposing Rust functions to C with `#[no_mangle]` and a `cdylib`
