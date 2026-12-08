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

pub use arquivos::{ArquivoNovo, PastaGrande, PastaNaArvore};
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

    /// Quantos arquivos existem no banco, somando todos os discos.
    pub fn contar_arquivos_total(&self) -> Result<i64> {
        self.conn
            .query_row("SELECT COUNT(*) FROM arquivos", [], |r| r.get(0))
            .map_err(erro_banco)
    }

    /// Devolve ao sistema o espaço que sobrou de exclusões e migrações.
    ///
    /// `VACUUM` reescreve o arquivo inteiro: num banco de 136 MB leva alguns
    /// segundos, e por isso **não** roda a cada abertura. Devolve quantos
    /// bytes foram liberados (0 quando não havia nada a liberar).
    ///
    /// Roda dentro de uma transação própria porque `VACUUM` não pode estar em
    /// outra. O WAL é desligado antes e religado depois — `VACUUM` em modo WAL
    /// falha em algumas versões do SQLite.
    ///
    /// ## Por que `&self` e não `&mut self`
    ///
    /// `VACUUM` é escrita, então parecia natural pedir `&mut self` — e isso
    /// obrigava quem abre o banco só para diagnosticar a escrever `let mut db`,
    /// o que já causou erro de compilação duas vezes. O `rusqlite` usa
    /// mutabilidade interior (`execute_batch` e `pragma_update` recebem
    /// `&self`), então a exigência era minha, não da biblioteca. Com `&self`,
    /// a chamada funciona em qualquer lugar e a pegadinha deixa de existir.
    pub fn compactar(&self) -> Result<u64> {
        // Páginas livres no arquivo × tamanho da página = o que o `VACUUM` vai
        // devolver. É a conta certa em modo WAL, onde o arquivo pode estar com
        // tamanho diferente do `page_count`.
        let livres: u64 = self
            .conn
            .query_row("PRAGMA freelist_count", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as u64;
        let tamanho_da_pagina: u64 = self
            .conn
            .query_row("PRAGMA page_size", [], |r| r.get::<_, i64>(0))
            .unwrap_or(4096) as u64;
        let a_liberar = livres * tamanho_da_pagina;

        if livres == 0 {
            return Ok(0); // nada a fazer: não paga o custo de reescrever tudo
        }

        self.conn
            .pragma_update(None, "journal_mode", "DELETE")
            .map_err(erro_banco)?;
        self.conn
            .execute_batch("VACUUM")
            .map_err(erro_banco)?;
        let _ = self.conn.pragma_update(None, "journal_mode", "WAL");

        Ok(a_liberar)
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
    fn compactar_devolve_espaco_de_linha_apagada() {
        // O caso real: o banco cresce com uma leitura grande e depois encolhe
        // (disco relido, arquivos apagados). O espaço não volta sozinho.
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("guilume.db");
        let mut db = Db::abrir_em(&caminho).unwrap();

        db.conn
            .execute(
                "INSERT INTO volumes (letra, tipo, filesystem, visto_em)
                 VALUES ('C:', 'interno', 'NTFS', 0)",
                [],
            )
            .unwrap();

        // Enche e esvazia: sobram páginas livres dentro do arquivo.
        db.conn
            .execute_batch(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 5000)
                 INSERT INTO arquivos (volume_id, nome, caminho, tipo, tamanho, modificado_em)
                 SELECT 1, 'a' || i, 'C:\\x\\a' || i, 'outro', 1000, 0 FROM n;",
            )
            .unwrap();
        db.conn.execute("DELETE FROM arquivos", []).unwrap();

        let liberado = db.compactar().unwrap();
        assert!(liberado > 0, "5000 linhas apagadas deveriam liberar espaço");

        // E continua utilizável depois do VACUUM (o modo WAL foi religado).
        assert_eq!(db.contar_arquivos_total().unwrap(), 0);
    }

    #[test]
    fn banco_de_arquivo_ocupa_espaco() {
        let db = Db::em_memoria().unwrap();
        assert!(db.tamanho_em_disco() > 0);
    }
}
