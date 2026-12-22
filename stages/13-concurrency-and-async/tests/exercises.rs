use s13_concurrency_and_async::*;
use std::collections::HashSet;
use std::sync::{Arc, Barrier, Mutex};
use std::thread;
use std::time::Duration;
use tokio::time::Instant;

#[test]
fn ex1_parallel_sum() {
    let numbers: Vec<u64> = (1..=1000).collect();
    for threads in [1, 3, 4, 2000] {
        assert_eq!(
            parallel_sum(&numbers, threads),
            500_500,
            "{threads} threads"
        );
    }
    assert_eq!(parallel_sum(&[], 4), 0);
}

#[test]
fn ex2_run_jobs() {
    let ids = Arc::new(Mutex::new(HashSet::new()));
    let jobs = [30, 10, 20].map(|n| {
        let ids = Arc::clone(&ids);
        Box::new(move || {
            ids.lock().unwrap().insert(thread::current().id());
            n
        }) as Box<dyn FnOnce() -> i32 + Send>
    });

    assert_eq!(run_jobs(jobs.into()), [10, 20, 30]);

    let ids = ids.lock().unwrap();
    assert_eq!(ids.len(), 3, "each job needs its own thread");
    assert!(!ids.contains(&thread::current().id()));
    assert!(run_jobs(vec![]).is_empty());
}

#[test]
fn ex3_count_words() {
    let count = count_words(vec!["to be or".into(), "not to be".into(), "".into()]);
    assert_eq!(count.len(), 4);
    assert_eq!((count["to"], count["be"], count["not"]), (2, 2, 1));
}

// The clock is paused: it jumps ahead when everyone is waiting, so the time
// measured is exact and the tests don't really wait.
#[tokio::test(start_paused = true)]
async fn ex4_fetch_all() {
    let start = Instant::now();
    let pages = fetch_all(vec![3, 1, 2]).await;
    assert_eq!(pages, ["page 3", "page 1", "page 2"]);
    assert!(
        start.elapsed() < Duration::from_millis(200),
        "the pages were fetched one after the other"
    );
}

#[tokio::test(start_paused = true)]
async fn ex5_fetch_within() {
    let page = fetch_within(7, Duration::from_millis(500)).await;
    assert_eq!(page.as_deref(), Some("page 7"));

    let start = Instant::now();
    assert_eq!(fetch_within(7, Duration::from_millis(10)).await, None);
    assert!(
        start.elapsed() < Duration::from_millis(100),
        "it didn't give up"
    );
}

// Each job waits for the other, so this only ends if they run at the same time.
#[test]
fn ex2_jobs_run_at_the_same_time() {
    let barrier = Arc::new(Barrier::new(2));
    let jobs = [1, 2].map(|n| {
        let barrier = Arc::clone(&barrier);
        Box::new(move || {
            barrier.wait();
            n
        }) as Box<dyn FnOnce() -> i32 + Send>
    });
    assert_eq!(run_jobs(jobs.into()), [1, 2]);
}
