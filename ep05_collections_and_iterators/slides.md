---
marp: true
theme: default
paginate: true
backgroundColor: #ffffff
---

# Collections & Iterators
### Episode 5 — Rust from Scratch
**The Debugger Diary**

---

# `Vec<T>` — The Go-To List

```rust
let mut names: Vec<String> = Vec::new();
names.push("Alice".to_string());
names.push("Bob".to_string());

// Macro shorthand
let scores = vec![90, 85, 72, 95, 60];

println!("count: {}", scores.len());
println!("first: {}", scores[0]);   // panics if out of bounds
```

`Vec<T>` grows on the heap as needed. It owns its elements.

---

# Safe Indexing — `get()` vs `[]`

```rust
let scores = vec![90, 85, 72];

// [] — panics at runtime if index is out of bounds
println!("{}", scores[10]);  // thread panicked!

// get() — returns Option<&T>
match scores.get(10) {
    Some(s) => println!("score: {}", s),
    None    => println!("index out of bounds"),
}
```

Use `get()` when the index might be invalid. Use `[]` only when you are certain.

---

# Iterating a `Vec`

```rust
let nums = vec![1, 2, 3, 4, 5];

// iter() — borrows each element as &T
for n in nums.iter() {
    println!("{}", n);  // n is &i32
}

// into_iter() — consumes the Vec, yields T (owned)
for n in nums.into_iter() { println!("{}", n); }
// nums is moved — no longer accessible here

// iter_mut() — borrows mutably as &mut T
let mut nums = vec![1, 2, 3];
for n in nums.iter_mut() { *n *= 2; }
println!("{:?}", nums);  // [2, 4, 6]
```

---

# `HashMap<K, V>`

```rust
use std::collections::HashMap;

let mut scores: HashMap<String, i32> = HashMap::new();
scores.insert("Alice".to_string(), 90);
scores.insert("Bob".to_string(),   85);

// get() returns Option<&V>
if let Some(s) = scores.get("Alice") {
    println!("Alice: {}", s);
}

// entry API — insert only if absent
scores.entry("Carol".to_string()).or_insert(70);
scores.entry("Alice".to_string()).or_insert(0);  // no-op, already present

println!("{:?}", scores);
```

---

# `HashSet<T>` — Unique Elements

```rust
use std::collections::HashSet;

let mut visited: HashSet<String> = HashSet::new();
visited.insert("page_a".to_string());
visited.insert("page_b".to_string());
visited.insert("page_a".to_string());  // duplicate — silently ignored

println!("{}", visited.contains("page_a")); // true
println!("count: {}", visited.len());       // 2

// Set operations
let a: HashSet<i32> = [1, 2, 3].iter().cloned().collect();
let b: HashSet<i32> = [2, 3, 4].iter().cloned().collect();
let intersection: HashSet<_> = a.intersection(&b).collect();
println!("{:?}", intersection); // {2, 3}
```

---

# Iterators — Lazy Evaluation

Rust iterators do **nothing** until consumed.

```rust
let nums = vec![1, 2, 3, 4, 5];

// This builds a lazy pipeline — no work done yet
let iter = nums.iter()
    .filter(|&&x| x % 2 == 0)
    .map(|&x| x * 10);

// Work happens here — when consumed
for n in iter {
    println!("{}", n);  // 20, 40
}
```

The adaptor chain is zero-allocation until `collect()` or a consuming method is called.

---

# `map()` — Transform Each Element

```rust
let names = vec!["alice", "bob", "carol"];

let upper: Vec<String> = names.iter()
    .map(|name| name.to_uppercase())
    .collect();

println!("{:?}", upper);  // ["ALICE", "BOB", "CAROL"]
```

`map` takes a closure `|item| -> new_item` and produces a new iterator of transformed values. The original collection is untouched.

---

# `filter()` — Keep Matching Elements

```rust
let scores = vec![90, 55, 72, 88, 45, 95];

let passing: Vec<i32> = scores.iter()
    .filter(|&&s| s >= 60)
    .cloned()
    .collect();

println!("{:?}", passing);  // [90, 72, 88, 95]
```

`filter` takes a predicate closure that returns `bool`. Only elements where the predicate returns `true` pass through.

`.cloned()` converts `&i32` → `i32` — needed because `filter` borrows, but we want owned values in the `Vec`.

---

# `flat_map()` and `flatten()`

```rust
let words = vec!["hello world", "foo bar baz"];

// flat_map: map then flatten one level
let chars: Vec<&str> = words.iter()
    .flat_map(|s| s.split_whitespace())
    .collect();
println!("{:?}", chars);  // ["hello", "world", "foo", "bar", "baz"]

// flatten: collapse one level of nesting
let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
let flat: Vec<i32> = nested.into_iter().flatten().collect();
println!("{:?}", flat);  // [1, 2, 3, 4, 5]
```

---

# `fold()` and `reduce()`

```rust
let nums = vec![1, 2, 3, 4, 5];

// fold — start with an accumulator, apply closure to each element
let sum = nums.iter().fold(0, |acc, &x| acc + x);
println!("sum: {}", sum);   // 15

let product = nums.iter().fold(1, |acc, &x| acc * x);
println!("product: {}", product);  // 120

// reduce — like fold but uses first element as initial accumulator
let max = nums.iter().copied().reduce(|a, b| if a > b { a } else { b });
println!("max: {:?}", max);  // Some(5)
```

---

# `collect()` — Back Into a Collection

```rust
// Type annotation tells collect() what to build
let evens: Vec<i32> = (1..=10).filter(|x| x % 2 == 0).collect();

// Or use the turbofish ::<Type>()
let evens = (1..=10).filter(|x| x % 2 == 0).collect::<Vec<i32>>();

// Collect into a HashMap
use std::collections::HashMap;
let map: HashMap<&str, usize> = vec!["alpha", "beta", "gamma"]
    .into_iter()
    .map(|s| (s, s.len()))
    .collect();
println!("{:?}", map);
```

`collect()` needs to know the target type — provide it via annotation or turbofish.

---

# Chaining Adaptors — The Pipeline Pattern

```rust
let employees = vec![
    ("Alice", "Engineering", 95_000),
    ("Bob",   "Marketing",   72_000),
    ("Carol", "Engineering", 105_000),
    ("Dan",   "Marketing",   68_000),
];

let eng_names: Vec<&str> = employees.iter()
    .filter(|(_, dept, _)| *dept == "Engineering")
    .map(|(name, _, _)| *name)
    .collect();

println!("{:?}", eng_names);  // ["Alice", "Carol"]
```

Read the chain top-to-bottom: take all employees → keep Engineering → extract names → collect into a Vec.

---

# Key Takeaways

- `Vec<T>` — growable list; `push`, `pop`, safe `get()` vs panicking `[]`
- `iter()` borrows (`&T`), `into_iter()` consumes (`T`), `iter_mut()` borrows mutably (`&mut T`)
- `HashMap<K,V>` — `insert`, `get` returns `Option<&V>`, `entry().or_insert()` for conditional inserts
- `HashSet<T>` — deduplication; set operations via `intersection`, `union`, `difference`
- Iterators are **lazy** — no work until consumed
- `map` transforms, `filter` keeps, `flat_map` maps and flattens, `fold` accumulates
- `collect()` needs a type annotation or turbofish to know what to build
- Chain adaptors to build readable data pipelines

---

# What's Next — Episode 6

**Error Handling with Result & Option**

- `Result<T, E>` — how Rust encodes recoverable errors
- `unwrap()` and `expect()` — and when NOT to use them
- The `?` operator — propagate errors without boilerplate
- Custom error types
- `thiserror` — derive ergonomic error types

**The Debugger Diary** — Rust from Scratch
_"Understand the tools, not just the syntax."_
