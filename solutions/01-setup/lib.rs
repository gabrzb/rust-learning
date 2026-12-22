//! Solutions for stage 1.

// The last expression, without a semicolon, is the return value (stage 2).
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
