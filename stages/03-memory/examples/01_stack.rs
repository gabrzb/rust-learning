fn square(n: u64) -> u64 {
    println!("  square: n is at {:p}", &n);
    n * n
}

fn main() {
    let a = 1_u64;
    println!("main: a is at {:p}", &a);
    println!("square returned {}", square(4));

    println!();
    println!("bytes each value takes on the stack:");
    println!("  i32       {}", size_of::<i32>());
    println!("  char      {}", size_of::<char>());
    println!("  [u8; 100] {}", size_of::<[u8; 100]>());
    println!("  String    {}", size_of::<String>());
    println!("  Vec<u64>  {}", size_of::<Vec<u64>>());

    println!();
    let text = String::from("rust");
    println!("the variable `text` is at {:p}", &text);
    println!("its content is at         {:p}", text.as_ptr());
}
