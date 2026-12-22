//! Exercícios de ownership. Troque cada `todo!()` pela sua solução.
#![allow(unused_variables)] // os parâmetros só ganham uso quando você resolve

pub mod apoio;

use apoio::Recurso;

/// Exercício 1: Devolva duas `String` com o mesmo conteúdo de `texto`.
/// Um único `clone` basta.
pub fn duplicar(texto: String) -> (String, String) {
    todo!()
}

/// Exercício 2: Devolva a `String` com mais bytes. No empate, devolva `a`.
/// Não use `clone`.
pub fn mais_longa(a: String, b: String) -> String {
    todo!()
}

/// Exercício 3: Inverta a ordem do par, sem copiar os textos.
pub fn trocar(par: (String, String)) -> (String, String) {
    todo!()
}

/// Exercício 4: Acrescente `sufixo` ao fim de `base` e devolva o resultado.
/// Aproveite a memória que `base` já tem: `format!` cria outra `String`.
pub fn completar(base: String, sufixo: String) -> String {
    todo!()
}

/// Exercício 5: Libere `primeiro`, depois `segundo`, depois `terceiro`.
/// Sem nenhuma linha sua, a ordem seria a inversa.
pub fn liberar_em_ordem(primeiro: Recurso, segundo: Recurso, terceiro: Recurso) {
    todo!()
}
