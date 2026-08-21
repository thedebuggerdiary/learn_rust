use ep09_rust_with_c_library::{safe_add, safe_average};

fn main() {
    let sum = safe_add(4, 7);
    println!("add(4, 7) = {sum}");

    let values = [1.0, 2.0, 3.0, 4.0, 5.0];
    let avg = safe_average(&values);
    println!("average(&values) = {avg}");
}
