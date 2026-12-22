fn tamanho(texto: String) -> usize {
    texto.len()
} // `texto` é liberado aqui

fn com_exclamacao(mut texto: String) -> String {
    texto.push('!');
    texto
}

fn dobro(n: i32) -> i32 {
    n * 2
}

fn main() {
    let n = 21;
    println!("o dobro de {n} é {}", dobro(n));

    let frase = String::from("olá");
    let frase = com_exclamacao(frase);
    println!("{frase}");

    println!("{} bytes", tamanho(frase));
    // Daqui em diante, `frase` não existe mais.
}
