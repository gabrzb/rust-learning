use s12_smart_pointers::*;
use std::rc::Rc;

#[test]
fn ex1_expression() {
    use Expression::*;
    let expression = Add(
        Box::new(Number(1)),
        Box::new(Multiply(Box::new(Number(2)), Box::new(Number(3)))),
    );
    assert_eq!(expression.evaluate(), 7);
    assert_eq!(Number(-4).evaluate(), -4);
}

#[test]
fn ex2_tree() {
    let mut tree = Tree::default();
    assert!(!tree.contains(5));

    for value in [5, 2, 8, 1, 3, 9] {
        assert!(tree.insert(value), "{value} is new");
    }
    assert!(!tree.insert(3), "3 was already there");

    for value in [5, 2, 8, 1, 3, 9] {
        assert!(tree.contains(value), "{value} should be there");
    }
    assert!(!tree.contains(4));
}

#[test]
fn ex3_open_windows() {
    let document = Rc::new(String::from("text"));
    let windows = open_windows(&document, 3);

    assert_eq!(windows.len(), 3);
    assert_eq!(Rc::strong_count(&document), 4);
    assert!(windows.iter().all(|w| Rc::ptr_eq(&w.document, &document)));

    drop(windows);
    assert_eq!(Rc::strong_count(&document), 1);
}

#[test]
fn ex4_log() {
    let log = Log::default();
    let (a, b) = (&log, &log);
    a.write("one");
    b.write("two");
    assert_eq!(log.take(), ["one", "two"]);
    assert!(log.take().is_empty());

    log.write("three");
    assert_eq!(log.take(), ["three"]);
}

#[test]
fn ex5_folder() {
    let root = Folder::new("home");
    let ana = Folder::create_in(&root, "ana");
    let music = Folder::create_in(&ana, "music");
    Folder::create_in(&root, "bia");

    assert_eq!(root.path(), "home");
    assert_eq!(music.path(), "home/ana/music");
    assert_eq!(root.child_count(), 2);

    assert_eq!(
        Rc::strong_count(&root),
        1,
        "a child is keeping its parent alive"
    );

    let watcher = Rc::downgrade(&root);
    drop(root);
    assert!(watcher.upgrade().is_none(), "the root leaked");
    assert_eq!(music.path(), "ana/music");
}
