#[allow(dead_code)] // here the fields are only read by `Debug`
#[derive(Debug)]
enum Payment {
    Cash,
    Card(String),
    Transfer { bank: u16, account: u32 },
}

fn main() {
    let payments = [
        Payment::Cash,
        Payment::Card(String::from("4242")),
        Payment::Transfer {
            bank: 1,
            account: 9876,
        },
    ];

    for payment in &payments {
        println!("{payment:?}");
    }

    println!("a String takes  {} bytes", size_of::<String>());
    println!("a Payment takes {} bytes", size_of::<Payment>());
}
