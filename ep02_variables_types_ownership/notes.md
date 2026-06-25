# Episode 2 — Variables, Types & Ownership

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episode 1 — Setup & Hello World

---

## Episode Overview

This is the most conceptually dense episode in the series. Ownership is the feature that separates Rust from every other mainstream language. Once you understand it, the rest of Rust falls into place. By the end of this episode you will understand how Rust manages memory without a GC, why move semantics exist, and how to use references and slices to borrow data safely.

---

## Section 1: let and let mut

In Rust, all bindings are immutable by default.

```rust
let name = "Alice";
let mut age = 30;
```

Trying to reassign an immutable binding is a compile error:

```rust
let x = 5;
x = 6;  // error[E0384]: cannot assign twice to immutable variable `x`
```

This is intentional. Most variables in a program are set once and read many times. Making immutability the default means the compiler can warn you when you mutate something you probably didn't mean to, and it gives the optimizer more information to work with.

To allow reassignment, add `mut`:

```rust
let mut count = 0;
count += 1;
count += 1;
println!("{count}");  // 2
```

**Shadowing** — a different feature from mutation:

```rust
let x = 5;
let x = x + 1;   // new binding shadows the old one
let x = x * 2;
println!("{x}");  // 12
```

Shadowing lets you reuse a name with a new type or value without declaring it mutable. The old binding still exists until the new one is introduced.

---

## Section 2: Type Inference

Rust's compiler infers types from the initial value. You rarely need to write the type explicitly.

```rust
let count   = 42;       // i32 (default integer type)
let ratio   = 3.14;     // f64 (default float type)
let flag    = true;     // bool
let letter  = 'R';      // char
let name    = "Rust";   // &str
```

Write the type explicitly when:
- The default type is not what you want (`i64` instead of `i32`)
- The compiler cannot infer the type from context (e.g., calling `.collect()`)
- It makes the code clearer for a reader

```rust
let big: i64         = 10_000_000_000;
let small: u8        = 255;
let precise: f32     = 3.14159;
let ids: Vec<u64>    = Vec::new();   // compiler needs the type here
```

Underscores in numeric literals are purely visual separators and are ignored by the compiler: `1_000_000 == 1000000`.

---

## Section 3: Scalar Types

Rust has four scalar type categories.

### Integers

| Signed | Unsigned | Size |
|---|---|---|
| `i8` | `u8` | 8-bit |
| `i16` | `u16` | 16-bit |
| `i32` | `u32` | 32-bit (default integer) |
| `i64` | `u64` | 64-bit |
| `i128` | `u128` | 128-bit |
| `isize` | `usize` | Platform pointer width |

The default integer type is `i32`. Use `u8` for byte values, `usize` for collection indices, `i64`/`u64` when you need larger ranges.

Integer overflow in debug builds causes a **panic** (crash). In release builds it wraps silently. If you want explicit wrapping behavior use methods like `.wrapping_add()`.

### Floating Point

```rust
let x: f64 = 3.14;   // 64-bit, the default
let y: f32 = 3.14;   // 32-bit, less precision
```

The default float type is `f64`. Use `f32` only when GPU compatibility or memory layout requires it.

### Boolean

```rust
let t: bool = true;
let f: bool = false;
```

### Character

```rust
let c: char = 'R';
let emoji: char = '🦀';   // Rust chars are Unicode scalar values — 4 bytes
```

Note: `char` is not the same as a single-byte ASCII character. A `char` is always 4 bytes. Strings (`&str`, `String`) store text as UTF-8, which is variable-width.

---

## Section 4: Compound Types — Tuples and Arrays

### Tuples

A tuple groups values of different types into one value. The length and types are fixed at declaration.

```rust
let point: (i32, i32) = (10, 20);

// Index access via .0, .1, ...
println!("{}", point.0);   // 10
println!("{}", point.1);   // 20

// Destructuring
let (x, y) = point;
println!("{x}, {y}");      // 10, 20

// Mixed types
let record: (&str, i32, bool) = ("Alice", 30, true);
let (name, age, active) = record;
```

The unit type `()` is an empty tuple. It is the implicit return type of functions that don't return a value, and the value of expressions that are used as statements.

### Arrays

An array holds a fixed number of elements of the same type. The length is part of the type signature.

```rust
let days: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
println!("{}", days[0]);      // Mon
println!("{}", days.len());   // 7

// Repeat syntax — 5 elements all set to 0
let zeros: [i32; 5] = [0; 5];
println!("{:?}", zeros);   // [0, 0, 0, 0, 0]
```

Arrays live entirely on the stack. If you need a collection that can grow, use `Vec<T>` (covered in Episode 5). If you try to access `days[10]` on a 7-element array, Rust panics at runtime with a bounds check — it does not silently read garbage memory like C would.

---

## Section 5: The Three Ownership Rules

Ownership is Rust's mechanism for managing memory without a garbage collector. Three rules define it:

1. **Each value in Rust has an owner.**
2. **There can only be one owner at a time.**
3. **When the owner goes out of scope, the value is dropped.**

```rust
fn main() {
    let s = String::from("hello");   // s is the owner of the String data on the heap
    println!("{s}");
}   // s goes out of scope here — Rust inserts a call to drop(), freeing the heap memory
```

There is no `free()` call in the source code, and no GC running in the background. The compiler tracks exactly when ownership ends and inserts the deallocation automatically.

---

## Section 6: Move Semantics

When you assign a heap-allocated value to a new variable, ownership is **moved**.

```rust
let s1 = String::from("hello");
let s2 = s1;   // ownership of the String data moves from s1 to s2
```

After the move, `s1` is no longer valid:

```rust
println!("{s1}");   // error[E0382]: borrow of moved value: `s1`
println!("{s2}");   // fine
```

**Why?** A `String` is made up of a pointer to heap data, a length, and a capacity — stored on the stack. If Rust let both `s1` and `s2` exist after assignment, both would point to the same heap memory. When one goes out of scope it would free the memory; when the other goes out of scope it would free it again — a double-free, which is undefined behavior in C. Rust prevents this by making the move explicit and invalidating the source.

### Clone — explicit deep copy

To keep both, call `.clone()`. This performs a full deep copy of the heap data:

```rust
let s1 = String::from("hello");
let s2 = s1.clone();   // allocates new heap memory and copies the data
println!("{s1} {s2}"); // both valid
```

`.clone()` is intentionally verbose — heap allocation is not free, and Rust wants that cost to be visible in the code.

### Move into a function

Moving also happens when you pass a value to a function:

```rust
fn takes_ownership(s: String) {
    println!("{s}");
}   // s is dropped here

let s = String::from("hello");
takes_ownership(s);
println!("{s}");   // error — s was moved into the function
```

---

## Section 7: Copy Types

Types that are entirely stack-allocated and trivially copyable implement the `Copy` trait. Assignment of a `Copy` type silently duplicates the value — no move happens.

```rust
let x = 5;
let y = x;       // x is copied — x is still valid
println!("{x} {y}");  // 5 5
```

**Types that implement `Copy`:**
- All integer types (`i32`, `u64`, `usize`, …)
- Floating point types (`f32`, `f64`)
- `bool`
- `char`
- Tuples where every element is `Copy`
- Arrays where the element type is `Copy`

**Types that do NOT implement `Copy`:**
- `String` (heap-allocated)
- `Vec<T>` (heap-allocated)
- `Box<T>` (heap pointer)
- Any type that contains a non-`Copy` field

You cannot manually implement `Copy` for a type that contains heap data.

---

## Section 8: References and Borrowing

Sometimes you want to let a function use a value without giving up ownership. The solution is to **borrow** it using a reference.

```rust
fn print_len(s: &String) {
    println!("Length: {}", s.len());
}

let s = String::from("hello");
print_len(&s);          // pass a reference — s is borrowed, not moved
println!("{s}");        // s is still valid here
```

`&String` is an immutable reference. It is a pointer to the owner. The function can read through the reference but cannot modify the data or take ownership. When the reference goes out of scope at the end of `print_len`, nothing is dropped — the owner `s` is still alive.

This is called **borrowing**: you lend the value temporarily without transferring ownership.

### Why &str instead of &String?

In practice, functions that only need to read a string should accept `&str` rather than `&String`. A `&String` coerces to `&str` automatically, but a string literal (`"hello"`) cannot be passed to a function expecting `&String` without allocation. Using `&str` makes the function accept both:

```rust
fn print_len(s: &str) {            // accepts &str and &String
    println!("Length: {}", s.len());
}

print_len("literal");              // &str literal — works
print_len(&String::from("owned")); // &String coerces — works
```

---

## Section 9: Mutable References

To allow a function to modify borrowed data, pass a mutable reference with `&mut`:

```rust
fn shout(s: &mut String) {
    s.push_str("!!!");
}

let mut greeting = String::from("hello");
shout(&mut greeting);
println!("{greeting}");   // hello!!!
```

Both the binding (`mut greeting`) and the reference (`&mut greeting`) must be declared mutable.

### The exclusive borrow rule

Rust enforces a critical constraint: **at any point in time, you can have either one mutable reference OR any number of immutable references — but never both simultaneously.**

```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;      // fine — multiple immutable references are allowed
let r3 = &mut s;  // error — cannot borrow s as mutable while it is borrowed as immutable
```

This rule is what prevents data races at compile time. A data race requires two concurrent accesses where at least one is a write. Rust's borrow checker makes that structurally impossible.

---

## Section 10: String vs &str

Two string types appear constantly in Rust. Understanding the difference is essential.

```rust
let s1: &str    = "hello";                 // string slice — a view
let s2: String  = String::from("hello");   // owned heap string
```

| | `&str` | `String` |
|---|---|---|
| What it is | A reference to a slice of UTF-8 bytes | An owned, heap-allocated UTF-8 string |
| Allocation | None (points into static memory or a String) | Heap |
| Mutable | No | Yes (if `mut`) |
| Typical use | Function parameters, string literals | Building, owning, or modifying strings |

You can borrow a `String` as a `&str`:

```rust
let owned: String = String::from("hello");
let view: &str    = &owned;     // or: &owned[..] for an explicit slice
```

You can create an owned `String` from a `&str`:

```rust
let s: &str    = "hello";
let owned      = s.to_string();
let also_owned = String::from(s);
```

---

## Section 11: Slices

A slice is a reference to a contiguous portion of a collection. It does not own the data — it borrows a view of part of it.

### String slices

```rust
let s = String::from("hello world");

let hello: &str = &s[0..5];    // bytes 0 through 4 (exclusive end)
let world: &str = &s[6..11];
let all:   &str = &s[..];      // entire string as a &str

println!("{hello} {world}");   // hello world
```

String slices use byte indices. Slicing in the middle of a multi-byte character causes a panic — always slice on character boundaries.

### Array slices

```rust
let a = [10, 20, 30, 40, 50];
let mid: &[i32] = &a[1..4];    // [20, 30, 40]

println!("{:?}", mid);
println!("{}", mid.len());      // 3
```

`&[i32]` is a slice of integers — a fat pointer (pointer + length). Functions that accept `&[T]` work on both arrays and `Vec<T>`.

---

## Key Takeaways

- Variables are immutable by default — `let mut` to opt into mutation
- Type inference handles most bindings; annotate when clarity demands it
- **Three ownership rules:** one owner, one at a time, dropped when out of scope
- Heap types are **moved** on assignment — source is invalidated
- `.clone()` for an explicit deep copy
- Stack scalars implement `Copy` — assignment duplicates without moving
- `&T` — immutable borrow; `&mut T` — mutable borrow
- **Exclusive borrow rule:** one `&mut` OR many `&` — never both
- `&str` for string views; `String` for owned heap strings
- Slices (`&[T]`, `&str`) are non-owning views into sequences

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `cannot assign twice to immutable variable` | Reassigning a `let` binding | Add `mut`: `let mut x = ...` |
| `borrow of moved value` | Using a variable after it was moved | Use `.clone()` or restructure to borrow instead of move |
| `cannot move out of ... which is behind a shared reference` | Trying to move a value through a `&T` reference | Clone the value, or restructure to avoid moving |
| `cannot borrow as mutable because it is not declared as mutable` | Passing `&mut x` where `x` is immutable | Declare as `let mut x = ...` |
| `cannot borrow as mutable more than once at a time` | Two `&mut` references exist simultaneously | End the first borrow before creating the second |
| `index out of bounds` | Accessing `a[n]` where `n >= a.len()` | Check length before indexing, or use `.get(n)` which returns `Option` |

---

## Further Reading

- doc.rust-lang.org/book/ch03-00-common-programming-concepts.html — variables, types, functions
- doc.rust-lang.org/book/ch04-00-understanding-ownership.html — ownership, borrowing, slices
- doc.rust-lang.org/reference/types.html — full type reference
- Episode 3: Functions & Closures — fn, closures, Fn/FnMut/FnOnce
