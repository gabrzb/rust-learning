fn main() {
    let s1 = String::from("rust");
    println!("s1 points to {:p}", s1.as_ptr());

    let s2 = s1;
    println!("s2 points to {:p}", s2.as_ptr());

    // Uncomment to see error E0382:
    // println!("{s1}");

    // Storing a value in a collection is a move too.
    let names = vec![s2];
    println!("{names:?}");

    // A `mut` variable emptied by a move can take another value.
    let mut color = String::from("blue");
    let old = color;
    color = String::from("green");
    println!("{old} -> {color}");
}
