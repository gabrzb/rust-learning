use std::rc::Rc;

struct Notice(&'static str);

impl Drop for Notice {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let config = Rc::new(Notice("config"));
    println!("owners: {}", Rc::strong_count(&config));

    let editor = Rc::clone(&config);
    println!("owners: {}", Rc::strong_count(&config));
    println!("same address: {}", Rc::ptr_eq(&config, &editor));

    drop(config);
    println!("config is gone, owners: {}", Rc::strong_count(&editor));
    drop(editor);
    println!("editor is gone");

    let mut mine = Rc::new(vec![1, 2]);
    let yours = Rc::clone(&mine);
    Rc::make_mut(&mut mine).push(3);
    println!("{mine:?} {yours:?}");
}
