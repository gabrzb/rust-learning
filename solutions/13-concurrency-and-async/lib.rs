//! Solutions for stage 13.

use std::collections::HashMap;
use std::sync::{Mutex, mpsc};
use std::thread;
use std::time::Duration;

// `div_ceil` rounds up, so there are never more chunks than threads. `max(1)`
// covers the empty list.
pub fn parallel_sum(numbers: &[u64], threads: usize) -> u64 {
    let size = numbers.len().div_ceil(threads).max(1);
    thread::scope(|s| {
        // The first `collect` starts all the threads. Without it, the lazy
        // iterator would start one, wait for it, and only then start the next.
        let handles: Vec<_> = numbers
            .chunks(size)
            .map(|chunk| s.spawn(|| chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

pub fn run_jobs(jobs: Vec<Box<dyn FnOnce() -> i32 + Send>>) -> Vec<i32> {
    let (sender, receiver) = mpsc::channel();
    for job in jobs {
        let sender = sender.clone();
        thread::spawn(move || sender.send(job()).unwrap());
    }
    drop(sender);

    let mut results: Vec<i32> = receiver.iter().collect();
    results.sort();
    results
}

// Each thread counts its own text without locking, and locks only once to add
// the result. Locking for each word also works, but the threads would spend
// the time waiting for each other.
pub fn count_words(texts: Vec<String>) -> HashMap<String, usize> {
    let total = Mutex::new(HashMap::new());
    thread::scope(|s| {
        for text in &texts {
            s.spawn(|| {
                let mut count = HashMap::new();
                for word in text.split_whitespace() {
                    *count.entry(word).or_insert(0) += 1;
                }

                let mut total = total.lock().unwrap();
                for (word, times) in count {
                    *total.entry(word.to_string()).or_insert(0) += times;
                }
            });
        }
    });
    total.into_inner().unwrap()
}

pub async fn fetch(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("page {id}")
}

// `spawn` starts each task right away. Waiting for them in order keeps the
// order of the results, no matter which one ends first.
pub async fn fetch_all(ids: Vec<u32>) -> Vec<String> {
    let tasks: Vec<_> = ids.into_iter().map(|id| tokio::spawn(fetch(id))).collect();
    let mut pages = Vec::new();
    for task in tasks {
        pages.push(task.await.unwrap());
    }
    pages
}

pub async fn fetch_within(id: u32, limit: Duration) -> Option<String> {
    tokio::time::timeout(limit, fetch(id)).await.ok()
}
