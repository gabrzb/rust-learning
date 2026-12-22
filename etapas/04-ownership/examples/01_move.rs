fn main() {
    let s1 = String::from("rust");
    println!("s1 aponta para {:p}", s1.as_ptr());

    let s2 = s1;
    println!("s2 aponta para {:p}", s2.as_ptr());

    // Descomente para ver o erro E0382:
    // println!("{s1}");

    // Guardar um valor em uma coleção também é um move.
    let nomes = vec![s2];
    println!("{nomes:?}");

    // Uma variável `mut` esvaziada por um move pode receber outro valor.
    let mut cor = String::from("azul");
    let antiga = cor;
    cor = String::from("verde");
    println!("{antiga} -> {cor}");
}
