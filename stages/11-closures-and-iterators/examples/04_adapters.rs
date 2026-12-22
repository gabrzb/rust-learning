use std::collections::HashMap;

fn main() {
    let names = ["Ana", "Bia", "Caio"];
    let ages = [30, 17, 45];

    let adults: Vec<&str> = names
        .iter()
        .zip(ages)
        .filter(|(_, age)| *age >= 18)
        .map(|(name, _)| *name)
        .collect();
    println!("{adults:?}");

    println!("sum: {}", ages.iter().sum::<i32>());
    println!("longest: {:?}", names.iter().max_by_key(|name| name.len()));
    println!("any over 40? {}", ages.iter().any(|age| *age > 40));

    let lengths: HashMap<&str, usize> = names.iter().map(|n| (*n, n.len())).collect();
    println!("Caio has {} letters", lengths["Caio"]);

    let letters: String = ["ab", "cd"].iter().flat_map(|t| t.chars()).rev().collect();
    println!("{letters}");

    for list in [vec!["1", "2"], vec!["1", "x", "3"]] {
        let numbers: Result<Vec<i32>, _> = list.iter().map(|t| t.parse::<i32>()).collect();
        println!("{numbers:?}");
    }
}
