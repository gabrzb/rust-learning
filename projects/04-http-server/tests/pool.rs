// `ThreadPool` only has a `Drop` once you write it.
#![allow(clippy::drop_non_drop, clippy::forget_non_drop)]

use httpserver::ThreadPool;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(5);

#[test]
fn drop_waits_for_all_the_jobs() {
    let count = Arc::new(AtomicU32::new(0));
    let pool = ThreadPool::new(2);
    for _ in 0..20 {
        let count = Arc::clone(&count);
        pool.execute(move || {
            thread::sleep(Duration::from_millis(2));
            count.fetch_add(1, Ordering::SeqCst);
        });
    }
    drop(pool);
    assert_eq!(count.load(Ordering::SeqCst), 20);
}

// Each job waits for the others, so they only end if they run together.
#[test]
fn jobs_run_at_the_same_time() {
    let pool = ThreadPool::new(3);
    let barrier = Arc::new(Barrier::new(3));
    let (sender, receiver) = mpsc::channel();
    for _ in 0..3 {
        let (barrier, sender) = (Arc::clone(&barrier), sender.clone());
        pool.execute(move || {
            barrier.wait();
            sender.send(()).unwrap();
        });
    }
    for _ in 0..3 {
        let result = receiver.recv_timeout(LIMIT);
        if result.is_err() {
            std::mem::forget(pool); // dropping it would wait forever
            panic!("the jobs are running one at a time");
        }
    }
}

#[test]
fn a_panic_does_not_take_the_thread_away() {
    let pool = ThreadPool::new(1);
    pool.execute(|| panic!("this message is part of the test"));

    let (sender, receiver) = mpsc::channel();
    pool.execute(move || sender.send(42).unwrap());
    assert_eq!(receiver.recv_timeout(LIMIT), Ok(42));
}

#[test]
fn refuses_zero_threads() {
    let error = std::panic::catch_unwind(|| drop(ThreadPool::new(0))).unwrap_err();
    let message = error.downcast_ref::<&str>().copied();
    assert_ne!(message, Some("not yet implemented"));
}
