//! # gl-store — o banco local do Guilume
//!
//! Um arquivo SQLite com o **índice** do que existe nos discos. Nada aqui é
//! insubstituível: apagar o banco não apaga arquivo nenhum, só obriga o
//! Guilume a ler os discos de novo.
//!
//! ## Por que um banco
//!
//! Sem ele, cada pergunta ("o que ocupa espaço?", "quais são as cópias?")
//! exigiria ler o disco inteiro — minutos por clique. Com o índice, a resposta
//! sai em milissegundos, e o disco é lido só quando algo mudou.
//!
//! ## Como usar
//!
//! ```no_run
//! use gl_core::{Volume, VolumeId, VolumeKind, FileSystem};
//! use gl_store::Db;
//!
//! let mut db = Db::abrir_em(std::path::Path::new("guilume.db"))?;
//! db.salvar_volumes(&[Volume {
//!     id: VolumeId::NOVO,
//!     letra: "C:".into(),
//!     rotulo: "Windows".into(),
//!     kind: VolumeKind::Interno,
//!     filesystem: FileSystem::Ntfs,
//!     total: 512_000_000_000,
//!     livre: 71_000_000_000,
//!     online: true,
//! }])?;
//!
//! for v in db.volumes()? {
//!     println!("{} — {}", v.nome_exibicao(), gl_core::format_size(v.total));
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Regras
//!
//! * **uma conexão só** ([`Db`] não é `Sync`): o Windows não gosta de vários
//!   escritores no mesmo arquivo, e o Guilume é um programa de um usuário;
//! * **migrações versionadas** em `migrations/`, aplicadas na abertura;
//! * **transações** em qualquer escrita de mais de uma linha.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod arquivos;
pub mod assuntos;
pub mod migracoes;
pub mod volumes;

pub use arquivos::{ArquivoNovo, PastaGrande};
use gl_core::Result;
use rusqlite::Connection;
use std::path::Path;

/// Conexão com o banco local.
pub struct Db {
    conn: Connection,
}

impl Db {
    /// Abre (ou cria) o banco no caminho dado e aplica as migrações.
    pub fn abrir_em(caminho: &Path) -> Result<Self> {
        let conn = Connection::open(caminho).map_err(erro_banco)?;
        Self::preparar(conn)
    }

    /// Banco em memória — para testes e para o protótipo.
    pub fn em_memoria() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(erro_banco)?;
        Self::preparar(conn)
    }

    fn preparar(conn: Connection) -> Result<Self> {
        // WAL deixa a leitura continuar enquanto a leitura de disco grava.
        // Em memória não se aplica, por isso o erro é ignorado.
        let _ = conn.pragma_update(None, "journal_mode", "WAL");
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(erro_banco)?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(erro_banco)?;

        let mut db = Self { conn };
        migracoes::aplicar(&mut db.conn)?;
        Ok(db)
    }

    /// Acesso à conexão para os módulos deste crate.
    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Conexão mutável, para abrir transações.
    pub(crate) fn conn_raw(&mut self) -> &mut Connection {
        &mut self.conn
    }

    /// Versão do esquema em uso.
    pub fn versao_esquema(&self) -> Result<i64> {
        migracoes::versao(&self.conn)
    }

    /// Tamanho do arquivo do banco em bytes (para mostrar em Configurações).
    pub fn tamanho_em_disco(&self) -> u64 {
        self.conn
            .query_row("PRAGMA page_count", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as u64
            * self
                .conn
                .query_row("PRAGMA page_size", [], |r| r.get::<_, i64>(0))
                .unwrap_or(4096) as u64
    }
}

fn erro_banco(e: rusqlite::Error) -> gl_core::Error {
    gl_core::Error::Storage(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abre_e_aplica_migracoes() {
        let db = Db::em_memoria().unwrap();
        assert_eq!(db.versao_esquema().unwrap(), migracoes::ULTIMA_VERSAO);
    }

    #[test]
    fn abrir_duas_vezes_nao_reaplica() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("guilume.db");

        {
            let db = Db::abrir_em(&caminho).unwrap();
            assert_eq!(db.versao_esquema().unwrap(), migracoes::ULTIMA_VERSAO);
        }
        let db = Db::abrir_em(&caminho).unwrap();
        assert_eq!(db.versao_esquema().unwrap(), migracoes::ULTIMA_VERSAO);
    }

    #[test]
    fn banco_de_arquivo_ocupa_espaco() {
        let db = Db::em_memoria().unwrap();
        assert!(db.tamanho_em_disco() > 0);
    }
}
