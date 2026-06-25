fn main() {
    // --- let vs let mut ---
    let name = "Alice";
    let mut age = 30;
    age += 1;
    println!("Name: {name}, Age: {age}");

    // Shadowing — rebind without mut
    let x = 5;
    let x = x * 2;
    println!("Shadowed x: {x}");

    // --- Type inference and explicit annotations ---
    let count = 42_i32;
    let big: i64 = 10_000_000_000;
    let ratio = 3.14_f64;
    let flag = true;
    let letter = 'R';
    println!("count={count} big={big} ratio={ratio} flag={flag} letter={letter}");

    // --- Tuples ---
    let point: (i32, i32) = (10, 20);
    let (px, py) = point;
    println!("Point: ({px}, {py}), via index: {}", point.0);

    let record: (&str, i32, bool) = ("Alice", 30, true);
    let (rname, rage, ractive) = record;
    println!("Record: {rname}, {rage}, {ractive}");

    // --- Arrays ---
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    println!("First day: {}, total: {}", days[0], days.len());
    let zeros = [0_i32; 5];
    println!("Zeros: {zeros:?}");

    // --- Ownership: move ---
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved — s1 is no longer valid
    println!("s2 after move: {s2}");
    // println!("{s1}"); // would not compile

    // Explicit clone for deep copy
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3={s3} s4={s4}"); // both valid

    // --- Copy types ---
    let a = 42;
    let b = a; // copied — a is still valid
    println!("a={a} b={b}");

    // --- References and borrowing ---
    let owned = String::from("borrow me");
    let len = compute_len(&owned); // borrow — owned stays valid
    println!("'{owned}' has {len} characters");

    // --- Mutable references ---
    let mut greeting = String::from("hello");
    append_exclamation(&mut greeting);
    println!("{greeting}");

    // --- String vs &str ---
    let literal: &str = "I am a literal";
    let owned_str: String = String::from("I am owned");
    let borrowed: &str = &owned_str; // borrow String as &str
    print_str(literal);
    print_str(borrowed);
    print_str(&owned_str); // &String coerces to &str automatically

    // --- Slices ---
    let sentence = String::from("hello world");
    let first = first_word(&sentence);
    println!("First word: {first}");

    let nums = [10, 20, 30, 40, 50];
    let mid = &nums[1..4];
    println!("Mid slice: {mid:?}");
    sum_slice(mid);
}

fn compute_len(s: &String) -> usize {
    s.len()
}

fn append_exclamation(s: &mut String) {
    s.push_str("!!!");
}

fn print_str(s: &str) {
    println!("str: {s}");
}

fn first_word(s: &str) -> &str {
    for (i, byte) in s.bytes().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s // no space found — whole string is one word
}

fn sum_slice(nums: &[i32]) {
    let total: i32 = nums.iter().sum();
    println!("Sum of {:?} = {total}", nums);
}
