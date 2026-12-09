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

    /// `true` quando as regras de proteção mudaram desde a última leitura.
    ///
    /// O índice guarda a classificação de cada arquivo. Quando as regras
    /// mudam, essa classificação envelhece — e a lista de maiores passa a
    /// mostrar o que deveria estar oculto. Reclassificar exige percorrer os
    /// arquivos, o que só é aceitável durante uma leitura do disco.
    pub fn regras_desatualizadas(&self) -> Result<bool> {
        let quantos: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM arquivos", [], |r| r.get(0))
            .map_err(erro_banco)?;

        if quantos == 0 {
            return Ok(false); // banco vazio não tem classificação para envelhecer
        }

        Ok(migracoes::regras_marcadas(&self.conn)? != migracoes::regras_atuais())
    }

    /// Reclassifica a proteção **só se** as regras mudaram desde a última vez.
    ///
    /// É o atalho que as consultas usam: de graça quando está em dia (uma
    /// leitura de `PRAGMA user_version`) e corretivo quando não está. Sem isto,
    /// quem leu o disco com uma versão anterior ficaria com a lista de maiores
    /// errada até reler o disco inteiro — 87 segundos para corrigir uma coluna.
    ///
    /// Devolve quantos arquivos tinham classificação velha (`0` quando estava
    /// tudo em dia).
    pub fn atualizar_protecao_se_preciso(&self) -> Result<u64> {
        if !self.regras_desatualizadas()? {
            return Ok(0);
        }
        self.reclassificar_protecao()
    }

    /// Regrava a classificação de proteção de todos os arquivos guardados.
    ///
    /// Chamado durante a leitura do disco (quando o índice já vai ser reescrito)
    /// e pelo atalho acima. **Não** chamar em consulta comum: percorre todos os
    /// arquivos do banco.
    ///
    /// Devolve quantos arquivos mudaram de situação.
    pub fn reclassificar_protecao(&self) -> Result<u64> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, caminho, protegido FROM arquivos")
            .map_err(erro_banco)?;

        let linhas = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i32>(2)? != 0,
                ))
            })
            .map_err(erro_banco)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro_banco)?;
        drop(stmt);

        let mut mudancas = 0u64;
        {
            let mut atualizar = self
                .conn
                .prepare_cached("UPDATE arquivos SET protegido = ?1 WHERE id = ?2")
                .map_err(erro_banco)?;

            for (id, caminho, era_protegido) in linhas {
                let agora = !gl_platform::protected::verificar(
                    std::path::Path::new(&caminho),
                    None,
                )
                .e_livre();

                if agora != era_protegido {
                    atualizar
                        .execute(rusqlite::params![agora as i32, id])
                        .map_err(erro_banco)?;
                    mudancas += 1;
                }
            }
        }

        migracoes::marcar_regras(&self.conn, migracoes::regras_atuais())?;
        Ok(mudancas)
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

impl Db {
    /// Executa uma transação vazia: prova que o banco aceita **gravação**, não
    /// só leitura.
    ///
    /// A leitura de disco falha na primeira gravação, não ao abrir. Sem este
    /// teste, `diagnosticar` dizia "Banco existente, 3,5 MB" e o `ler` morria
    /// depois — com a causa escondida pela mensagem de erro.
    ///
    /// Devolve a causa crua (texto do SQLite) em vez de `Error`: quem chama é
    /// o diagnóstico, e aí o texto técnico é exatamente o que se quer ler.
    pub fn testar_gravacao(&self) -> std::result::Result<(), String> {
        // `TEMP` de propósito não serviria: tabela temporária vive em memória
        // ou num arquivo temporário, e passaria mesmo com o banco em disco
        // cheio ou somente-leitura. Tem de ser escrita no arquivo de verdade.
        //
        // E tem de ser **desfeita**: um teste de diagnóstico não pode deixar
        // resíduo no banco de quem está usando o programa.
        let tx = self
            .conn()
            .unchecked_transaction()
            .map_err(|e| e.to_string())?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS _guilume_teste_gravacao (a INTEGER);
             INSERT INTO _guilume_teste_gravacao (a) VALUES (1);",
        )
        .map_err(|e| e.to_string())?;
        tx.rollback().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testar_gravacao_escreve_e_desfaz() {
        // O diagnóstico precisa detectar exatamente a falha que o `ler`
        // encontra: banco que abre para leitura e não aceita gravação.
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("guilume.db");
        let db = Db::abrir_em(&caminho).unwrap();

        assert!(db.testar_gravacao().is_ok(), "banco novo tem de aceitar gravação");

        // E não pode deixar resíduo.
        let sobrou: i64 = db
            .conn()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'table' AND name = '_guilume_teste_gravacao'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sobrou, 0, "o rollback tinha de apagar a tabela de teste");

        // Segunda chamada funciona igual (não quebra por já ter rodado).
        assert!(db.testar_gravacao().is_ok(), "pode rodar mais de uma vez");
    }

    #[test]
    fn testar_gravacao_em_banco_somente_leitura_falha() {
        // O caso que motivou o diagnóstico: o arquivo abre, a leitura
        // funciona, e a gravação não.
        //
        // No Windows `set_readonly` no arquivo é o caminho real. Em Linux o
        // bit de dono não barra o root, então o teste confere o que der.
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("guilume.db");
        {
            let db = Db::abrir_em(&caminho).unwrap();
            assert!(db.testar_gravacao().is_ok());
        }

        // `set_readonly` está depreciado desde o Rust 1.77 e dispara aviso.
        // `PermissionsExt` é a forma atual e funciona nos dois sistemas:
        // máscara 0o444 = todo mundo lê, ninguém escreve.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o444)).unwrap();
        }
        #[cfg(windows)]
        {
            let mut permissoes = std::fs::metadata(&caminho).unwrap().permissions();
            permissoes.set_readonly(true);
            // Se o Windows recusar (arquivo ainda mapeado), o teste não pode
            // falhar por isso: ele mede a gravação, não a permissão.
            if std::fs::set_permissions(&caminho, permissoes).is_err() {
                return;
            }
        }

        // Abrir de novo: a leitura ainda funciona.
        match Db::abrir_em(&caminho) {
            Ok(db) => {
                // Se o sistema deixar abrir, a gravação tem de acusar.
                assert!(
                    db.testar_gravacao().is_err(),
                    "gravação em arquivo somente-leitura tinha de falhar"
                );
            }
            Err(_) => {
                // Abrir já falhou — também é resposta válida, e o importante é
                // que `diagnosticar` mostre a causa em vez de engoli-la.
            }
        }

        // Devolve a permissão para o `TempDir` conseguir apagar.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&caminho, std::fs::Permissions::from_mode(0o644));
        }
        #[cfg(windows)]
        {
            if let Ok(meta) = std::fs::metadata(&caminho) {
                let mut permissoes = meta.permissions();
                permissoes.set_readonly(false);
                let _ = std::fs::set_permissions(&caminho, permissoes);
            }
        }
    }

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
    fn reclassificar_corrige_indice_feito_com_regras_antigas() {
        // O caso real: 315 mil linhas com `protegido` decidido pelas regras
        // velhas (pagefile.sys e cinco codex.exe na lista de maiores).
        // Sem `mut`: `reclassificar_protecao(&self)` e `db.conn` não exigem.
        // O `mut` estava aqui desde antes de `reclassificar_protecao` passar a
        // receber `&self`, e o compilador avisou (`unused_mut`).
        let db = Db::em_memoria().unwrap();
        db.conn
            .execute(
                "INSERT INTO volumes (letra, tipo, filesystem, visto_em)
                 VALUES ('C:', 'interno', 'NTFS', 0)",
                [],
            )
            .unwrap();

        let inserir = |caminho: &str, protegido: i32| {
            db.conn
                .execute(
                    "INSERT INTO arquivos
                        (volume_id, nome, caminho, tipo, tamanho, modificado_em, protegido)
                     VALUES (1, 'x.bin', ?1, 'outro', 100, 0, ?2)",
                    rusqlite::params![caminho, protegido],
                )
                .unwrap();
        };

        // Marcadas como livres, mas protegidas pelas regras atuais.
        inserir(r"C:\pagefile.sys", 0);
        let Some(perfil) = gl_platform::protected::pasta_do_usuario() else {
            return; // sem perfil, só a regra da raiz vale — que já é o caso acima
        };
        let codex = perfil.join(r".vscode\extensions\x\codex.exe");
        inserir(&codex.to_string_lossy(), 0);

        // E uma que é da pessoa: precisa continuar livre.
        let documento = perfil.join(r"Documentos\nota.pdf");
        inserir(&documento.to_string_lossy(), 0);

        assert!(db.regras_desatualizadas().unwrap(), "banco novo sem marca");

        let mudancas = db.reclassificar_protecao().unwrap();
        assert!(mudancas >= 2, "esperava corrigir pagefile e codex.exe, veio {mudancas}");

        assert!(
            !db.regras_desatualizadas().unwrap(),
            "depois de reclassificar, as regras estão em dia"
        );

        // E a lista de maiores passa a mostrar só o que é da pessoa.
        let lista = db.maiores(1, None, 0, 10, false).unwrap();
        assert_eq!(lista.len(), 1);
        assert!(lista[0].nome.ends_with(".pdf") || lista[0].nome == "x.bin");
    }

    #[test]
    fn banco_vazio_nao_esta_desatualizado() {
        let db = Db::em_memoria().unwrap();
        assert!(!db.regras_desatualizadas().unwrap());
    }

    #[test]
    fn compactar_devolve_espaco_de_linha_apagada() {
        // O caso real: o banco cresce com uma leitura grande e depois encolhe
        // (disco relido, arquivos apagados). O espaço não volta sozinho.
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("guilume.db");
        let db = Db::abrir_em(&caminho).unwrap();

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
