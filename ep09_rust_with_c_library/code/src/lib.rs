use std::os::raw::{c_double, c_int};

extern "C" {
    fn add(a: c_int, b: c_int) -> c_int;
    fn average(values: *const c_double, len: usize) -> c_double;
}

pub fn safe_add(a: i32, b: i32) -> i32 {
    unsafe { add(a, b) }
}

pub fn safe_average(values: &[f64]) -> f64 {
    unsafe { average(values.as_ptr(), values.len()) }
}

#[no_mangle]
pub extern "C" fn rust_square(x: c_int) -> c_int {
    x * x
}
