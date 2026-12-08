//! **Assuntos** — o nome que a interface usa para categorias.
//!
//! Um assunto é uma etiqueta que a pessoa cria ("Notas fiscais", "Fotos da
//! família") com uma cor e um ícone. As regras que decidem quais arquivos
//! entram em cada assunto são um detalhe de implementação do `gl-store`; aqui
//! ficam só os dados e as validações.

use serde::{Deserialize, Serialize};

/// Cor de um assunto, em `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Cor(pub [u8; 3]);

impl Cor {
    /// Cor a partir de `#e8b93f` (aceita com ou sem `#`, maiúsculas ou não).
    pub fn from_hex(texto: &str) -> Option<Self> {
        let hex = texto.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self([r, g, b]))
    }

    /// Texto `#rrggbb`, para o banco e para a tela de aparência.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0[0], self.0[1], self.0[2])
    }
}

/// Um assunto criado pela pessoa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    /// Id no banco (`0` antes de gravar).
    pub id: i64,
    /// Nome curto: "Notas fiscais".
    pub nome: String,
    /// Cor escolhida.
    pub cor: Cor,
    /// Ícone lógico (`"folder"`, `"doc"`, `"image"`, `"star"`…).
    pub icone: String,
    /// Ordem na lista.
    pub ordem: i32,
    /// Assunto criado pelo programa na primeira execução; pode ser editado,
    /// mas não apagado (senão a pessoa perde o lugar de tudo).
    pub padrao: bool,
}

impl Category {
    /// Regras de nome: obrigatório, não pode passar de 40 caracteres para
    /// caber no menu e não pode colidir com outro assunto do mesmo usuário.
    pub fn validar(&self, existentes: &[Category]) -> Result<(), &'static str> {
        let nome = self.nome.trim();
        if nome.is_empty() {
            return Err("Dê um nome ao assunto.");
        }
        if nome.chars().count() > 40 {
            return Err("Use no máximo 40 letras no nome do assunto.");
        }
        let repetido = existentes
            .iter()
            .any(|c| c.id != self.id && c.nome.trim().eq_ignore_ascii_case(nome));
        if repetido {
            return Err("Já existe um assunto com esse nome.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assunto(id: i64, nome: &str) -> Category {
        Category {
            id,
            nome: nome.into(),
            cor: Cor([0xe8, 0xb9, 0x3f]),
            icone: "folder".into(),
            ordem: 0,
            padrao: false,
        }
    }

    #[test]
    fn cor_vai_e_volta_do_hex() {
        let cor = Cor::from_hex("#E8B93F").unwrap();
        assert_eq!(cor.to_hex(), "#e8b93f");
        assert_eq!(Cor::from_hex("e8b93f").unwrap(), cor);
    }

    #[test]
    fn cor_invalida_e_recusada() {
        assert!(Cor::from_hex("#fff").is_none());
        assert!(Cor::from_hex("#gggggg").is_none());
    }

    #[test]
    fn nome_vazio_e_recusado() {
        let errado = assunto(1, "   ");
        assert_eq!(errado.validar(&[]).unwrap_err(), "Dê um nome ao assunto.");
    }

    #[test]
    fn nome_repetido_e_recusado_sem_ligar_para_maiusculas() {
        let existentes = vec![assunto(1, "Notas fiscais")];
        let novo = assunto(2, "notas FISCAIS");
        assert!(novo.validar(&existentes).is_err());
    }

    #[test]
    fn editar_o_proprio_assunto_nao_conta_como_repetido() {
        let existentes = vec![assunto(1, "Fotos")];
        let editado = assunto(1, "Fotos");
        assert!(editado.validar(&existentes).is_ok());
    }
}
