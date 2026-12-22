# Clone e Copy

Nem sempre um dono só atende. Rust tem dois jeitos de acabar com dois valores independentes, e a diferença entre eles é quem pede a cópia.

![Copy duplica o valor na stack; clone cria outra área no heap](diagramas/copy-e-clone.excalidraw.svg)

## Clone: você pede

```rust
let a = String::from("rust");
let mut b = a.clone();
b.push_str("acean");
println!("{a} / {b}"); // rust / rustacean
```

`clone` reserva outra área no heap e copia o texto para lá. Quanto maior o texto, mais caro fica. Por isso a chamada é explícita: quem lê o código enxerga o custo.

## Copy: acontece sozinho

```rust
let x = 5;
let mut y = x;
y += 1;
println!("{x} / {y}"); // 5 / 6
```

Um `i32` ocupa 4 bytes na stack e não aponta para nada no heap. Copiar os bytes já produz um valor completo, então não há motivo para invalidar `x`. Tipos assim implementam `Copy`, e neles a atribuição copia em vez de mover.

São `Copy`:

- inteiros, `f32` e `f64`, `bool` e `char`;
- tuplas e arrays em que todos os itens são `Copy`, como `(i32, bool)` e `[u8; 4]`;
- referências compartilhadas (`&T`), que você verá na etapa 5.

`String` e `Vec` não são, porque duplicar só os campos da stack criaria dois donos para a mesma área do heap.

## Nos seus tipos

Uma struct é movida por padrão, mesmo que só tenha números. Para que ela seja copiada, é preciso declarar:

```rust
#[derive(Clone, Copy, Debug)]
struct Ponto {
    x: i32,
    y: i32,
}
```

`Copy` exige `Clone`, por isso os dois aparecem juntos. `Debug` só permite imprimir com `{:?}`.

Basta um campo que não seja `Copy` para o compilador recusar:

```rust
#[derive(Clone, Copy)]
struct Usuario {
    nome: String,
}
```

```text
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> copy.rs:2:8
  |
1 | #[derive(Clone, Copy)]
  |                 ---- in this derive macro expansion
2 | struct Usuario {
  |        ^^^^^^^
3 |     nome: String,
  |     ------------ this field does not implement `Copy`
```

Aqui a saída é derivar apenas `Clone`.

```bash
cargo run -p e04-ownership --example 02_clone_copy
```

Próxima: [Drop](03-drop.md)
