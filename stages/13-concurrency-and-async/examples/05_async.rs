use std::time::{Duration, Instant};
use tokio::time::{sleep, timeout};

async fn fetch(id: u32) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("page {id}")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    fetch(1).await;
    fetch(2).await;
    println!("in a row: {} ms", start.elapsed().as_millis());

    let start = Instant::now();
    let (a, b) = tokio::join!(fetch(1), fetch(2));
    println!("together: {} ms ({a}, {b})", start.elapsed().as_millis());

    // A thousand waits at the same time, on a few threads.
    let start = Instant::now();
    let tasks: Vec<_> = (0..1000).map(|id| tokio::spawn(fetch(id))).collect();
    let mut bytes = 0;
    for task in tasks {
        bytes += task.await.unwrap().len();
    }
    println!(
        "a thousand: {} ms, {bytes} bytes",
        start.elapsed().as_millis()
    );

    let gave_up = timeout(Duration::from_millis(20), fetch(1)).await;
    println!("gave up? {}", gave_up.is_err());
}
