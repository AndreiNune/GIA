//! # gl-core — o vocabulário do Guilume
//!
//! Este crate não faz nada além de **definir os tipos que todo mundo usa**:
//! discos, pastas, arquivos, assuntos, tamanhos e as regras que não podem ser
//! violadas em lugar nenhum.
//!
//! Ele não fala com o Windows, não abre banco e não desenha tela. É de propósito:
//! assim as regras podem ser testadas em qualquer máquina, e os outros crates
//! não têm como "inventar" um comportamento diferente.
//!
//! ## Regra de ouro, em código
//!
//! Nada é apagado ou movido sem um plano visível e uma confirmação humana.
//! O tipo [`Confirmation`] só existe se o usuário digitou a palavra; não há
//! caminho no código para construí-la a partir de nada.
//!
//! ```
//! use gl_core::action::Confirmation;
//!
//! assert!(Confirmation::parse("CONFIRMAR").is_some());
//! assert!(Confirmation::parse("confirmar").is_none()); // exige maiúsculas
//! assert!(Confirmation::parse("sim").is_none());
//! ```
//!
//! ## Unidades
//!
//! Tamanho é sempre `u64` em **bytes**; a formatação para "6,8 GB" vive em
//! [`size::format_size`] e segue o português do Brasil (vírgula decimal,
//! base 1000, como o Explorador do Windows).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod action;
pub mod category;
pub mod file;
pub mod ids;
pub mod size;
pub mod volume;

pub use action::{ActionKind, Confirmation};
pub use category::{Category, Cor};
pub use file::{EntryKind, FileRecord};
pub use ids::{CategoryId, FileId, FolderId, VolumeId};
pub use size::{format_size, parse_size};
pub use volume::{FileSystem, Volume, VolumeKind};

use thiserror::Error;

/// Tudo o que pode dar errado nas camadas de baixo.
///
/// A mensagem de [`Error::user_message`] é o que a interface pode mostrar: em
/// português, sem nome de tabela, sem caminho de biblioteca e sem código de
/// erro do sistema.
#[derive(Debug, Error)]
pub enum Error {
    /// O disco ou pendrive não está mais conectado.
    #[error("o disco \"{0}\" não está conectado")]
    VolumeMissing(String),

    /// O caminho não existe (ou foi movido entre a leitura e a ação).
    #[error("o caminho não existe mais: {0}")]
    NotFound(String),

    /// O caminho está dentro de uma pasta protegida.
    #[error("\"{0}\" está em uma pasta protegida e não entra na organização")]
    Protected(String),

    /// O arquivo está aberto por outro programa.
    #[error("\"{0}\" está em uso por outro programa")]
    InUse(String),

    /// Não há permissão para ler ou alterar.
    #[error("o Guilume não tem permissão para acessar {0}")]
    NoPermission(String),

    /// O banco local não pôde ser aberto ou lido.
    #[error("o banco de dados local não pôde ser usado: {0}")]
    Storage(String),

    /// Qualquer outra falha de sistema, já traduzida.
    #[error("{0}")]
    Other(String),
}

impl Error {
    /// Versão curta para a tela: uma frase, sem detalhe técnico.
    pub fn user_message(&self) -> String {
        match self {
            Self::VolumeMissing(name) => format!("Conecte o disco \"{name}\" para continuar."),
            Self::NotFound(path) => format!("Este item não está mais em {path}."),
            Self::Protected(path) => {
                format!("{path} está em uma pasta protegida. O Guilume não mexe nessas pastas.")
            }
            Self::InUse(path) => format!(
                "Feche o programa que está usando {path} e tente de novo."
            ),
            Self::NoPermission(path) => {
                format!("O Guilume não conseguiu abrir {path}. Talvez seja preciso permissão de administrador.")
            }
            // A causa técnica **não** é descartada aqui.
            //
            // Antes esta linha devolvia só "O arquivo de dados do Guilume não
            // abriu. Tente de novo em alguns segundos." — e engolia o texto do
            // rusqlite, que diz exatamente o que houve ("disk I/O error",
            // "database is locked", código estendido). Aconteceu de verdade:
            // `guilume ler B:` falhou na primeira gravação e a mensagem não
            // permitiu saber por quê. Custou uma rodada inteira de diagnóstico.
            //
            // E o conselho estava errado: "tente de novo" não resolve disco
            // cheio, nem arquivo somente-leitura, nem WAL órfão.
            Self::Storage(causa) if causa.trim().is_empty() => {
                String::from("Não foi possível usar o arquivo de dados do Guilume.")
            }
            Self::Storage(causa) => format!(
                "Não foi possível usar o arquivo de dados do Guilume.\n  Detalhe: {causa}"
            ),
            Self::Other(msg) => msg.clone(),
        }
    }

    /// `true` quando a falha é temporária e repetir a operação faz sentido.
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::VolumeMissing(_) | Self::InUse(_) | Self::Storage(_))
    }
}

/// Resultado com o erro do Guilume.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod testes_de_contrato {
    use super::*;

    #[test]
    fn volume_atravessa_json_como_a_api_espera() {
        let v = Volume {
            id: VolumeId(1),
            letra: "E:".into(),
            rotulo: "KINGSTON".into(),
            kind: VolumeKind::Removivel,
            filesystem: FileSystem::Fat,
            total: 32_000_000_000,
            livre: 8_000_000_000,
            online: true,
        };

        let json = serde_json::to_string(&v).unwrap();
        assert!(json.contains("\"kind\":\"removivel\""));
        assert!(json.contains("\"filesystem\":\"fat\""));

        let volta: Volume = serde_json::from_str(&json).unwrap();
        assert_eq!(volta, v);
    }

    #[test]
    fn erro_de_pasta_protegida_fala_de_uso_nao_de_codigo() {
        let e = Error::Protected(r"C:\Windows".into());
        let msg = e.user_message();
        assert!(msg.contains("pasta protegida"));
        assert!(!msg.contains("Path"));
        assert!(!msg.to_lowercase().contains("erro 0x"));
    }

    #[test]
    fn erro_de_banco_mostra_a_causa_e_nao_so_uma_frase() {
        // Defeito real, custou uma rodada: `guilume ler B:` falhou na
        // primeira gravação e a mensagem foi
        //
        //   "O arquivo de dados do Guilume não abriu. Tente de novo em
        //    alguns segundos."
        //
        // O texto do rusqlite já vinha dentro de `Error::Storage`, e o
        // `user_message` o descartava com `Self::Storage(_)`. Sem a causa, não
        // havia como saber se era disco cheio, arquivo travado ou WAL órfão —
        // e o conselho ("tente de novo") não resolve nenhum dos três.
        //
        // A regra: o que o sistema disse tem de chegar a quem lê a tela.
        let e = Error::Storage(String::from("disk I/O error (code 522)"));
        let msg = e.user_message();

        assert!(
            msg.contains("disk I/O error"),
            "a causa do sistema tem de aparecer; veio: {msg}"
        );
        assert!(
            msg.contains("522"),
            "o código estendido também: é ele que distingue os casos; veio: {msg}"
        );
        // E continua legível para quem não é técnico.
        assert!(msg.contains("arquivo de dados"), "veio: {msg}");
    }

    #[test]
    fn erro_de_banco_vazio_nao_imprime_detalhe_vazio() {
        // Cinto de segurança: se a causa vier vazia (erro fabricado em outro
        // lugar), a mensagem não pode terminar em "Detalhe: " pendurado.
        let msg = Error::Storage(String::new()).user_message();
        assert!(
            !msg.trim_end().ends_with("Detalhe:"),
            "detalhe vazio não pode aparecer; veio: {msg:?}"
        );
    }

    #[test]
    fn falha_temporaria_e_marcada_para_tentar_de_novo() {
        assert!(Error::VolumeMissing("E:".into()).is_retryable());
        assert!(Error::InUse("a.pdf".into()).is_retryable());
        assert!(!Error::Protected("C:\\Windows".into()).is_retryable());
    }
}
