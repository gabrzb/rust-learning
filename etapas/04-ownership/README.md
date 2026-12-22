# 4. Ownership

Todo programa que pede memória ao heap precisa devolvê-la em algum momento. Em C, quem programa chama `free`: se esquecer, a memória vaza; se chamar duas vezes, ela pode ser corrompida. Em Java e Go, um coletor de lixo procura o que ninguém usa mais, e essa busca custa tempo durante a execução.

Rust resolve isso na compilação, com três regras:

1. Todo valor tem um dono.
2. Só existe um dono por vez.
3. Quando o dono sai de escopo, o valor é liberado.

O dono costuma ser uma variável, mas pode ser um campo de struct ou uma posição de um `Vec`. Se o código quebra uma das regras, ele não compila.

## Notas

1. [Move](01-move.md): o que acontece em `let s2 = s1`
2. [Clone e Copy](02-clone-e-copy.md): quando existem mesmo dois valores
3. [Drop](03-drop.md): em que momento a memória é devolvida
4. [Funções](04-funcoes.md): ownership ao passar e receber valores

## Antes de rodar

Decida se cada trecho compila e o que imprime. Depois confira no computador e no [gabarito](../../gabarito/04-ownership/README.md).

**A**

```rust
let a = String::from("x");
let lista = vec![a];
println!("{a} {}", lista.len());
```

**B**

```rust
let mut a = [1, 2, 3];
let b = a;
a[0] = 2;
println!("{} {}", b[0], a[0]);
```

**C**, com o tipo `Aviso` da nota sobre [Drop](03-drop.md)

```rust
let _ = Aviso("x");
let _y = Aviso("y");
println!("fim");
```

## Exercícios

São cinco funções em [src/lib.rs](src/lib.rs). Alguns testes comparam endereços de memória para descobrir se o texto foi movido ou copiado, então uma resposta certa com um `clone` a mais também falha.

```bash
cargo test -p e04-ownership
cargo test -p e04-ownership ex1   # só o primeiro
```
