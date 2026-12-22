# HashMap

A `HashMap<K, V>` finds a value by its key without going through all the others. It isn't available automatically, so it needs a `use`:

```rust
use std::collections::HashMap;

let mut ages = HashMap::new();
ages.insert(String::from("Ana"), 30);
ages.insert(String::from("Bia"), 25);

println!("{:?}", ages.get("Ana"));  // Some(30)
println!("{:?}", ages.get("Caio")); // None
ages.remove("Bia");
println!("{}", ages.contains_key("Bia")); // false
```

`insert` moves the key and the value into the map. To look something up, a reference is enough, and a `&str` works even when the key is a `String`. Inserting an existing key replaces the value and returns the old one.

## entry: look up and insert at once

Counting things is the classic use of a map. `entry` goes to the position of the key, and `or_insert` fills it in if it is empty:

```rust
use std::collections::HashMap;

let mut count = HashMap::new();
for word in "to be or not to be".split_whitespace() {
    *count.entry(word).or_insert(0) += 1;
}

println!("{} {}", count["to"], count["or"]); // 2 1
```

`or_insert` returns a `&mut` to the value, hence the `*`. When the initial value is the default one for its type, `or_default()` says the same: it starts numbers at 0 and lists empty.

## The order changes

Going through a `HashMap` gives the pairs in no particular order, and it changes on every run. That is on purpose: the hash function starts from a random number, which prevents an attacker from choosing keys that make the map slow.

If the order matters, there is `BTreeMap`, with almost the same methods and the keys always sorted:

```rust
use std::collections::BTreeMap;

let ages = BTreeMap::from([("Bia", 25), ("Ana", 30)]);
println!("{ages:?}"); // {"Ana": 30, "Bia": 25}
```

## Which types can be a key

Those that implement `Eq` and `Hash`: integers, `bool`, `char`, text, and structs with `#[derive(PartialEq, Eq, Hash)]`. `f64` can't, because `NaN` isn't equal to itself.

When only the keys matter, use a `HashSet`. Its `insert` returns `false` if the item was already there.

```bash
cargo run -p s07-collections-and-modules --example 03_hashmap
```

Next: [Modules](04-modules.md)
