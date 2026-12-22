enum Payment {
    Cash,
    Card(String),
    Transfer { bank: u16, account: u32 },
}

fn describe(payment: &Payment) -> String {
    match payment {
        Payment::Cash => String::from("cash"),
        Payment::Card(number) => format!("card {number}"),
        // Remove this arm to see error E0004.
        Payment::Transfer { bank, account } => format!("transfer to {bank}/{account}"),
    }
}

fn classify(temperature: i32) -> &'static str {
    match temperature {
        i32::MIN..=0 => "freezing",
        1..=15 => "cold",
        t if t % 2 == 0 => "mild and even",
        20 | 25 | 30 => "a round number",
        _ => "warm",
    }
}

fn main() {
    println!("{}", describe(&Payment::Cash));
    println!("{}", describe(&Payment::Card(String::from("4242"))));
    println!(
        "{}",
        describe(&Payment::Transfer {
            bank: 1,
            account: 9876
        })
    );

    for t in [-3, 10, 18, 25, 31] {
        println!("{t}: {}", classify(t));
    }
}
