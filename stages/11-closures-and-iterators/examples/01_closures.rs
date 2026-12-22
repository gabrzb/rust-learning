fn adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn main() {
    let limit = 10;
    let above = |n: i32| n > limit;
    println!("{} {}", above(3), above(30));

    let mut names = vec![String::from("Ana")];
    let mut register = |name: &str| names.push(name.to_string());
    register("Bia");
    register("Caio");
    println!("{names:?}");

    let add_five = adder(5);
    println!("{}", add_five(10));

    let owned = String::from("only mine");
    let holder = move || owned.len();
    // `owned` was moved into the closure and can't be used here.
    println!("{} {}", holder(), holder());
}
