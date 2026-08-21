# Episode 12 — The Rust Standard Library: A Tour

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–11 (this episode is a capstone tour of `std` modules not yet covered)

---

## Episode Overview

Eleven episodes in, you've written `println!`, `Vec<T>`, `HashMap<K, V>`, `Option`, `Result`, `Rc<RefCell<T>>`, and dozens of `&str` parameters without ever asking where they live. They all live in `std` — Rust's standard library — and you've been using a fraction of it. This episode is a tour, not a deep dive: the goal isn't mastering any one module, it's knowing *what's in there* so you stop reaching for a crate when the standard library already solves the problem. By the end of this episode you will know your way around `std::env` for command-line arguments and environment variables, `std::fs` for reading and writing files, `std::io` for the traits that make all of Rust's I/O composable, `std::path` for cross-platform file paths, `std::time` for measuring elapsed time and reading the clock, and `std::process` for running external commands — and you will have finally gotten the precise, under-the-hood explanation of `String` vs `&str` that every earlier episode used but never stopped to justify. The demo is a small command-line tool, "file stats," built entirely from `std` with zero external crates: it reads a file path from the command line, reads the file, times the read, and prints line and byte counts.

---

## Section 1: `std::env` — Arguments and Environment Variables

Every program that reads command-line input or configuration touches `std::env` sooner or later.

**`env::args()`** returns an iterator of `String` — one per command-line argument, including the program's own path:

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("program name: {}", args[0]);
    println!("argument count: {}", args.len());
    for (i, arg) in args.iter().enumerate() {
        println!("  args[{i}] = {arg}");
    }
}
```

`args[0]` is **always** the path the program was invoked with — it is not one of "your" arguments. This trips up anyone porting a script from a language where the argument list starts at the first real argument. Because `args()` is an iterator, you can `.skip(1)` to get just the user-supplied arguments, or `.collect()` into a `Vec<String>` as above when you need indexing or a length check.

**`env::var("NAME")`** reads a single environment variable and returns `Result<String, VarError>`:

```rust
use std::env;

match env::var("HOME") {
    Ok(path)  => println!("HOME is set to {path}"),
    Err(e)    => println!("HOME is not set: {e}"),
}
```

`VarError` has two variants: `NotPresent` (the variable doesn't exist) and `NotUnicode` (it exists but isn't valid UTF-8). Returning a `Result` instead of panicking or returning an empty string is deliberate — a missing environment variable is exactly the kind of expected, recoverable failure Episode 6 covered, and `std` treats it that way consistently.

### Compare to Python and C++

```python
# Python
import sys, os
print(sys.argv[0])        # program name
print(sys.argv[1:])       # the actual arguments
print(os.environ.get("HOME"))
```

```cpp
// C++
int main(int argc, char* argv[]) {
    std::cout << argv[0] << "\n";      // program name
    for (int i = 1; i < argc; i++) {
        std::cout << argv[i] << "\n";
    }
    const char* home = std::getenv("HOME");  // nullptr if unset
}
```

Rust's `env::args()` plays the same role as Python's `sys.argv` and C++'s `argc`/`argv`, but with two differences worth calling out: it's an iterator rather than a raw array (so it composes with `.skip()`, `.map()`, `.collect()` the way every other Rust iterator does), and it hands you owned `String`s instead of raw `char*` pointers you have to trust are still valid. `env::var` mirrors `os.environ.get(...)` in spirit but returns a typed `Result` instead of `None` or a null pointer, so the compiler forces you to handle the missing case.

---

## Section 2: `std::fs` — Reading, Writing, and Inspecting Files

`std::fs` is the file-system module: reading, writing, creating directories, and inspecting metadata.

```rust
use std::fs;

// Read an entire file into a String
let contents: String = fs::read_to_string("notes.txt").expect("failed to read file");

// Write a &str or String to a file, creating or truncating it
fs::write("output.txt", "hello from Rust").expect("failed to write file");

// Read raw bytes instead of assuming UTF-8 text
let bytes: Vec<u8> = fs::read("image.png").expect("failed to read file");
```

**`read_to_string`** is the one you'll reach for most — it opens the file, reads it, validates the bytes as UTF-8, and hands you a `String`. If the file isn't valid UTF-8, it returns an `Err` rather than silently producing garbage text.

**`File::open`** and **`File::create`** give you a handle instead of slurping the whole file at once — useful when the file is large or you want to read it incrementally through the `std::io` traits covered next:

```rust
use std::fs::File;
use std::io::Write;

let mut file = File::create("log.txt").expect("failed to create file");
file.write_all(b"first line\n").expect("failed to write");
```

**`fs::metadata`** answers questions about a file without opening it — size, whether it's a directory, and (platform-dependent) permissions and modification time:

```rust
use std::fs;

let meta = fs::metadata("Cargo.toml").expect("failed to stat file");
println!("size: {} bytes", meta.len());
println!("is directory: {}", meta.is_dir());
if let Ok(modified) = meta.modified() {
    println!("last modified: {modified:?}");
}
```

**`fs::create_dir_all`** creates a directory and any missing parent directories, and doesn't error if the directory already exists — the equivalent of `mkdir -p`:

```rust
fs::create_dir_all("output/reports/2026").expect("failed to create directories");
```

Every one of these functions returns `Result`. This is not an accident — it's the same design decision Episode 6 covered in depth: the file system is full of expected failure modes (missing files, permission errors, full disks), and `std` refuses to let you ignore them at the type level. Every `fs` call in this episode either propagates its `Result` with `?` or panics loudly with `.expect(...)` — never silently swallows it.

---

## Section 3: `std::io` — Read, Write, BufRead, and Buffering

`std::fs::File` is only half the story. The other half is `std::io`, which defines the **traits** that make Rust's I/O composable: `Read`, `Write`, and `BufRead`.

```rust
use std::io::{Read, Write};

// Anything implementing Read can fill a buffer of bytes
fn read_some<R: Read>(mut reader: R) -> Vec<u8> {
    let mut buf = Vec::new();
    reader.read_to_end(&mut buf).expect("read failed");
    buf
}

// Anything implementing Write can accept bytes
fn write_some<W: Write>(mut writer: W, data: &[u8]) {
    writer.write_all(data).expect("write failed");
}
```

`fs::File` implements `Read` and `Write`. So does `std::net::TcpStream`. So does `std::io::Stdin`/`Stdout`. This is the same idea as Episode 7's traits section — a function written against `Read` works identically whether the bytes are coming from a file on disk, a socket, or an in-memory buffer, and it doesn't need to know which.

**Why `BufReader`/`BufWriter` exist:** a raw `File` performs one system call per `read`/`write` call, and system calls are expensive relative to memory access. Reading a file one byte, one line, or even one small chunk at a time without buffering means paying that system-call cost over and over. `BufReader` and `BufWriter` wrap another `Read`/`Write` and batch the underlying I/O into larger chunks:

```rust
use std::fs::File;
use std::io::{BufReader, BufRead};

let file = File::open("Cargo.toml").expect("failed to open file");
let reader = BufReader::new(file);

for line in reader.lines() {
    let line = line.expect("failed to read line");
    println!("{line}");
}
```

`BufReader::lines()` is only available because `BufReader` implements `BufRead`, which adds line-oriented and buffer-peeking methods on top of the plain `Read` trait. This is also how you read user input from the terminal:

```rust
use std::io::{self, BufRead};

for line in io::stdin().lines() {
    let line = line.expect("failed to read line from stdin");
    println!("you typed: {line}");
}
```

`io::stdin()` already returns a locked, line-buffered handle, so `io::stdin().lines()` works without wrapping it in a `BufReader` yourself.

---

## Section 4: `std::path` — `Path` vs `PathBuf`

File paths get their own types instead of being plain strings, because a path isn't guaranteed to be valid UTF-8 on every platform and because path manipulation (joining, extracting extensions, walking up to a parent) deserves real methods instead of string splitting.

**`Path`** is a *borrowed* view of a path — a slice, like `&str`. **`PathBuf`** is an *owned*, growable path buffer — like `String`. This is the exact same borrowed/owned split from Section 7, and it's worth naming explicitly here because it's the second place `std` uses the pattern:

| | Borrowed | Owned |
|---|---|---|
| Strings | `&str` | `String` |
| Paths | `&Path` | `PathBuf` |
| Byte slices | `&[u8]` | `Vec<u8>` |

```rust
use std::path::{Path, PathBuf};

let borrowed: &Path = Path::new("src/main.rs");
println!("extension: {:?}", borrowed.extension());   // Some("rs")
println!("file name: {:?}", borrowed.file_name());   // Some("main.rs")
println!("parent: {:?}", borrowed.parent());          // Some("src")

let mut owned: PathBuf = PathBuf::from("output");
owned.push("reports");
owned.push("summary.txt");
println!("{}", owned.display());   // output/reports/summary.txt (or output\reports\summary.txt on Windows)
```

**`.join()`** builds a new path by appending a component, using the correct separator for the current platform automatically — `/` on Linux and macOS, `\` on Windows:

```rust
let base = Path::new("data");
let full = base.join("2026").join("report.csv");
```

You never hardcode a separator; `Path` and `PathBuf` handle that translation so the same code produces a correct path on every platform Rust supports. `.display()` is how you print a `Path` — paths aren't guaranteed to be valid UTF-8 (some platforms allow arbitrary bytes in a filename), so `Path` doesn't implement `Display` directly, and `.display()` gives you a printable wrapper that does its best with whatever bytes are there.

---

## Section 5: `std::time` — `Instant`, `SystemTime`, and `Duration`

`std::time` splits "measuring elapsed time" from "reading the wall clock" into two distinct types, because they answer different questions and have different guarantees.

**`Instant`** is a monotonic clock reading — it only ever moves forward, is not tied to wall-clock time, and is meant for measuring how long something took:

```rust
use std::time::Instant;

let start = Instant::now();
// ... do work ...
let elapsed = start.elapsed();
println!("took {elapsed:.3?}");
```

Because `Instant` is monotonic, it's immune to the system clock being adjusted mid-measurement — NTP sync, daylight saving changes, or a user manually setting the clock will never make an `Instant`-based duration negative or nonsensical.

**`SystemTime`** is the wall clock — it represents an actual point in calendar time and is what you use for timestamps, but it *can* go backwards if the OS clock is adjusted:

```rust
use std::time::SystemTime;

let now = SystemTime::now();
match now.duration_since(std::time::UNIX_EPOCH) {
    Ok(d)  => println!("seconds since epoch: {}", d.as_secs()),
    Err(_) => println!("system clock is set before the Unix epoch"),
}
```

Notice `duration_since` returns a `Result` — that `Err` case exists precisely because the wall clock isn't guaranteed to be monotonic.

| | `Instant` | `SystemTime` |
|---|---|---|
| Answers | "How much time elapsed?" | "What time is it?" |
| Monotonic | Yes — never goes backwards | No — can jump on clock sync |
| Use for | Benchmarks, timeouts, elapsed time | Timestamps, "created at" fields |
| Comparable across runs/machines | No | Yes (roughly) |

**`Duration`** is the value type both of these produce and consume — a span of time, constructed explicitly rather than as a bare number so the unit is always unambiguous:

```rust
use std::time::Duration;

let d1 = Duration::from_secs(5);
let d2 = Duration::from_millis(250);
let d3 = Duration::from_micros(100);
let total = d1 + d2;
println!("{total:?}");   // 5.25s
```

In the demo, `elapsed` timing is nondeterministic by nature — it depends on disk cache state, the OS, and the hardware running it. For a small text file you should expect something on the order of a few hundred microseconds; a large file will take longer. Don't expect the same number twice, even on the same machine.

---

## Section 6: `std::process` — Running External Commands

`std::process::Command` lets a Rust program shell out to another program and capture its output.

```rust
use std::process::Command;

let output = Command::new("ls")
    .arg("-la")
    .output()
    .expect("failed to run ls");

println!("status: {}", output.status);
println!("stdout: {}", String::from_utf8_lossy(&output.stdout));
println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
```

`.arg()` appends one argument at a time (chainable), or use `.args([...])` for several at once. `.output()` runs the command to completion and captures its exit status, stdout, and stderr as `Vec<u8>` — hence `String::from_utf8_lossy` to turn the bytes into a printable string, replacing anything that isn't valid UTF-8 rather than erroring. If you only care about the exit status and want the child's stdout/stderr to pass through to your own terminal, `.status()` is the lighter-weight alternative to `.output()`.

**`std::process::exit(code)`** terminates the current process immediately with the given exit code, without running destructors on the way out:

```rust
if args.len() < 2 {
    eprintln!("Usage: {} <file>", args[0]);
    std::process::exit(1);
}
```

This is the standard way to bail out of a CLI tool early on bad input — print a usage message to stderr, then exit with a nonzero status so shell scripts and CI pipelines can detect the failure. The demo uses exactly this pattern.

---

## Section 7: `String` vs `&str`, Revisited

Every episode since Episode 2 has used `String` and `&str` without stopping to explain precisely what each one is at the memory level. Now that you've seen ownership, `Box`, and `Rc` in Episode 11, that explanation actually means something.

**`String`** is a heap-allocated, growable, owned buffer of bytes guaranteed to be valid UTF-8. Structurally it's three words: a pointer to the heap allocation, a length (how many bytes are currently used), and a capacity (how many bytes are allocated). This is precisely the same shape as `Vec<u8>` — because internally, a `String` *is* a `Vec<u8>` with the extra invariant that its contents are always valid UTF-8 enforced at every mutation point.

**`&str`** is a *borrowed view* into UTF-8 bytes owned by someone else — structurally just two words: a pointer and a length. It never owns the bytes it points at and never allocates. Those bytes might live inside a `String`'s heap buffer, in a `&'static str` string literal baked directly into the compiled binary, or in a slice of either.

```rust
let owned: String = String::from("hello");     // heap-allocated, owns its bytes
let literal: &'static str = "hello";             // lives in the binary itself
let borrowed: &str = &owned[0..3];               // borrows a slice of owned's bytes
let borrowed2: &str = &owned;                    // borrows all of owned's bytes

fn takes_str(s: &str) {
    println!("{s}");
}

takes_str(&owned);     // &String coerces to &str
takes_str(literal);    // already a &str
takes_str(borrowed);   // already a &str
```

| | `String` | `&str` |
|---|---|---|
| Ownership | Owns its data | Borrows someone else's data |
| Location | Heap | Wherever the source data lives (heap, stack, or binary) |
| Structure | Pointer + length + capacity | Pointer + length |
| Growable | Yes (`.push_str`, `.push`) | No |
| Analogous to | `Vec<u8>` | `&[u8]` |

**Why function signatures almost always take `&str`:** a parameter typed `&str` accepts *both* a `&String` (via automatic deref coercion) and a `&str` literal, so the function works with either. A parameter typed `String` would force every caller to hand over an owned, heap-allocated buffer even when the function only needs to read it — an unnecessary allocation and an unnecessary transfer of ownership.

**Why functions almost always return `String`, not `&str`:** a returned `&str` has to borrow from something, and that something has to outlive the caller's use of the return value. Very often the value is built inside the function (formatted, concatenated, computed) and has nothing valid to borrow from once the function returns — so it has to own its own buffer. This is the exact borrow-checker reasoning from Episode 2, now applied specifically to strings.

---

## Section 8: The Demo — `file-stats`, Module by Module

The demo ties every module in this episode together into one small, dependency-free CLI tool:

```rust
use std::env;
use std::fs;
use std::path::Path;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file>", args[0]);
        std::process::exit(1);
    }

    let path = Path::new(&args[1]);
    let start = Instant::now();
    let contents = fs::read_to_string(path).expect("failed to read file");
    let elapsed = start.elapsed();

    let line_count = contents.lines().count();
    let byte_count = contents.len();

    println!("File: {}", path.display());
    println!("Lines: {line_count}");
    println!("Bytes: {byte_count}");
    println!("Read in: {elapsed:.3?}");
}
```

Walking it module by module:

**`env`** — `env::args().collect()` turns the argument iterator into a `Vec<String>` so it can be indexed and its length checked. `args[0]` is the program's own path; `args[1]` is the file the user asked about. If it's missing, `std::process::exit(1)` bails out after printing usage to stderr.

**`path`** — `Path::new(&args[1])` wraps the raw `String` argument as a borrowed `Path`, giving access to `.display()` for printing and setting up for `.extension()`/`.join()` if the tool grew further.

**`time`** — `Instant::now()` before the read, `.elapsed()` after it. This brackets exactly the operation being measured — file I/O — and nothing else, so the reported duration reflects only the read.

**`fs`** — `fs::read_to_string(path)` does the actual work: opens the file, reads every byte, validates UTF-8, and returns a `String`. `.expect("failed to read file")` panics with that message if the file doesn't exist or isn't readable — acceptable here because this is a small CLI tool where a missing file is fatal to the whole run, the same judgment call Episode 6 discussed for `unwrap`/`expect`.

**Back to plain `String` methods** — `contents.lines().count()` counts newline-separated lines without allocating a `Vec`; `contents.len()` returns the byte length (not the character count — for pure ASCII text they're the same, but it's worth remembering `len()` on a `String` is always bytes).

Run it with:

```bash
cargo run -- Cargo.toml
```

The output shape looks like this (the exact numbers depend on whatever file you point it at):

```
File: Cargo.toml
Lines: 4
Bytes: 88
Read in: 123.456µs
```

Point it at a larger file and `Read in:` grows accordingly — a few hundred microseconds for a small text file, more for anything larger; the number will differ every time you run it because it depends on disk cache state, the OS scheduler, and the machine, not on the code.

---

## Section 9: Where `std` Ends and crates.io Begins

`std` deliberately does *not* include an async runtime, an HTTP client, JSON support, regular expressions, or random number generation. Episode 7 reached for `tokio` for async and `serde` for JSON precisely because `std` stops short of them — and that's by design, not an oversight.

| Need | `std` has it? | Reach for |
|---|---|---|
| Files, paths, env vars, processes | Yes | — |
| Collections, iterators, `Result`/`Option` | Yes | — |
| Async runtime (executors, `tokio::spawn`) | No | `tokio`, `async-std` |
| HTTP client/server | No | `reqwest`, `axum`, `hyper` |
| JSON/serialization | No | `serde`, `serde_json` |
| Regular expressions | No | `regex` |
| Random numbers | No | `rand` |
| Derived error boilerplate | No | `thiserror`, `anyhow` |

The reasoning is stability. Everything in `std` ships with the compiler and carries Rust's backward-compatibility guarantee — once something is stabilized, it effectively can't change in a breaking way, ever. An async runtime's design is still an active area of debate (work-stealing vs. single-threaded, `io_uring` vs. epoll); a JSON library's ideal API shifts as the ecosystem learns. Baking either into `std` would freeze today's best guess into the language forever. By keeping `std` to primitives — files, strings, collections, threads, time — and letting crates.io compete on everything built on top of them, the ecosystem can iterate, deprecate, and replace libraries at its own pace, without waiting for a new Rust release or being stuck with a design mistake permanently.

That's the shape of the whole standard library, and a fitting note to close the series on: `std` gives you a reliable 80% — the parts unlikely to ever need to change — and crates.io gives you the other 20%, built by people free to experiment because they aren't bound by the same permanence.

---

## Key Takeaways

- `env::args()` returns an iterator of `String`; `args[0]` is always the program path, not a user argument
- `env::var("NAME")` returns `Result<String, VarError>` — a missing environment variable is a recoverable error, not a crash
- `fs::read_to_string`, `fs::write`, and `fs::metadata` all return `Result` — file I/O is exactly the "expected failure" case Episode 6 covers
- `Read`, `Write`, and `BufRead` are traits — `File`, `TcpStream`, and `Stdin` all implement them, so I/O code is reusable across sources
- `BufReader`/`BufWriter` batch small reads/writes into fewer system calls — use them for line-by-line or repeated small I/O
- `Path` (borrowed) and `PathBuf` (owned) mirror `&str`/`String` exactly; `.join()` handles the platform's path separator for you
- `Instant` measures elapsed time and never goes backwards; `SystemTime` is the wall clock and can jump on clock sync
- `Command::new(...).arg(...).output()` runs an external program and captures its stdout, stderr, and exit status
- `String` is an owned, heap-allocated, growable UTF-8 buffer (like `Vec<u8>`); `&str` is a borrowed UTF-8 view (pointer + length)
- `std` covers primitives; crates.io covers async, HTTP, JSON, regex, and randomness — by design, so the ecosystem can move faster than `std`'s stability guarantee allows

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `thread 'main' panicked at ... failed to read file: Os { code: 2, kind: NotFound, message: "No such file or directory" }` | `fs::read_to_string` called on a path that doesn't exist | Check the path is correct and relative to the current working directory; handle with `match`/`?` instead of `.expect()` in real code |
| `index out of bounds: the len is 1 but the index is 1` | Accessed `args[1]` when no argument was passed on the command line | Check `args.len()` before indexing, as the demo does |
| `the trait bound \`Path: Sized\` is not satisfied` (or similar) | Tried to pass `Path` by value instead of `&Path` | `Path` is unsized (a slice type) — always use it behind a reference, `&Path`, never by value |
| `cannot move out of \`s\` because it is borrowed` | Tried to move a `String` while a `&str` borrowed from it was still in scope | Reorder so the borrow ends before the move, or `.clone()` the `String` |
| `stream did not contain valid UTF-8` | `fs::read_to_string` on a binary file, or a file in a non-UTF-8 encoding | Use `fs::read` to get raw `Vec<u8>` instead, or convert the encoding first |
| `program not found` / `Os { code: 2, ... }` from `Command::new(...).output()` | The external program isn't on `PATH`, or the name is wrong for the platform (`ls` doesn't exist on Windows by default) | Verify the binary is installed and on `PATH`; use a platform-appropriate command |

---

## Further Reading

- doc.rust-lang.org/std/index.html — the full `std` module index, organized by category
- doc.rust-lang.org/book/ch12-00-an-io-project.html — The Rust Book's I/O project chapter, which builds a small CLI tool much like this episode's demo
- doc.rust-lang.org/std/path/struct.Path.html — the full `Path`/`PathBuf` API reference
- This is the last episode in **Rust from Scratch**. For what to build next — a CLI tool with `clap`, a web API with `axum`, a database layer with `sqlx` — see Episode 7's "Where to Go Next" section, or the full repo overview at `VIDEO_SERIES_PLAN.md`.
