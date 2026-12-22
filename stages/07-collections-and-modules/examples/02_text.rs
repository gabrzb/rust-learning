fn main() {
    let word = "café";
    println!("{} bytes, {} chars", word.len(), word.chars().count());
    println!("bytes: {:?}", word.as_bytes());

    for (position, c) in word.char_indices() {
        println!("byte {position}: {c}, takes {}", c.len_utf8());
    }

    if let Some(i) = word.find('f') {
        println!("before the f: {}", &word[..i]);
    }

    let line = "  milk, bread ,eggs ";
    for item in line.split(',') {
        println!("[{}]", item.trim());
    }
}
