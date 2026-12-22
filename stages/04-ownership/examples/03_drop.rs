struct Notice(&'static str);

impl Drop for Notice {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    println!("-- end of scope");
    {
        let _a = Notice("a");
        let _b = Notice("b");
        let _c = Notice("c");
    }

    println!("-- early drop");
    let d = Notice("d");
    drop(d);
    println!("d is gone");

    println!("-- after a move");
    {
        let e = Notice("e");
        let _f = e;
    } // one notice only: `e` has nothing left to drop

    println!("-- assignment");
    let mut g = Notice("old g");
    println!("about to replace {}", g.0);
    g = Notice("new g");
    println!("replaced with {}", g.0);

    println!("-- end of main");
}
