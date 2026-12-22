const MAX_RETRIES: u32 = 3;

fn main() {
    let mut count = 1;
    println!("count = {count}");
    count += 1;
    println!("count = {count}, out of {MAX_RETRIES}");

    // Three different variables with the same name.
    let input = " 42 ";
    let input = input.trim();
    let input: u32 = input.parse().unwrap();
    println!("input + 1 = {}", input + 1);

    {
        let count = "another one";
        println!("inside the block: {count}");
    }
    println!("outside the block: {count}");
}
