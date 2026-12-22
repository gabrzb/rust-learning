//! Exercises on concurrency. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

use std::collections::HashMap;
use std::time::Duration;

/// Exercise 1: add up the numbers by splitting the list among `threads`
/// threads, without copying it. `threads` is always 1 or more.
/// `numbers.chunks(size)` splits a slice, and `size` can't be zero.
pub fn parallel_sum(numbers: &[u64], threads: usize) -> u64 {
    todo!()
}

/// Exercise 2: run each job in its own thread and gather the results through a
/// channel. Return them in ascending order.
pub fn run_jobs(jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>) -> Vec<i32> {
    todo!()
}

/// Exercise 3: count the words of all the texts, with one thread for each text
/// and a single `HashMap` shared between them. Words are separated by spaces.
pub fn count_words(texts: Vec<String>) -> HashMap<String, usize> {
    todo!()
}

/// Simulates a slow answer from the network. Use it in the next exercises.
pub async fn fetch(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("page {id}")
}

/// Exercise 4: fetch all the pages at the same time and return them in the
/// order of the `ids`.
pub async fn fetch_all(ids: Vec<u32>) -> Vec<String> {
    todo!()
}

/// Exercise 5: fetch a page, or return `None` if it takes longer than `limit`.
pub async fn fetch_within(id: u32, limit: Duration) -> Option<String> {
    todo!()
}
