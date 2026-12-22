# Funções

Passar um argumento funciona como uma atribuição: o parâmetro recebe o valor por move, ou por cópia se o tipo for `Copy`.

```rust
fn tamanho(texto: String) -> usize {
    texto.len()
}

fn main() {
    let frase = String::from("olá");
    let n = tamanho(frase);

    println!("{frase} tem {n} bytes");
}
```

```text
error[E0382]: borrow of moved value: `frase`
 --> funcao.rs:9:16
  |
6 |     let frase = String::from("olá");
  |         ----- move occurs because `frase` has type `String`, which does not implement the `Copy` trait
7 |     let n = tamanho(frase);
  |                     ----- value moved here
8 |
9 |     println!("{frase} tem {n} bytes");
  |                ^^^^^ value borrowed here after move
```

`texto` virou o dono e foi liberado no fim de `tamanho`. Quando `main` tenta imprimir a frase, ela já não existe.

## O retorno devolve a posse

```rust
fn com_exclamacao(mut texto: String) -> String {
    texto.push('!');
    texto
}

let frase = com_exclamacao(String::from("olá"));
```

O retorno também é um move: a mesma `String` entra, é alterada e sai. O `mut` pertence ao parâmetro. Quem é dono decide se o valor pode mudar, mesmo que a variável original não fosse `mut`.

## O que a assinatura diz

Um parâmetro `String` avisa que a função vai ficar com o texto. Isso combina com funções que guardam ou transformam o valor.

Em `tamanho` não combina, já que ela só precisa olhar. Daria para devolver o texto junto com o resultado:

```rust
fn tamanho(texto: String) -> (String, usize) {
    let n = texto.len();
    (texto, n)
}
```

Funciona, mas obriga quem chama a receber de volta algo que nunca quis entregar. A etapa 5 resolve isso com empréstimos: a função usa o valor e o dono continua o mesmo.

```bash
cargo run -p e04-ownership --example 04_funcoes
```

Agora, os [exercícios](README.md#exercícios).
