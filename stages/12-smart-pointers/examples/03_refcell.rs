use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let list = RefCell::new(vec![1, 2]);
    list.borrow_mut().push(3);
    println!("{:?}", list.borrow());

    {
        let _reading = list.borrow();
        println!("can write? {}", list.try_borrow_mut().is_ok());
    }
    println!("and now? {}", list.try_borrow_mut().is_ok());

    let account = Rc::new(RefCell::new(100));
    let ana = Rc::clone(&account);
    let bia = Rc::clone(&account);
    *ana.borrow_mut() -= 30;
    *bia.borrow_mut() += 5;
    println!("balance: {}", account.borrow());
}
