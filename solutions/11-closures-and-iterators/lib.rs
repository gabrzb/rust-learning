//! Solutions for stage 11.

use std::num::ParseIntError;

// `(0..times).fold(value, |v, _| f(v))` does the same.
pub fn apply(times: u32, value: i32, f: impl Fn(i32) -> i32) -> i32 {
    let mut value = value;
    for _ in 0..times {
        value = f(value);
    }
    value
}

// `move` takes `next` into the closure, and each counter has its own.
pub fn counter(start: u32) -> impl FnMut() -> u32 {
    let mut next = start;
    move || {
        next += 1;
        next - 1
    }
}

pub fn sum_even_squares(numbers: &[i32]) -> i32 {
    numbers
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

#[derive(Debug)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

pub fn names_from_age(people: &[Person], min_age: u32) -> Vec<&str> {
    people
        .iter()
        .filter(|person| person.age >= min_age)
        .map(|person| person.name.as_str())
        .collect()
}

// The return type tells both `parse` and `collect` what to produce.
pub fn parse_all(texts: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    texts.iter().map(|text| text.parse()).collect()
}

pub fn positions<T: PartialEq>(items: &[T], target: &T) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| *item == target)
        .map(|(i, _)| i)
        .collect()
}

pub struct Fibonacci {
    current: Option<u64>,
    next: Option<u64>,
}

impl Fibonacci {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            current: Some(0),
            next: Some(1),
        }
    }
}

// `?` ends the sequence when there is no current number. If the sum doesn't
// fit, `checked_add` leaves a `None` that is found two calls later, after the
// numbers that did fit were handed out.
impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.current?;
        let after = self.next.and_then(|next| current.checked_add(next));
        self.current = self.next;
        self.next = after;
        Some(current)
    }
}
