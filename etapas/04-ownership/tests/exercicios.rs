use e04_ownership::apoio::{Recurso, Registro};
use e04_ownership::*;

#[test]
fn ex1_duplicar() {
    let texto = String::from("rust");
    let original = texto.as_ptr();

    let (a, b) = duplicar(texto);

    assert_eq!((a.as_str(), b.as_str()), ("rust", "rust"));
    assert!(
        a.as_ptr() == original || b.as_ptr() == original,
        "uma das duas deveria ser a própria `texto`, sem clone"
    );
}

#[test]
fn ex2_mais_longa() {
    assert_eq!(mais_longa("oi".into(), "olá".into()), "olá");
    assert_eq!(mais_longa("rust".into(), "go".into()), "rust");

    let a = String::from("abc");
    let original = a.as_ptr();
    let vencedora = mais_longa(a, "xyz".into());
    assert_eq!(vencedora, "abc", "no empate, vale a primeira");
    assert_eq!(vencedora.as_ptr(), original, "o texto foi copiado");
}

#[test]
fn ex3_trocar() {
    let par = (String::from("a"), String::from("b"));
    let (ptr_a, ptr_b) = (par.0.as_ptr(), par.1.as_ptr());

    let (x, y) = trocar(par);

    assert_eq!((x.as_str(), y.as_str()), ("b", "a"));
    assert_eq!((x.as_ptr(), y.as_ptr()), (ptr_b, ptr_a), "houve cópia");
}

#[test]
fn ex4_completar() {
    let mut base = String::with_capacity(32);
    base.push_str("ferro");
    let original = base.as_ptr();

    let resultado = completar(base, "via".into());

    assert_eq!(resultado, "ferrovia");
    assert_eq!(
        resultado.as_ptr(),
        original,
        "a memória de `base` não foi aproveitada"
    );
}

#[test]
fn ex5_liberar_em_ordem() {
    let registro = Registro::default();
    let novo = |nome| Recurso::novo(nome, &registro);

    liberar_em_ordem(novo("primeiro"), novo("segundo"), novo("terceiro"));

    assert_eq!(*registro.borrow(), ["primeiro", "segundo", "terceiro"]);
}
