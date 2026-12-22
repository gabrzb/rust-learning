//! Exercises on the basics. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

/// Exercise 1: convert Celsius to Fahrenheit. Multiply by 9/5 and add 32.
/// Watch out: `9 / 5` between integers is 1.
pub fn to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

/// Exercise 2: return the average of `a` and `b`, rounded down.
/// `a + b` may not fit in a `u8`.
pub fn average(a: u8, b: u8) -> u8 {
    todo!()
}

/// Exercise 3: a year is a leap year if it is divisible by 4, except when it is
/// divisible by 100 and not by 400.
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}

/// Exercise 4: add up the decimal digits of `n`. For 507, return 12.
pub fn digit_sum(n: u32) -> u32 {
    todo!()
}

/// Exercise 5: starting at `n`, halve it if it is even, or triple it and add 1
/// if it is odd. Return how many steps it takes to reach 1.
/// `n` is always 1 or more.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

/// Exercise 6: find `a` and `b` between 1 and `limit`, with `a <= b`, such that
/// `a * b == product`. Return the pair with the smallest `a`, or `(0, 0)` if
/// there is none.
pub fn find_factors(product: u32, limit: u32) -> (u32, u32) {
    todo!()
}
