# Aprender Rust

Uma trilha em 14 etapas e 4 projetos, para quem já programa em outra linguagem.

## Como estudar

1. Leia a nota da etapa e rode os exemplos. Mude algo neles e veja o que o compilador diz.
2. Resolva os exercícios em `src/lib.rs`, trocando cada `todo!()` pela sua solução.
3. Rode os testes da etapa. Só abra o `gabarito/` depois de tentar.

```bash
cargo run -p e04-ownership --example 01_move   # roda um exemplo
cargo test -p e04-ownership                    # testa os exercícios
```

Antes de começar, instale o Rust pelo [rustup](https://rustup.rs). No Linux, é preciso ter também um linker, que vem com o `gcc`.

## Trilha

- [ ] 1. Ambiente
- [ ] 2. Base
- [ ] 3. Memória
- [ ] 4. [Ownership](etapas/04-ownership/README.md)
- [ ] 5. Empréstimos
- [ ] **Projeto:** jogo de adivinhação
- [ ] 6. Modelar dados
- [ ] 7. Coleções e módulos
- [ ] 8. Erros
- [ ] **Projeto:** gerenciador de tarefas
- [ ] 9. Generics e traits
- [ ] 10. Lifetimes
- [ ] 11. Closures e iteradores
- [ ] **Projeto:** mini `grep`
- [ ] 12. Smart pointers
- [ ] 13. Concorrência e async
- [ ] 14. Além do básico
- [ ] **Projeto final:** servidor HTTP

As etapas ganham link conforme ficam prontas.

## Diagramas

Os arquivos `.excalidraw.svg` aparecem como imagem no Markdown e guardam o desenho original. Para editar, abra o arquivo em [excalidraw.com](https://excalidraw.com) e exporte como SVG com a opção de incluir a cena.

As cores valem para todos: azul é stack, laranja é heap, verde é empréstimo e vermelho é erro ou valor inválido.
