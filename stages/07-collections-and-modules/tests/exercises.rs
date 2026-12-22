use s07_collections_and_modules::*;

#[test]
fn ex1_unique() {
    assert_eq!(unique(&[3, 1, 3, 2, 1]), [3, 1, 2]);
    assert_eq!(unique(&[]), []);
}

#[test]
fn ex2_word_count() {
    let count = word_count("The cat and the  dog");
    assert_eq!(count.len(), 4);
    assert_eq!(count["the"], 2);
    assert_eq!(count["dog"], 1);
    assert!(word_count("  ").is_empty());
}

#[test]
fn ex3_most_frequent() {
    assert_eq!(most_frequent(&[1, 2, 2, 3]), Some(2));
    assert_eq!(most_frequent(&[5, 4, 5, 4, 9]), Some(4));
    assert_eq!(most_frequent(&[-1]), Some(-1));
    assert_eq!(most_frequent(&[]), None);
}

#[test]
fn ex4_truncate() {
    assert_eq!(truncate("rust", 2), "ru");
    assert_eq!(truncate("rust", 10), "rust");
    assert_eq!(truncate("café au lait", 4), "café");
    assert_eq!(truncate("日本語", 2), "日本");
    assert_eq!(truncate("rust", 0), "");
}

#[test]
fn ex5_group_by_length() {
    let groups = group_by_length(&["to", "be", "or", "café", "rust"]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[&2], ["to", "be", "or"]);
    assert_eq!(groups[&4], ["café", "rust"]);
}

#[test]
fn ex6_inventory() {
    let mut stock = Inventory::default();
    stock.add("apple", 3);
    stock.add("apple", 2);
    stock.add("pear", 1);
    stock.add("ghost", 0);

    assert_eq!(stock.quantity("apple"), 5);
    assert_eq!(stock.quantity("banana"), 0);
    assert_eq!(stock.product_count(), 2, "zero units shouldn't be stored");

    assert!(!stock.remove("apple", 6));
    assert_eq!(stock.quantity("apple"), 5);

    assert!(stock.remove("apple", 5));
    assert_eq!(stock.product_count(), 1);
    assert!(!stock.remove("banana", 1));
}
