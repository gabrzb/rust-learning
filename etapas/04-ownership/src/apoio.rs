//! Usado pelo exercício 5. Não é preciso entender este arquivo agora.
//! `Rc` e `RefCell` aparecem na etapa 12.

use std::{cell::RefCell, rc::Rc};

pub type Registro = Rc<RefCell<Vec<&'static str>>>;

/// Anota o próprio nome no registro quando é liberado.
pub struct Recurso {
    nome: &'static str,
    registro: Registro,
}

impl Recurso {
    pub fn novo(nome: &'static str, registro: &Registro) -> Self {
        Self {
            nome,
            registro: Rc::clone(registro),
        }
    }
}

impl Drop for Recurso {
    fn drop(&mut self) {
        self.registro.borrow_mut().push(self.nome);
    }
}
