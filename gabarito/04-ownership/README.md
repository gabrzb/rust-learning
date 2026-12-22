# Gabarito: ownership

As soluções dos exercícios de código estão em [lib.rs](lib.rs).

## Antes de rodar

**A.** Não compila. `a` foi movida para dentro do `Vec` e o `println!` tenta usá-la depois. O erro é o E0382.

**B.** Compila e imprime `1 2`. Um array de `i32` é `Copy`, então `b` é outra cópia e mudar uma não afeta a outra.

**C.** Compila e imprime:

```text
liberando x
fim
liberando y
```

`let _ = ...` não guarda o valor, que é liberado na mesma linha. `_y` é uma variável comum: o sublinhado só cala o aviso de variável sem uso, e o valor vive até o fim do escopo.
