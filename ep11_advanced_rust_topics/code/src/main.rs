use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

// ---------------------------------------------------------------------
// 1. Lifetimes on a struct
// ---------------------------------------------------------------------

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

// ---------------------------------------------------------------------
// 2. Box<T> — recursive type that would have infinite size without it
// ---------------------------------------------------------------------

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

// ---------------------------------------------------------------------
// 3. Rc<RefCell<T>> — shared, mutable tree (single-threaded)
// ---------------------------------------------------------------------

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

// ---------------------------------------------------------------------
// 4. Arc<Mutex<T>> — shared, mutable state across threads
// ---------------------------------------------------------------------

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

// ---------------------------------------------------------------------
// 5. unsafe — raw pointer dereference
// ---------------------------------------------------------------------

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

// ---------------------------------------------------------------------
// 6. macro_rules! — a small declarative macro
// ---------------------------------------------------------------------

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

fn main() {
    demo_lifetimes();
    demo_box();
    demo_shared_tree();
    demo_threaded_counter();
    demo_unsafe();
    demo_macro();
}
