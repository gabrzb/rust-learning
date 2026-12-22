//! Exercises on closures and iterators. Replace each `todo!()` with your
//! solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

use std::num::ParseIntError;

/// Exercise 1: apply `f` to `value`, `times` times in a row.
pub fn apply(times: u32, value: i32, f: impl Fn(i32) -> i32) -> i32 {
    todo!()
}

/// Exercise 2: return a closure that gives `start` on the first call,
/// `start + 1` on the second, and so on.
pub fn counter(start: u32) -> impl FnMut() -> u32 {
    || todo!()
}

/// Exercise 3: add up the squares of the even numbers.
pub fn sum_even_squares(numbers: &[i32]) -> i32 {
    todo!()
}

#[derive(Debug)]
pub struct Person {
    pub name: String,
    pub age: u32,
}

/// Exercise 4: return the names of those who are at least `min_age` years old,
/// in the order of the list and without copying the text.
pub fn names_from_age(people: &[Person], min_age: u32) -> Vec<&str> {
    todo!()
}

/// Exercise 5: turn all the texts into numbers, or return the first error.
pub fn parse_all(texts: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    todo!()
}

/// Exercise 6: return the positions of the items equal to `target`.
pub fn positions<T: PartialEq>(items: &[T], target: &T) -> Vec<usize> {
    todo!()
}

/// Exercise 7: the sequence 0, 1, 1, 2, 3, 5, 8... in which each number is the
/// sum of the previous two. It ends when the next one doesn't fit in a `u64`.
pub struct Fibonacci {
    // Choose the fields. `current: Option<u64>` can help with the end.
}

impl Fibonacci {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        todo!()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}
