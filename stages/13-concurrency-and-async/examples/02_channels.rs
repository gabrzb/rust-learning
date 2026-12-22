use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (sender, receiver) = mpsc::channel();

    for id in 1..=3 {
        let sender = sender.clone();
        thread::spawn(move || {
            for step in 1..=2 {
                sender.send(format!("worker {id}, step {step}")).unwrap();
                thread::sleep(Duration::from_millis(10));
            }
        });
    }
    drop(sender); // comment this line out and the program never ends

    // Run it more than once: the order between workers changes.
    for message in receiver {
        println!("{message}");
    }
    println!("all the senders are gone");
}
