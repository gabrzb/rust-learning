//! Solutions for stage 2.

pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

// The sum of two `u8` always fits in a `u16`, and the average fits in a `u8`
// again. That is why this `as` loses nothing.
pub fn average(a: u8, b: u8) -> u8 {
    ((u16::from(a) + u16::from(b)) / 2) as u8
}

// The conditions already give a `bool`, so there is no need for `if`.
// `year % 4 == 0` is just as correct. Clippy prefers `is_multiple_of`.
pub fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

// `% 10` gives the last digit and `/ 10` removes it.
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn collatz_steps(n: u64) -> u32 {
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

// `return` leaves both loops at once, with no need for a label.
// `b` starts at `a`, which guarantees `a <= b`.
pub fn find_factors(product: u32, limit: u32) -> (u32, u32) {
    for a in 1..=limit {
        for b in a..=limit {
            if a * b == product {
                return (a, b);
            }
        }
    }
    (0, 0)
}
