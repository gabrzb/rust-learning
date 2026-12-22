# Move

Uma `String` tem duas partes. Na stack ficam três campos: o ponteiro, o tamanho (`len`) e a capacidade (`cap`). O texto fica no heap, no endereço que o ponteiro guarda.

```rust
let s1 = String::from("rust");
let s2 = s1;
```

A segunda linha copia os três campos e deixa o texto onde está. Se as duas variáveis continuassem válidas, ambas tentariam liberar o mesmo endereço no fim do escopo. Para evitar isso, o compilador considera `s1` inválida e `s2` passa a ser a dona. Essa transferência se chama **move**.

![Antes e depois do move: s1 fica inválida e s2 aponta para o mesmo texto no heap](diagramas/move.excalidraw.svg)

O custo é o de copiar três campos, seja o texto de 4 bytes ou de 4 megabytes.

## O erro que você vai ver

```rust
fn main() {
    let s1 = String::from("rust");
    let s2 = s1;

    println!("{s1} {s2}");
}
```

```text
error[E0382]: borrow of moved value: `s1`
 --> move.rs:5:16
  |
2 |     let s1 = String::from("rust");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1} {s2}");
  |                ^^ value borrowed here after move
```

A mensagem conta a história em ordem: onde a variável nasceu, onde o valor saiu dela e onde você tentou usá-la depois. O compilador ainda sugere um `clone()`. Ele resolve o erro, mas antes de aceitar vale perguntar se você precisa mesmo de dois textos.

## Onde mais acontece

Qualquer lugar que receba o valor vira o novo dono:

```rust
let nome = String::from("Ana");
let mut nomes = Vec::new();
nomes.push(nome); // agora o Vec é o dono
```

O `for` pega muita gente, porque o move não está escrito:

```rust
let nomes = vec![String::from("Ana"), String::from("Bia")];

for nome in nomes {
    println!("{nome}");
}

println!("{}", nomes.len()); // E0382
```

O laço toma posse do `Vec` e entrega um item por volta. Para percorrer sem consumir, usa-se `for nome in &nomes`, que empresta o `Vec`. Empréstimos são o assunto da etapa 5.

## A variável pode voltar

O move invalida o valor da variável, não o nome dela. Se for `mut`, ela aceita outro:

```rust
let mut cor = String::from("azul");
let antiga = cor;
cor = String::from("verde");
println!("{antiga} -> {cor}"); // azul -> verde
```

Para ver que o endereço do texto não muda:

```bash
cargo run -p e04-ownership --example 01_move
```

Próxima: [Clone e Copy](02-clone-e-copy.md)
