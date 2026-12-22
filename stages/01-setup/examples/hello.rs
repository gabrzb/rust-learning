fn main() {
    let name = "world";
    println!("Hello, {name}!");

    // `{:?}` prints the debugging representation, quotes included.
    println!("name = {name:?}");

    // `dbg!` also shows the file, the line and the expression.
    dbg!(name.len() * 2);
}
