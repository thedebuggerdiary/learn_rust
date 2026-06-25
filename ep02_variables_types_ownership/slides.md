---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Variables, Types & Ownership
### Episode 2 — Rust from Scratch
**The Debugger Diary**

---

# `let` vs `let mut`

```rust
let name = "Alice";      // immutable — cannot be reassigned
let mut age = 30;        // mutable — can be reassigned

age = 31;                // fine
name = "Bob";            // compile error: cannot assign twice to immutable variable
```

**Rust variables are immutable by default.**

This is the opposite of most languages. You must explicitly opt into mutability with `mut`. The compiler prevents accidental mutation — no defensive copies needed.

---

# Type Inference

Rust is statically typed — but you rarely write the type.

```rust
let count   = 42;          // i32
let ratio   = 3.14;        // f64
let flag    = true;        // bool
let letter  = 'R';         // char
let name    = "Rust";      // &str
```

Write the type explicitly when needed:
```rust
let big: i64 = 10_000_000_000;
let small: u8 = 255;
let pi: f32   = 3.14;
```

Underscores in numeric literals are ignored: `1_000_000 == 1000000`.

---

# Scalar Types

| Type | Description | Example |
|---|---|---|
| `i8`–`i128`, `isize` | Signed integers | `-42_i32` |
| `u8`–`u128`, `usize` | Unsigned integers | `255_u8` |
| `f32`, `f64` | Floating point | `3.14_f64` |
| `bool` | Boolean | `true` / `false` |
| `char` | Unicode scalar value (4 bytes) | `'R'` |

`isize`/`usize` match the pointer width of the platform (64-bit on modern systems). Use `usize` for collection indices.

---

# Compound Types: Tuples & Arrays

```rust
// Tuple — fixed length, mixed types
let point: (i32, i32) = (10, 20);
let (x, y) = point;          // destructuring
println!("{x}, {y}");        // 10, 20
println!("{}", point.0);     // 10 — index access

// Array — fixed length, same type
let days: [&str; 3] = ["Mon", "Tue", "Wed"];
println!("{}", days[0]);     // Mon
println!("{}", days.len());  // 3
```

Arrays live on the stack. Their length is part of the type — `[i32; 3]` and `[i32; 4]` are different types.

---

# Ownership — The Three Rules

Rust's memory model rests on three rules the compiler enforces:

1. **Each value has exactly one owner**
2. **There can only be one owner at a time**
3. **When the owner goes out of scope, the value is dropped**

```rust
{
    let s = String::from("hello");  // s is the owner
    // ... use s ...
}                                   // s goes out of scope
                                    // memory is freed automatically — no GC, no free()
```

No garbage collector. No manual `free`. The compiler inserts the deallocation.

---

# Move Semantics (Heap Types)

```rust
let s1 = String::from("hello");
let s2 = s1;           // s1 is MOVED into s2

println!("{s1}");      // compile error: value borrowed after move
println!("{s2}");      // fine
```

`String` is a heap-allocated type. Assigning `s2 = s1` **moves** ownership. After the move, `s1` is invalid — the compiler prevents you from using it.

To keep both, **clone** (explicit deep copy):
```rust
let s1 = String::from("hello");
let s2 = s1.clone();
println!("{s1} {s2}");  // both valid
```

---

# Copy Types (Stack Scalars)

```rust
let x = 5;
let y = x;             // x is COPIED — not moved
println!("{x} {y}");   // both valid: 5 5
```

Types that implement the `Copy` trait are **silently duplicated** on assignment. No move happens.

**Copy types:** `i32`, `u64`, `f64`, `bool`, `char`, tuples of Copy types, arrays of Copy types.

**Non-copy types:** `String`, `Vec<T>`, `Box<T>`, any heap-allocated type.

---

# Borrowing & References

To use a value without taking ownership, **borrow** it with `&`:

```rust
fn print_len(s: &String) {
    println!("Length: {}", s.len());
}

let s = String::from("hello");
print_len(&s);          // lend s to the function
println!("{s}");        // s still valid here
```

A reference (`&String`) is a pointer to the owner. It does not own the data — the owner is not dropped when the reference goes away.

---

# Mutable References

```rust
fn shout(s: &mut String) {
    s.push_str("!!!");
}

let mut greeting = String::from("hello");
shout(&mut greeting);
println!("{greeting}");  // hello!!!
```

**The exclusive rule:** at any given point you can have **either**:
- Any number of immutable references (`&T`), **or**
- Exactly **one** mutable reference (`&mut T`)

Never both at the same time. This is how Rust prevents data races at compile time.

---

# `String` vs `&str`

```rust
let s1: &str    = "hello";          // string slice — points into static memory
let s2: String  = String::from("hello");  // heap-allocated, growable

// &str is a view; String is an owned value
let s3: &str = &s2;                 // borrow a String as a &str slice
```

| | `&str` | `String` |
|---|---|---|
| Ownership | Borrowed view | Owned |
| Allocation | Stack / static | Heap |
| Mutable | No | Yes (if `mut`) |
| Use for | Function parameters, literals | Building/owning strings |

**Rule of thumb:** prefer `&str` in function signatures; use `String` when you need to own or modify.

---

# Slices

A slice is a view into a contiguous sequence — works on strings and arrays.

```rust
let s = String::from("hello world");
let hello = &s[0..5];    // &str slice
let world = &s[6..11];
println!("{hello} {world}");   // hello world

let nums = [10, 20, 30, 40, 50];
let mid: &[i32] = &nums[1..4];  // [20, 30, 40]
println!("{:?}", mid);
```

Slices do not copy data — they borrow a reference to part of the original.

---

# Key Takeaways

- Variables are **immutable by default** — add `mut` to allow reassignment
- Type inference works for most bindings — write the type when it aids clarity
- **3 ownership rules:** one owner, one at a time, dropped when out of scope
- Heap types are **moved** on assignment; stack scalars are **copied**
- `.clone()` for an explicit deep copy of heap data
- `&T` borrows without taking ownership; `&mut T` borrows for mutation
- **One mutable reference or many immutable** — never both
- `&str` for string views; `String` for owned heap strings

---

# What's Next — Episode 3

**Functions & Closures**

- `fn` — parameters, return types, type annotations
- Expressions vs statements — how Rust returns values
- Closures `|x| x * 2` — anonymous functions
- Capturing the environment — by reference and by value
- `Fn`, `FnMut`, `FnOnce` — the closure trait family
- Higher-order functions — passing and returning closures

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
