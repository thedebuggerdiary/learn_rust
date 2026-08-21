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
