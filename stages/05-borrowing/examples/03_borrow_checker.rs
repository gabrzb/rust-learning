fn main() {
    let mut scores = vec![10, 20, 30];

    let first = &scores[0];
    println!("first: {first}"); // last use: the borrow ends here
    scores.push(40);
    println!("after the push: {scores:?}");

    // Move the `println!` above to after the `push` to see error E0502.

    let mut names = vec![String::from("Ana"), String::from("Bia")];
    let borrowed = &names[0];
    println!("borrowed: {borrowed}");
    let taken = names.remove(0);
    println!("taken: {taken}, left: {names:?}");
}
