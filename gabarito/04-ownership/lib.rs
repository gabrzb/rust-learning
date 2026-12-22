//! Gabarito da etapa 4.

pub mod apoio;

use apoio::Recurso;

// `texto` ainda precisa estar válido na hora do clone, por isso ele vem antes
// do move. Em `(texto, texto.clone())` o compilador recusa: a tupla é montada
// da esquerda para a direita.
pub fn duplicar(texto: String) -> (String, String) {
    (texto.clone(), texto)
}

// `len` só consulta as duas. O move acontece no ramo escolhido, e a perdedora
// é liberada no fim da função.
pub fn mais_longa(a: String, b: String) -> String {
    if b.len() > a.len() { b } else { a }
}

// Desmontar a tupla move cada campo para uma variável.
// `(par.1, par.0)` também funciona.
pub fn trocar(par: (String, String)) -> (String, String) {
    let (a, b) = par;
    (b, a)
}

// Ser dona de `base` dá direito a declará-la `mut`, mesmo que quem chamou não
// tenha feito isso. O `&` empresta `sufixo`, assunto da etapa 5.
// `base + &sufixo` faz o mesmo.
pub fn completar(mut base: String, sufixo: String) -> String {
    base.push_str(&sufixo);
    base
}

// Parâmetros seguem a regra das variáveis: o último é liberado primeiro.
// O `drop` explícito de `terceiro` seria opcional.
pub fn liberar_em_ordem(primeiro: Recurso, segundo: Recurso, terceiro: Recurso) {
    drop(primeiro);
    drop(segundo);
    drop(terceiro);
}
