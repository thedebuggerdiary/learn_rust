# Episode 5 — Collections & Iterators

**Series:** Rust from Scratch
**Channel:** The Debugger Diary
**Prerequisites:** Episodes 1–4 (ownership, functions, structs & enums)

---

## Episode Overview

Rust's standard library provides three essential collections: `Vec<T>` for ordered lists, `HashMap<K,V>` for key-value lookup, and `HashSet<T>` for unique-value sets. This episode also introduces the iterator pattern — the idiomatic way to transform and query collections in Rust without writing explicit loops. By the end you will have a working employee dataset pipeline that filters, groups, and aggregates data using iterator adaptors.

---

## Section 1: `Vec<T>` — Creation and Common Operations

`Vec<T>` is a heap-allocated, growable sequence. It is the most commonly used collection in Rust.

```rust
// Empty Vec with explicit type
let mut names: Vec<String> = Vec::new();

// Macro shorthand — type inferred
let scores = vec![90, 85, 72, 95, 60];

// Push and pop
let mut stack: Vec<i32> = Vec::new();
stack.push(1);
stack.push(2);
stack.push(3);
let top = stack.pop();  // Some(3)

// Useful methods
println!("{}", scores.len());       // 5
println!("{}", scores.is_empty());  // false
println!("{:?}", &scores[1..3]);    // [85, 72] — slice
```

`Vec` owns its elements. When a `Vec` goes out of scope, it drops all its elements.

**Pre-allocating capacity** avoids repeated re-allocations when the size is known in advance:

```rust
let mut v: Vec<i32> = Vec::with_capacity(100);
// v.len() == 0 but v.capacity() >= 100
```

---

## Section 2: Safe Indexing — `[]` vs `get()`

Indexing with `[]` panics at runtime if the index is out of bounds:

```rust
let v = vec![10, 20, 30];
println!("{}", v[0]);   // 10
println!("{}", v[99]);  // panics: index out of bounds
```

`get()` returns `Option<&T>` and never panics:

```rust
match v.get(99) {
    Some(val) => println!("got {}", val),
    None      => println!("index out of bounds"),
}
```

**Rule:** use `[]` when you are certain the index is valid (e.g., iterating with `0..v.len()`). Use `get()` when the index comes from user input or external data.

---

## Section 3: Iterating a `Vec`

There are three ways to iterate a `Vec`, with different ownership semantics:

```rust
let nums = vec![1, 2, 3];

// iter() — shared reference to each element (&T)
// Does not consume the Vec; you can use it afterwards
for n in nums.iter() {
    println!("{}", n);  // n: &i32
}

// into_iter() — takes ownership, yields T
// Consumes the Vec; cannot use it afterwards
for n in nums.into_iter() {
    println!("{}", n);  // n: i32
}
// nums moved — cannot use here

// iter_mut() — mutable reference to each element (&mut T)
let mut nums = vec![1, 2, 3];
for n in nums.iter_mut() {
    *n *= 2;  // deref to mutate
}
println!("{:?}", nums);  // [2, 4, 6]
```

When you write `for n in &nums`, that desugars to `for n in nums.iter()`.
When you write `for n in &mut nums`, that desugars to `for n in nums.iter_mut()`.
When you write `for n in nums`, that desugars to `for n in nums.into_iter()`.

---

## Section 4: `HashMap<K, V>`

`HashMap` is an unordered key-value store backed by a hash table.

```rust
use std::collections::HashMap;

let mut scores: HashMap<String, i32> = HashMap::new();

scores.insert("Alice".to_string(), 90);
scores.insert("Bob".to_string(),   85);

// get() returns Option<&V>
if let Some(s) = scores.get("Alice") {
    println!("Alice: {}", s);
}

// Iterating
for (name, score) in &scores {
    println!("{}: {}", name, score);
}

// contains_key
println!("{}", scores.contains_key("Carol"));  // false

// remove
scores.remove("Bob");
```

**The entry API** is the idiomatic way to insert a value only if the key is absent:

```rust
// Insert 0 for "Carol" if not already present
scores.entry("Carol".to_string()).or_insert(70);

// Increment a counter
let text = "hello world hello rust";
let mut word_count: HashMap<&str, i32> = HashMap::new();
for word in text.split_whitespace() {
    let count = word_count.entry(word).or_insert(0);
    *count += 1;
}
// {"hello": 2, "world": 1, "rust": 1}
```

---

## Section 5: `HashSet<T>` — Unique Elements

`HashSet<T>` stores unique values. Inserting a duplicate is a no-op.

```rust
use std::collections::HashSet;

let mut visited: HashSet<String> = HashSet::new();
visited.insert("page_a".to_string());
visited.insert("page_b".to_string());
visited.insert("page_a".to_string());  // silently ignored

println!("{}", visited.contains("page_a"));  // true
println!("{}", visited.len());               // 2
```

**Set operations:**

```rust
let a: HashSet<i32> = [1, 2, 3, 4].iter().cloned().collect();
let b: HashSet<i32> = [3, 4, 5, 6].iter().cloned().collect();

// intersection — elements in both
let inter: HashSet<_> = a.intersection(&b).collect();

// union — elements in either
let uni: HashSet<_> = a.union(&b).collect();

// difference — in a but not b
let diff: HashSet<_> = a.difference(&b).collect();

// symmetric_difference — in one but not both
let sym: HashSet<_> = a.symmetric_difference(&b).collect();
```

---

## Section 6: The Iterator Trait

Every collection in Rust can produce an iterator. An iterator is a value that implements the `Iterator` trait:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

`next()` returns `Some(item)` while items remain, and `None` when exhausted. Rust's `for` loop desugars to repeated calls to `next()`.

**Iterators are lazy.** Calling `.map()` or `.filter()` does not execute immediately — it builds a description of the computation. Work happens only when the iterator is consumed (by `for`, `collect()`, `fold()`, etc.). This makes long chains zero-overhead.

```rust
let chain = vec![1, 2, 3, 4, 5]
    .iter()
    .filter(|&&x| x > 2)
    .map(|&x| x * 10);
// Nothing computed yet

let result: Vec<i32> = chain.collect();  // Computed here
println!("{:?}", result);  // [30, 40, 50]
```

---

## Section 7: `map()` — Transform Each Element

`map` applies a closure to every element and produces a new iterator of the results:

```rust
let names = vec!["alice", "bob", "carol"];

let upper: Vec<String> = names.iter()
    .map(|name| name.to_uppercase())
    .collect();
// ["ALICE", "BOB", "CAROL"]

// Map i32 → String
let nums = vec![1, 2, 3];
let strings: Vec<String> = nums.iter()
    .map(|n| n.to_string())
    .collect();
```

`map` is one-to-one: every input produces exactly one output. For operations that might skip elements, use `filter_map`.

---

## Section 8: `filter()` — Keep Matching Elements

`filter` applies a predicate closure. Elements where the predicate returns `true` pass through; others are dropped:

```rust
let scores = vec![90, 55, 72, 88, 45, 95];

let passing: Vec<i32> = scores.iter()
    .filter(|&&s| s >= 60)
    .cloned()
    .collect();
// [90, 72, 88, 95]
```

Note: `filter` gives you a reference to a reference (`&&s`) because `iter()` yields `&T` and `filter` passes a `&&T` to its closure. The `.cloned()` call converts `&i32` → `i32` so the collected `Vec` owns its elements.

**`filter_map`** combines filter and map — return `Some(new_value)` to keep an element (transformed), `None` to discard it:

```rust
let strings = vec!["42", "not-a-number", "7", "oops"];
let nums: Vec<i32> = strings.iter()
    .filter_map(|s| s.parse().ok())
    .collect();
// [42, 7]
```

---

## Section 9: `flat_map()` and `flatten()`

`flat_map` maps each element to an iterator and flattens the results one level:

```rust
let sentences = vec!["hello world", "foo bar baz"];

let words: Vec<&str> = sentences.iter()
    .flat_map(|s| s.split_whitespace())
    .collect();
// ["hello", "world", "foo", "bar", "baz"]
```

`flatten` collapses one level of nesting without a mapping step:

```rust
let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
let flat: Vec<i32> = nested.into_iter().flatten().collect();
// [1, 2, 3, 4, 5]
```

---

## Section 10: `fold()` and `reduce()`

`fold` accumulates a result across all elements, starting from an initial value:

```rust
let nums = vec![1, 2, 3, 4, 5];

let sum     = nums.iter().fold(0, |acc, &x| acc + x);       // 15
let product = nums.iter().fold(1, |acc, &x| acc * x);       // 120
let max_val = nums.iter().fold(i32::MIN, |acc, &x| acc.max(x)); // 5
```

`reduce` is like `fold` but uses the first element as the initial accumulator — returns `Option` because an empty iterator has no result:

```rust
let max = nums.iter().copied().reduce(|a, b| if a > b { a } else { b });
println!("{:?}", max);  // Some(5)
```

Use `fold` when you need a different output type or a custom initial value. Use `reduce` when the accumulator type matches the element type.

---

## Section 11: `collect()` With Type Annotation or Turbofish

`collect()` is a consuming adaptor that gathers iterator results into a collection. It needs to know the target type:

```rust
// Via type annotation on the variable
let evens: Vec<i32> = (1..=10).filter(|x| x % 2 == 0).collect();

// Via turbofish on collect
let evens = (1..=10).filter(|x| x % 2 == 0).collect::<Vec<i32>>();

// Or let the compiler infer the element type
let evens: Vec<_> = (1..=10).filter(|x| x % 2 == 0).collect();
```

`collect()` can build many collection types — not just `Vec`:

```rust
use std::collections::{HashMap, HashSet};

// Collect pairs into a HashMap
let map: HashMap<&str, usize> = vec!["alpha", "beta", "gamma"]
    .into_iter()
    .map(|s| (s, s.len()))
    .collect();

// Collect into a HashSet (deduplicates automatically)
let set: HashSet<i32> = vec![1, 2, 2, 3, 3, 3].into_iter().collect();
// {1, 2, 3}
```

---

## Section 12: Employee Pipeline Demo

Putting it all together with a realistic data pipeline:

```rust
#[derive(Debug)]
struct Employee {
    name:   String,
    dept:   String,
    salary: u32,
}

fn main() {
    let employees = vec![
        Employee { name: "Alice".into(), dept: "Engineering".into(), salary: 95_000 },
        Employee { name: "Bob".into(),   dept: "Marketing".into(),   salary: 72_000 },
        Employee { name: "Carol".into(), dept: "Engineering".into(), salary: 105_000 },
        Employee { name: "Dan".into(),   dept: "Marketing".into(),   salary: 68_000 },
        Employee { name: "Eve".into(),   dept: "Engineering".into(), salary: 88_000 },
    ];

    // Filter to Engineering, extract names
    let eng_names: Vec<&str> = employees.iter()
        .filter(|e| e.dept == "Engineering")
        .map(|e| e.name.as_str())
        .collect();
    println!("Engineering: {:?}", eng_names);

    // Total payroll
    let total: u32 = employees.iter().map(|e| e.salary).sum();
    println!("Total payroll: ${}", total);

    // Average Engineering salary
    let eng: Vec<_> = employees.iter().filter(|e| e.dept == "Engineering").collect();
    let avg = eng.iter().map(|e| e.salary).sum::<u32>() / eng.len() as u32;
    println!("Avg Engineering salary: ${}", avg);

    // Group by department using fold into HashMap
    use std::collections::HashMap;
    let by_dept: HashMap<&str, Vec<&str>> = employees.iter().fold(
        HashMap::new(),
        |mut map, e| {
            map.entry(e.dept.as_str()).or_insert_with(Vec::new).push(e.name.as_str());
            map
        },
    );
    println!("By dept: {:?}", by_dept);
}
```

---

## Key Takeaways

- `Vec<T>` grows dynamically; `get()` is safe, `[]` panics on bad index
- `iter()` borrows, `into_iter()` consumes, `iter_mut()` borrows mutably
- `HashMap` entry API (`entry().or_insert()`) is idiomatic for conditional inserts
- `HashSet` deduplicates; set operations return iterator adapters
- Iterators are lazy — the chain describes, consume triggers execution
- `map` transforms, `filter` selects, `flat_map` maps+flattens, `fold` accumulates
- `collect()` needs the target type — annotation or turbofish
- Chain adaptors to build declarative data pipelines with no intermediate allocations

---

## Common Errors

| Error | Cause | Fix |
|---|---|---|
| `cannot move out of ... which is behind a shared reference` | Tried to move element out of borrowed Vec | Use `.cloned()` or `.clone()` to get owned copies |
| `type annotations needed` on `collect()` | Compiler can't infer target collection type | Add `: Vec<_>` annotation or turbofish `.collect::<Vec<_>>()` |
| `use of moved value` after `into_iter()` | Vec was consumed by the iterator | Use `.iter()` to borrow instead, or clone before iterating |
| `the trait bound ... is not satisfied` in `map` | Closure returns wrong type | Check the closure return type matches what the next adaptor expects |
| `cannot borrow as mutable` | Called `iter_mut()` on a non-`mut` Vec | Declare the Vec as `let mut v = ...` |

---

## Further Reading

- doc.rust-lang.org/book/ch08-00-common-collections — The Rust Book, Chapter 8
- doc.rust-lang.org/std/vec/struct.Vec — `Vec<T>` API reference
- doc.rust-lang.org/std/collections/struct.HashMap — `HashMap` API reference
- doc.rust-lang.org/std/iter/trait.Iterator — full iterator adaptor list
- doc.rust-lang.org/book/ch13-02-iterators — iterators in depth
- Episode 6: Error Handling — `Result<T, E>`, the `?` operator, custom errors
