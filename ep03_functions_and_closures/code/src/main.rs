fn main() {
    // --- Basic functions ---
    println!("add(3, 4) = {}", add(3, 4));
    greet("Debugger Diary");

    // --- Expressions vs statements ---
    let y = {
        let a = 3;
        let b = 4;
        a * a + b * b  // expression — value of the block
    };
    println!("y (3²+4²) = {y}");  // 25

    println!("double(7) = {}", double(7));

    // if as an expression
    let x = 10;
    let label = if x > 0 { "positive" } else { "non-positive" };
    println!("x is {label}");

    // --- Early return ---
    println!("safe_divide(10, 2) = {}", safe_divide(10.0, 2.0));
    println!("safe_divide(10, 0) = {}", safe_divide(10.0, 0.0));

    // --- Multiple return values ---
    let data = [3, 1, 4, 1, 5, 9, 2, 6];
    let (lo, hi) = min_max(&data);
    println!("min={lo} max={hi}");

    // --- Basic closures ---
    let double_it = |x: i32| x * 2;
    let square = |x: i32| x * x;
    println!("double_it(5) = {}", double_it(5));
    println!("square(5)    = {}", square(5));

    // Multi-line closure
    let transform = |s: &str| {
        let trimmed = s.trim();
        format!("[{}]", trimmed.to_uppercase())
    };
    println!("{}", transform("  hello world  "));

    // --- Closure capturing environment ---
    let threshold = 4;
    let is_big = |x: i32| x > threshold;
    println!("is_big(3) = {}", is_big(3));
    println!("is_big(7) = {}", is_big(7));
    println!("threshold is still: {threshold}");

    // --- FnMut — mutable capture ---
    let mut total = 0;
    let mut accumulate = |n: i32| {
        total += n;
        total
    };
    println!("running total: {} {} {}", accumulate(5), accumulate(10), accumulate(3));
    drop(accumulate); // end the mutable borrow of total
    println!("final total: {total}");

    // --- move closure ---
    let name = String::from("Alice");
    let greet_fn = move || println!("Hello, {name}!");
    greet_fn();
    // name is moved — cannot use it here

    // --- Higher-order functions ---
    println!("apply double to 5: {}", apply(|x| x * 2, 5));
    println!("apply square to 5: {}", apply(|x| x * x, 5));

    let nums = vec![1, 2, 3, 4, 5];
    let doubled = transform_vec(&nums, |x| x * 2);
    let squared = transform_vec(&nums, |x| x * x);
    println!("doubled: {doubled:?}");
    println!("squared: {squared:?}");

    // --- Returning closures ---
    let add5 = make_adder(5);
    let add10 = make_adder(10);
    println!("add5(3) = {}", add5(3));
    println!("add10(3) = {}", add10(3));

    // --- Full pipeline ---
    let scores = vec![45, 78, 23, 91, 67, 55, 88];
    let results = score_pipeline(&scores, 60, 100);
    println!("\nScores above cutoff:");
    for r in &results {
        println!("  {r}");
    }
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn double(x: i32) -> i32 {
    x * 2  // trailing expression — no semicolon
}

fn safe_divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        return 0.0;  // early return
    }
    a / b
}

fn min_max(nums: &[i32]) -> (i32, i32) {
    let mut min = nums[0];
    let mut max = nums[0];
    for &n in nums {
        if n < min { min = n; }
        if n > max { max = n; }
    }
    (min, max)
}

fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn transform_vec(data: &[i32], f: impl Fn(i32) -> i32) -> Vec<i32> {
    data.iter().map(|&x| f(x)).collect()
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn score_pipeline(scores: &[i32], cutoff: i32, max_score: i32) -> Vec<String> {
    scores
        .iter()
        .filter(|&&s| s >= cutoff)
        .map(|&s| {
            let pct = (s * 100) / max_score;
            format!("{s} ({pct}%)")
        })
        .collect()
}
