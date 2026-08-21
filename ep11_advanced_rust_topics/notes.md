# Episode 11 — Advanced Rust: Lifetimes, Smart Pointers & Unsafe

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–7, especially Episode 2 (ownership & borrowing) and Episode 4 (structs & enums)

---

## Episode Overview

By the end of this episode you will understand the toolkit Rust reserves for the situations its default ownership model doesn't cleanly cover: explicit lifetime annotations, the smart pointer family (`Box<T>`, `Rc<T>`, `Arc<T>`), interior mutability (`RefCell<T>`, `Mutex<T>`), the `unsafe` keyword and raw pointers, and declarative macros with `macro_rules!`. The demo builds a shared, mutable tree structure with `Rc<RefCell<Node>>`, then ports the same "shared mutable state" idea to a multi-threaded counter using `Arc<Mutex<i32>>` and `std::thread`. These are the tools you reach for once you're past "learning Rust syntax" and into writing library code or sharing state across ownership boundaries that `&`/`&mut` alone can't express.

---

## Section 1: Why This Episode Exists

Every episode so far has worked within Rust's default model: one owner per value, borrows checked at compile time, and lifetimes inferred silently by the compiler. That model covers the overwhelming majority of application code. It does not cover everything.

Three situations break it:

- **A struct needs to hold a reference.** The compiler can't always infer how long that reference is valid relative to the struct — you have to say so explicitly, with a lifetime parameter.
- **A value needs more than one owner.** Trees where a node is reachable from multiple parents, caches, observer lists — the "exactly one owner" rule doesn't fit. `Rc<T>` and `Arc<T>` relax it.
- **Something needs to be mutated through a shared, immutable-looking reference.** `RefCell<T>` and `Mutex<T>` move the borrow check from compile time to run time so this becomes possible.

And underneath all of it, `unsafe` is the escape hatch the standard library itself uses to build these safe abstractions in the first place — `Rc`, `Vec`, `Mutex`, all of it is implemented with `unsafe` code inside a safe API. This episode is about understanding that boundary, not about writing risky code casually.

We'll close with `macro_rules!`, which is unrelated to memory management but belongs in the same "past the basics" bucket — it's how you reduce repetition in your own code the way `vec!` and `println!` do in the standard library.

---

## Section 2: Lifetimes Beyond Elision

Episodes 2 and 3 touched lifetimes only through the **elision rules** — the compiler's three heuristics for inferring lifetimes on function signatures without you writing them out:

1. Each elided lifetime in the parameters gets its own lifetime parameter.
2. If there's exactly one input lifetime, it's assigned to all elided output lifetimes.
3. If one of the parameters is `&self` or `&mut self`, its lifetime is assigned to all elided output lifetimes.

These rules are why `fn first(s: &str) -> &str` compiles without you ever writing `<'a>` — rule 2 fills it in for you. Elision covers function signatures. It does **not** cover structs.

A struct that holds a reference has to name that reference's lifetime explicitly, because the compiler needs to guarantee the struct never outlives the data it points at:

```rust
struct Highlighter<'a> {
    text: &'a str,
}

impl<'a> Highlighter<'a> {
    fn first_word(&self) -> &str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}

fn demo_lifetimes() {
    let sentence = String::from("the quick brown fox");
    let highlighter = Highlighter { text: &sentence };
    println!("first word: {}", highlighter.first_word());
}
```

```
first word: the
```

**`struct Highlighter<'a>`**
Declares a generic lifetime parameter `'a`, exactly like `<T>` declares a generic type parameter. `'a` is a placeholder for "however long the reference in `text` is valid."

**`text: &'a str`**
This field is a reference, and it's tagged with `'a`. It reads as: "a `Highlighter` cannot outlive the string slice its `text` field borrows from." If you tried to construct a `Highlighter` and then let `sentence` go out of scope while the `Highlighter` was still alive, the borrow checker would reject the program — that's the entire point of the annotation.

**`impl<'a> Highlighter<'a>`**
The `impl` block declares the same lifetime parameter and threads it through so methods can be defined against `Highlighter<'a>` for any `'a`.

**Why the compiler needs this spelled out:** with a plain function, elision rule 2 (one input reference → that lifetime flows to the output) or rule 3 (`&self`'s lifetime flows to the output) usually gives the compiler enough information. A struct has no equivalent "one input" to infer from — the reference lives inside the struct indefinitely, so you have to name its relationship to the struct's own lifetime up front. This is conceptually the same problem C++ solves at runtime with a dangling-pointer bug (or doesn't solve at all) — Rust makes you state the relationship so it can check it at compile time instead.

---

## Section 3: `Box<T>` — Heap Allocation & Recursive Types

`Box<T>` is the simplest smart pointer: it allocates `T` on the heap and gives you single, exclusive ownership of it through a pointer-sized value on the stack. No reference counting, no runtime checks — a `Box<T>` costs exactly one heap allocation and behaves like ordinary ownership everywhere else (moves, drops, and dereferences all work the way they would for an owned `T`).

**The motivating case is a recursive type.** Consider a classic linked-list-style enum:

```rust
enum List {
    Cons(i32, List),
    Nil,
}
```

This does not compile:

```
error[E0072]: recursive type `List` has infinite size
 --> src/main.rs:1:1
  |
1 | enum List {
  | ^^^^^^^^^ recursive type has infinite size
2 |     Cons(i32, List),
  |               ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

Rust needs to know the exact size of `List` at compile time to lay it out in memory. But `List` contains a `List`, which contains a `List`, and so on — the compiler can't compute a finite size. A `Box<List>` breaks the cycle: a `Box` is always pointer-sized (8 bytes on a 64-bit target) regardless of what it points to, so `Cons(i32, Box<List>)` has a fixed, known size even though the `List` it points to might be arbitrarily deep.

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn sum_list(list: &List) -> i32 {
    match list {
        Cons(value, next) => *value + sum_list(next),
        Nil => 0,
    }
}

fn demo_box() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("cons list sum: {}", sum_list(&list));
}
```

```
cons list sum: 6
```

**`Box::new(Cons(2, ...))`**
Moves the `Cons(2, ...)` value onto the heap and returns a `Box<List>` pointing at it. Each nested `Cons` is its own heap allocation.

**`sum_list(next)` where `next: &Box<List>`**
`sum_list` expects `&List`. This works without an explicit `.as_ref()` or `*` because of **deref coercion**: Rust automatically converts `&Box<List>` to `&List` at the function-call site, since `Box<T>` implements `Deref<Target = T>`.

**Cost:** a `Box<T>` is one heap allocation on creation and one deallocation when it's dropped — nothing else. There's no refcount to update, no runtime borrow check. If you only need single ownership and heap indirection (recursive types, large values you don't want to copy, trait objects like `Box<dyn Trait>`), `Box<T>` is the right — and cheapest — tool.

---

## Section 4: `Rc<T>` — Shared Ownership, Single Thread

`Box<T>` gives exactly one owner. Plenty of real structures don't fit that shape — a tree where a node is referenced by more than one parent, a shared configuration object several subsystems all need to read. `Rc<T>` ("**R**eference **C**ounted") allows multiple owners of the same heap-allocated value, within a single thread.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("shared config"));
let b = Rc::clone(&a);
let c = Rc::clone(&a);

println!("strong count: {}", Rc::strong_count(&a)); // 3
```

**`Rc::new(value)`**
Allocates `value` on the heap alongside a strong-count counter, starting at 1, and returns an `Rc<T>` handle to it.

**`Rc::clone(&a)`**
Does **not** clone the underlying `String`. It increments the strong count and returns a new `Rc<T>` handle pointing at the same heap allocation. This is the idiomatic call — `a.clone()` also works (via the `Clone` trait) but `Rc::clone(&a)` is preferred in Rust code because it makes clear at a glance that this is a cheap refcount bump, not a deep copy.

**`Rc::strong_count(&a)`**
Reads the current number of `Rc` handles pointing at the same allocation. When the count hits zero — every handle has been dropped — the underlying value is deallocated.

**The crucial limitation: `Rc<T>` is not `Send`.** It is explicitly designed for single-threaded sharing. The reference count is a plain, non-atomic integer — incrementing it from two threads at once is a data race, so the compiler refuses to let an `Rc<T>` cross a thread boundary at all (you'll get a `Send` trait-bound compile error if you try to move one into a `thread::spawn` closure). That restriction is exactly why `Arc<T>` exists — same API, atomic counter, safe to share across threads, covered in Section 7.

Compare to C++: `Rc<T>` is Rust's non-atomic `std::shared_ptr`-equivalent; `Arc<T>` is the atomic one. The difference is that Rust's type system, not documentation, tells you which is which and stops you from using the wrong one across a thread boundary.

---

## Section 5: `RefCell<T>` — Interior Mutability

`Rc<T>` gives you multiple owners, but by default all of them are read-only — Rust's aliasing rule ("many immutable references, or exactly one mutable reference, never both") is still enforced, and `Rc<T>` alone has no way to hand out a `&mut T` to shared data safely.

`RefCell<T>` changes *when* that rule is checked, not the rule itself. Instead of the borrow checker verifying at compile time that you never have an active mutable borrow alongside other borrows, `RefCell<T>` tracks its borrows at **run time** and panics if you violate the rule.

```rust
use std::cell::RefCell;

let cell = RefCell::new(5);

*cell.borrow_mut() += 1;
println!("value: {}", cell.borrow()); // value: 6
```

**`RefCell::new(5)`**
Wraps a `5` with no compile-time borrow tracking — the wrapped value can be mutated even through a shared (`&`) reference to the `RefCell` itself.

**`.borrow()` / `.borrow_mut()`**
`borrow()` returns a `Ref<T>` (a read guard); `borrow_mut()` returns a `RefMut<T>` (a write guard). Both implement `Deref` so they act like `&T` / `&mut T` at the call site. Internally, `RefCell` keeps a counter: any number of active `Ref`s is fine, but a `RefMut` requires that nothing else is currently borrowed. Violate that — call `borrow_mut()` while a `Ref` or another `RefMut` is still alive — and the program panics with `already borrowed: BorrowMutError`, not a compile error.

**Why trade a compile-time guarantee for a runtime panic?** Because some patterns are provably safe at runtime but not expressible under the compiler's static borrow-checking rules — most commonly, shared ownership via `Rc<T>` where a method on `&self` needs to mutate a field. The compiler can't see far enough into the program's logic to prove that's safe; `RefCell` lets you assert it and pay for the check at runtime instead. This is the same trade Java or Python make everywhere — always-runtime-checked — except in Rust it's the deliberate exception, not the default.

---

## Section 6: `Rc<RefCell<T>>` — Shared, Mutable Data

Combine the two and you get the standard pattern for shared mutable state in single-threaded Rust: `Rc<T>` supplies multiple owners, `RefCell<T>` supplies the ability to mutate through any of them. This is exactly how you'd build a tree where children need to be attached after their parent already exists, and where more than one part of the program might need to reach in and change a node's value.

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    value: i32,
    children: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(value: i32) -> Rc<RefCell<Node>> {
        Rc::new(RefCell::new(Node { value, children: Vec::new() }))
    }
}

fn demo_shared_tree() {
    let root = Node::new(1);
    let child_a = Node::new(2);
    let child_b = Node::new(3);

    root.borrow_mut().children.push(Rc::clone(&child_a));
    root.borrow_mut().children.push(Rc::clone(&child_b));

    child_a.borrow_mut().value = 20;

    for child in &root.borrow().children {
        println!("child value: {}", child.borrow().value);
    }
    println!("root has {} strong references", Rc::strong_count(&root));
}
```

```
child value: 20
child value: 3
root has 1 strong references
```

**`Node::new(value)`**
Returns `Rc<RefCell<Node>>` directly rather than a plain `Node` — every node is born ready to be shared and mutated.

**`root.borrow_mut().children.push(Rc::clone(&child_a))`**
`root.borrow_mut()` gets a mutable view into the `Node` behind the `RefCell`, then `.children.push(...)` mutates the `Vec` through it. `Rc::clone(&child_a)` bumps `child_a`'s strong count and hands `root` a second handle to the same node — `child_a` and `root`'s copy of it now point at the identical heap allocation.

**`child_a.borrow_mut().value = 20`**
Mutates the node through the original `child_a` handle. Because `root`'s child list holds a *clone* of the same `Rc`, not a copy of the `Node`, this change is visible through `root` too — that's the entire point of shared ownership plus interior mutability.

**Why the printed order is `20` then `3`:** the loop iterates `root.borrow().children` in insertion order — `child_a` was pushed first, `child_b` second — so it prints `child_a`'s current value (`20`, after the mutation) followed by `child_b`'s (`3`, untouched).

**Why `root has 1 strong references`:** `Rc::strong_count(&root)` counts handles to the *root* node specifically. Only one variable — `root` itself — ever holds a handle to it; nobody cloned `root`. Contrast that with `child_a`, which has two live handles at this point (the `child_a` variable, and the clone stored inside `root`'s `children`) — we just don't print that count here.

This nested-guard pattern is worth internalizing: `x.borrow_mut().field` first borrows the `RefCell` (runtime-checked), then accesses `field` through the resulting guard. Two calls, two different mechanisms, one line.

---

## Section 7: `Arc<T>` and `Mutex<T>` — Thread-Safe Shared State

`Rc<RefCell<T>>` is the single-threaded pattern. The moment multiple **threads** need to share and mutate the same data, both halves need thread-safe replacements: `Arc<T>` instead of `Rc<T>`, `Mutex<T>` instead of `RefCell<T>`.

**`Arc<T>`** ("**A**tomically **R**eference **C**ounted") has the identical API to `Rc<T>` — `Arc::new`, `Arc::clone`, `Arc::strong_count` — but its internal counter is updated with atomic CPU instructions instead of plain increments/decrements, making it safe for multiple threads to clone and drop concurrently. That safety isn't free: atomic operations are measurably slower than plain integer ops, which is exactly why `Rc<T>` still exists as the cheaper single-threaded option rather than everyone just using `Arc` everywhere.

**`Mutex<T>`** ("**Mut**ual **Ex**clusion") is the thread-safe counterpart to `RefCell<T>`. Instead of a borrow-count check that panics, a `Mutex` **blocks** the calling thread until it can acquire exclusive access, then hands out a guard — just like `RefCell`'s `Ref`/`RefMut`, `MutexGuard` derefs to `&T`/`&mut T` and releases the lock automatically when it's dropped.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn demo_threaded_counter() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());
}
```

```
Result: 10
```

**`Arc::new(Mutex::new(0))`**
A single `i32`, on the heap, wrapped first for interior mutability (`Mutex`), then for shared ownership across threads (`Arc`). Wrapping order matters — it's `Arc<Mutex<T>>`, not `Mutex<Arc<T>>`, because you want one lock shared by every owner, not each owner independently locking its own copy.

**`let counter = Arc::clone(&counter); thread::spawn(move || { ... })`**
Each loop iteration clones the `Arc` (bumping the atomic refcount) and `move`s that clone into the new thread's closure. This is the standard shape: clone the handle *before* the closure, then move the clone, so the original `counter` binding in the loop is still available for the next iteration.

**`counter.lock().unwrap()`**
`.lock()` blocks until the mutex is free, then returns `LockResult<MutexGuard<T>>` — `Err` only if another thread panicked while holding the lock ("poisoning" the mutex), which is why the `.unwrap()` is there. `*num += 1` mutates the `i32` through the guard.

**`handle.join().unwrap()`**
Blocks the main thread until that spawned thread finishes. The loop `for handle in handles { handle.join().unwrap(); }` waits for **all ten** threads before the final `println!` runs.

**The actual lesson here:** the ten increments happen in an unspecified, interleaved order — thread 3 might acquire the lock before thread 1, or after; that ordering is nondeterministic and will vary run to run if you print inside the loop. But the *final* `Result: 10` is not nondeterministic at all. Because every `handle.join()` completes before the last `println!` reads the counter, and because `Mutex` guarantees each increment is atomic and fully applied before the lock is released, all ten increments are guaranteed to have landed by the time you read the value. Nondeterministic interleaving plus a correct synchronization barrier equals a deterministic result — that combination is the entire reason `Mutex` and `join` exist.

Compare to C++: this is the same shape as `std::shared_ptr<std::mutex>` guarding a shared counter across `std::thread`s joined at the end — Rust's difference is that the compiler, via the `Send`/`Sync` traits, refuses to compile the program at all if you forget the lock or try to share unsynchronized data across threads. A whole category of C++ data races becomes a compile error instead of a runtime bug that only shows up under load.

---

## Section 8: Choosing the Right Wrapper

| Type | Ownership | Across threads? | Mutability check | Reach for it when |
|---|---|---|---|---|
| `Box<T>` | Single owner | Sendable if `T: Send` | Normal compile-time borrow rules | Heap allocation, recursive types, trait objects (`Box<dyn Trait>`) |
| `Rc<T>` | Shared, refcounted | No — not `Send` | None by default (immutable) | Multiple owners, single thread, no mutation needed |
| `Arc<T>` | Shared, atomically refcounted | Yes — `Send`/`Sync` if `T` is | None by default (immutable) | Multiple owners across threads |
| `RefCell<T>` | Single owner (usually wrapped in `Rc`) | No — not `Sync` | Runtime, panics on violation | Interior mutability needed behind `&self`, single thread |
| `Mutex<T>` | Shared (usually wrapped in `Arc`) | Yes — `Sync` | Runtime, blocks instead of panicking | Interior mutability shared across threads |

The two patterns that come up constantly: **`Rc<RefCell<T>>`** for shared mutable state in a single-threaded program, and **`Arc<Mutex<T>>`** for the same shape once threads are involved. If you find yourself reaching for `Arc<Mutex<T>>` in code that never spawns a thread, `Rc<RefCell<T>>` is cheaper and says what you mean more precisely — atomics and OS-level locking cost real cycles you don't need to pay for single-threaded sharing.

---

## Section 9: `unsafe` — What It Actually Unlocks

`unsafe` does not turn off the borrow checker for your whole program, and it does not mean "this code might be buggy." It means: "I am asserting an invariant the compiler cannot verify on its own, and I have checked it by hand." Everything outside an `unsafe` block is checked exactly as normal.

An `unsafe` block unlocks exactly five things, and nothing else:

1. Dereference a raw pointer (`*const T` / `*mut T`)
2. Call an `unsafe fn` or `unsafe` method
3. Access or modify a mutable `static` variable
4. Implement an `unsafe trait`
5. Access a field of a `union`

Everything else — moves, borrows, lifetimes, type checking — still applies inside an `unsafe` block. `unsafe` is a scalpel for five specific operations, not a switch that disables the language's safety net.

The most common of the five is dereferencing a raw pointer:

```rust
fn demo_unsafe() {
    let value: i32 = 42;
    let raw_ptr: *const i32 = &value as *const i32;

    // SAFETY: raw_ptr was just created from a valid, live reference to
    // `value`, which is still in scope and hasn't moved — the pointer
    // is guaranteed to point at valid, initialized memory here.
    unsafe {
        println!("value via raw pointer: {}", *raw_ptr);
    }
}
```

```
value via raw pointer: 42
```

**`&value as *const i32`**
Creating a raw pointer is itself completely safe — you can take the address of anything, anywhere, without `unsafe`. Unlike `&T`, a raw pointer has no lifetime, no aliasing guarantee, and can be null or dangling. Rust lets you create one freely because merely *holding* an address is harmless.

**`unsafe { *raw_ptr }`**
*Dereferencing* the raw pointer is the unsafe operation, because the compiler cannot prove `raw_ptr` still points at valid, initialized memory of the right type. Only the block that actually dereferences it needs to be `unsafe` — keep the block as narrow as possible, wrapping only the operation the compiler can't verify, not the surrounding logic.

**The `// SAFETY:` comment** is a convention, not a compiler-enforced requirement, but it's expected in any serious Rust codebase: state exactly which invariant makes this dereference sound. Here, that invariant is simple — `value` outlives the pointer and never moves — but in real code (FFI, custom data structures, manual memory management) this comment is what a reviewer checks first.

**When to actually reach for `unsafe`:** almost never, in application code. The whole point of the standard library's `Rc`, `Vec`, `Mutex`, and friends is that someone already wrote the `unsafe` code, verified its invariants once, and wrapped it in a safe API you can use without re-deriving those guarantees yourself. Legitimate reasons to write `unsafe` include: calling into C via FFI (Episode 9), implementing a data structure the borrow checker genuinely can't express (a custom `Vec`-like container, an intrusive linked list), or a hot loop where you've measured that bounds checks matter and you can prove the access is always in range. "It compiles faster this way" or "I didn't want to deal with the borrow checker" are not good reasons — reaching for `unsafe` to route around a borrow-checker error nine times out of ten means the design needs to change, not that a raw pointer is warranted.

---

## Section 10: `macro_rules!` — Declarative Macros

Macros generate code at compile time, before type checking happens. `macro_rules!` is Rust's **declarative** macro system — you write pattern-matching rules over the tokens passed to the macro, and each rule expands to a template of code. It's how `vec!`, `println!`, and `assert_eq!` are implemented in the standard library itself.

```rust
macro_rules! my_vec {
    ( $( $x:expr ),* ) => {
        {
            let mut v = Vec::new();
            $( v.push($x); )*
            v
        }
    };
}

fn demo_macro() {
    let v: Vec<i32> = my_vec![10, 20, 30];
    println!("my_vec! result: {:?}", v);
}
```

```
my_vec! result: [10, 20, 30]
```

**`macro_rules! my_vec { ... }`**
Declares a macro named `my_vec`. Like a function, it can be invoked with any bracket style — `my_vec!()`, `my_vec![]`, or `my_vec!{}` — by convention, `!()` is used for function-like calls and `![]` for things that produce a collection (mirroring `vec![...]`).

**`( $( $x:expr ),* )`**
The pattern this rule matches against. `$x:expr` captures one Rust expression into a metavariable named `$x`. `:expr` is a **fragment specifier** — it tells the macro parser to consume a whole expression, not just a token. `$( ... ),*` is a repetition: match zero or more comma-separated repetitions of whatever's inside, capturing each into `$x`.

**`$( v.push($x); )*`**
The expansion side's matching repetition: for every `$x` that was captured on the pattern side, emit a `v.push($x);` statement. Three arguments in (`10, 20, 30`) produce three `push` calls in the generated code.

**Why wrap the body in `{ ... }`**
The whole macro body is itself a block expression, so `my_vec![10, 20, 30]` expands to a block that builds and returns `v` — that's what lets the macro be used as an expression, exactly like `vec![...]` can be.

`macro_rules!` is good for reducing repetition where a function can't help — usually because you need a variable number of arguments, or because the macro needs to generate items (struct definitions, impl blocks) rather than just compute a value. It has real limits: the fragment specifiers are coarse (`expr`, `ident`, `ty`, `block`, and a handful more), and complex macros get hard to read fast. For anything beyond simple pattern-driven expansion — deriving trait implementations, parsing custom attribute syntax — Rust has **procedural macros** (`proc-macro`, and `#[derive(...)]` macros like the `thiserror::Error` derive from Episode 6), which run arbitrary Rust code against the token stream instead of pattern-matching it. They're more powerful and considerably more complex to write; this episode doesn't cover them, but knowing they exist is the important part.

---

## Key Takeaways

- Structs holding references need an explicit lifetime parameter (`<'a>`) — elision only covers function signatures, not struct fields
- `Box<T>` is single ownership on the heap, zero runtime cost beyond the allocation — the standard fix for recursive types (`error[E0072]: recursive type ... has infinite size`)
- `Rc<T>` allows multiple owners in a single thread via reference counting (`Rc::clone`, `Rc::strong_count`) — it is not `Send` and cannot cross threads
- `RefCell<T>` moves the borrow check from compile time to run time — `borrow()`/`borrow_mut()` panic (`BorrowMutError`) instead of failing to compile
- `Rc<RefCell<T>>` is the standard single-threaded pattern for shared, mutable data — shared ownership plus interior mutability
- `Arc<T>` and `Mutex<T>` are the thread-safe counterparts — atomic refcounting and blocking, lock-based exclusive access
- `Arc<Mutex<T>>` plus `handle.join()` on every spawned thread gives a deterministic final result even though the increments interleave unpredictably
- `unsafe` unlocks exactly five operations (raw pointer deref, unsafe fn calls, mutable statics, unsafe traits, union fields) — it does not disable the borrow checker elsewhere
- `macro_rules!` pattern-matches on token trees to generate code at compile time; `proc-macro`/derive macros are the more powerful, more complex alternative

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `error[E0106]: missing lifetime specifier` | A struct field is a reference (`&str`, `&T`) without a lifetime parameter | Add `<'a>` to the struct and tag the field `&'a T` |
| `error[E0072]: recursive type \`List\` has infinite size` | An enum or struct contains itself directly, with no indirection | Wrap the recursive field in `Box<T>` |
| `already borrowed: BorrowMutError` | Called `.borrow_mut()` on a `RefCell` while a `Ref`/`RefMut` from an earlier `.borrow()`/`.borrow_mut()` is still alive | Narrow the scope of the first borrow (drop it, or wrap it in `{ }`) before borrowing again |
| `error[E0382]: use of moved value` | Passed an `Rc<T>` by value instead of cloning it, so the original binding was moved | Use `Rc::clone(&x)` (or `x.clone()`) instead of moving `x` itself |
| `error[E0133]: dereference of raw pointer is unsafe and requires unsafe function or block` | Dereferenced a `*const T`/`*mut T` outside an `unsafe` block | Wrap the dereference in `unsafe { ... }` after verifying the pointer is valid |
| Program hangs with no output (deadlock) | Called `.lock()` on the same `Mutex` twice in one thread before the first `MutexGuard` is dropped | Drop the first guard (end its scope) before locking again, or restructure to hold the lock for a single statement |

---

## Further Reading

- doc.rust-lang.org/book/ch10-03-lifetime-syntax — The Rust Book, Validating References with Lifetimes
- doc.rust-lang.org/book/ch15-00-smart-pointers — The Rust Book, Chapter 15: Smart Pointers
- doc.rust-lang.org/book/ch16-00-concurrency — The Rust Book, Chapter 16: Fearless Concurrency
- doc.rust-lang.org/book/ch19-01-unsafe-rust — The Rust Book, Unsafe Rust
- doc.rust-lang.org/book/ch19-06-macros — The Rust Book, Macros
- Episode 12: The Rust Standard Library — `std::fs` and `std::io` for reading and writing files, `std::env` for command-line arguments and environment variables, `std::time` and `Instant` for measuring elapsed time, `std::process` for running external commands, and `Path`/`PathBuf` alongside `String` vs `&str` internals
