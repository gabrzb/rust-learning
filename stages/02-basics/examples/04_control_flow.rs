fn main() {
    let hour = 14;
    let period = if hour < 12 { "morning" } else { "afternoon" };
    println!("{period}");

    for i in (1..=3).rev() {
        println!("{i}...");
    }

    let mut n = 1;
    let first_above_100 = loop {
        n *= 2;
        if n > 100 {
            break n;
        }
    };
    println!("first power of 2 above 100: {first_above_100}");

    'rows: for row in 1..=3 {
        for column in 1..=3 {
            if row * column == 4 {
                println!("found at {row}, {column}");
                break 'rows;
            }
        }
    }
}
