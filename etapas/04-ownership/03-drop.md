# Drop

O compilador insere a liberação no ponto em que o dono sai de escopo. Dá para observar esse momento com um tipo que avisa quando é liberado:

```rust
struct Aviso(&'static str);

impl Drop for Aviso {
    fn drop(&mut self) {
        println!("liberando {}", self.0);
    }
}
```

`Drop` é uma trait, um conjunto de métodos que um tipo pode implementar (etapa 9). O método `drop` roda logo antes de o valor desaparecer. O `&'static str` é um texto fixo gravado no programa.

## A ordem

```rust
{
    let a = Aviso("a");
    let b = Aviso("b");
    let c = Aviso("c");
}
```

```text
liberando c
liberando b
liberando a
```

![As variáveis são liberadas da última declarada para a primeira](diagramas/fim-de-escopo.excalidraw.svg)

A ordem inversa protege quem depende de algo criado antes: se `c` usasse `a`, `a` ainda existiria enquanto `c` é liberada.

## Outros momentos

**Depois de um move**, só o novo dono libera. A variável antiga não tem mais nada para devolver, e é assim que Rust evita liberar duas vezes.

**Em uma atribuição**, o valor antigo é liberado na hora:

```rust
let mut g = Aviso("g antigo");
g = Aviso("g novo"); // imprime "liberando g antigo"
```

**Com `drop(valor)`**, você antecipa a liberação. É útil para fechar um arquivo ou soltar uma trava antes do fim do escopo:

```rust
let d = Aviso("d");
drop(d); // imprime "liberando d"
```

Essa função não tem nada de especial. O corpo dela é vazio: ela recebe o valor por move, e ele é liberado quando a função termina.

Já o método da trait não pode ser chamado diretamente. O valor continuaria com a dona, que o liberaria de novo no fim do escopo:

```text
error[E0040]: explicit use of destructor method
  --> drop.rs:11:7
   |
11 |     a.drop();
   |       ^^^^ explicit destructor calls not allowed
```

## Além da memória

Arquivos, conexões e travas seguem a mesma regra. Um `File` fecha o arquivo quando é liberado, sem `close` nem `finally`.

```bash
cargo run -p e04-ownership --example 03_drop
```

Próxima: [Funções](04-funcoes.md)
