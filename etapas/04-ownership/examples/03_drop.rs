struct Aviso(&'static str);

impl Drop for Aviso {
    fn drop(&mut self) {
        println!("liberando {}", self.0);
    }
}

fn main() {
    println!("-- fim de escopo");
    {
        let _a = Aviso("a");
        let _b = Aviso("b");
        let _c = Aviso("c");
    }

    println!("-- drop antecipado");
    let d = Aviso("d");
    drop(d);
    println!("d já foi");

    println!("-- depois de um move");
    {
        let e = Aviso("e");
        let _f = e;
    } // só um aviso: `e` não tem mais o que liberar

    println!("-- atribuição");
    let mut g = Aviso("g antigo");
    println!("vou trocar {}", g.0);
    g = Aviso("g novo");
    println!("troquei por {}", g.0);

    println!("-- fim da main");
}
