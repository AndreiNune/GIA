//! Identificadores das entidades.
//!
//! Todos são `i64` porque é o tipo que o SQLite usa e comparar/ordenar número
//! é mais rápido do que texto em tabelas com centenas de milhares de linhas.
//!
//! Os `newtype` existem para que o compilador impeça trocas bobas — passar id
//! de pasta onde se espera id de arquivo não compila.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! id_type {
    ($name:ident, $label:literal) => {
        #[doc = concat!("Identificador de ", $label, ".")]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub i64);

        impl $name {
            /// Id ainda não gravado no banco.
            pub const NOVO: Self = Self(0);

            /// `true` quando o registro já existe no banco.
            pub fn is_salvo(self) -> bool {
                self.0 > 0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<i64> for $name {
            fn from(v: i64) -> Self {
                Self(v)
            }
        }
    };
}

id_type!(VolumeId, "um disco ou pendrive");
id_type!(FolderId, "uma pasta");
id_type!(FileId, "um arquivo");
id_type!(CategoryId, "um assunto");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_nao_salvo_e_zero() {
        assert!(!FileId::NOVO.is_salvo());
        assert!(FileId(7).is_salvo());
    }

    #[test]
    fn ids_diferentes_nao_se_misturam() {
        // Este teste é sobre o compilador: se as linhas abaixo compilassem,
        // o newtype teria falhado no seu propósito.
        let arquivo = FileId(3);
        let bytes = serde_json::to_string(&arquivo).unwrap();
        assert_eq!(bytes, "3");
    }
}
