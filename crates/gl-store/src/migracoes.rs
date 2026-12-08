//! Migrações do esquema.
//!
//! Cada arquivo em `migrations/` é aplicado uma vez, na ordem do nome, dentro
//! de uma transação. O número no fim do nome é a versão:
//! `001_inicial.sql` → versão 1.
//!
//! ## Regra para quem for mexer no esquema
//!
//! **Nunca edite uma migração já publicada.** Crie `002_o_que_muda.sql`. Quem
//! já tem o banco antigo só recebe o que falta; quem instala agora recebe as
//! duas em ordem. Editar a 001 deixaria os dois em estados diferentes.

use gl_core::Result;
use rusqlite::Connection;

/// Migrações embutidas no binário (ordem = ordem de execução).
const MIGRACOES: &[(i64, &str)] = &[
    (1, include_str!("../migrations/001_inicial.sql")),
    (2, include_str!("../migrations/002_listas_uteis.sql")),
];

/// Última versão conhecida por este binário.
pub const ULTIMA_VERSAO: i64 = 2;

/// Aplica o que estiver faltando.
pub(crate) fn aplicar(conn: &mut Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_version (
             versao INTEGER NOT NULL PRIMARY KEY,
             aplicada_em INTEGER NOT NULL
         );",
    )
    .map_err(erro)?;

    let atual = versao(conn)?;

    for (versao, sql) in MIGRACOES {
        if *versao <= atual {
            continue;
        }

        let tx = conn.transaction().map_err(erro)?;
        tx.execute_batch(sql).map_err(erro)?;
        tx.execute(
            "INSERT INTO schema_version (versao, aplicada_em)
             VALUES (?1, strftime('%s','now'))",
            [versao],
        )
        .map_err(erro)?;
        tx.commit().map_err(erro)?;
    }

    Ok(())
}

/// Versão aplicada atualmente (`0` quando o banco é novo).
pub(crate) fn versao(conn: &Connection) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(MAX(versao), 0) FROM schema_version",
        [],
        |r| r.get::<_, i64>(0),
    )
    .map_err(erro)
}

/// Marca, no banco, com que regras ele foi montado.
///
/// ## Por que isto existe
///
/// `arquivos.protegido` é **decisão gravada**, não cálculo na hora da consulta:
/// é o que faz a lista de maiores abrir em milissegundos em vez de reavaliar
/// 315 mil caminhos. O efeito colateral apareceu na prática — depois de
/// melhorar as regras de proteção, o índice antigo continuou mostrando
/// `pagefile.sys` e cinco cópias de `codex.exe`, porque aquelas linhas tinham
/// sido classificadas pelas regras velhas.
///
/// A saída não é reclassificar a cada abertura (seria uma varredura de 315 mil
/// linhas em cada `diagnosticar`). É comparar um número: se as regras mudaram
/// desde a última leitura, o índice está desatualizado — e o Guilume diz isso,
/// em vez de mostrar números errados com cara de certos.
///
/// **Quem mexer nas regras de proteção precisa incrementar este número.**
pub const REGRAS_DE_PROTECAO: i64 = 2;

/// Regras com que este banco foi marcado (`0` quando nunca foi marcado).
pub(crate) fn regras_marcadas(conn: &Connection) -> Result<i64> {
    // Salvar o número não é escrever no banco: uma chave em
    // `PRAGMA user_version` é grátis e não precisa de migração.
    conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
        .map_err(erro)
}

/// Grava as regras em uso no banco.
pub(crate) fn marcar_regras(conn: &Connection, regras: i64) -> Result<()> {
    conn.pragma_update(None, "user_version", regras)
        .map_err(erro)
}

fn erro(e: rusqlite::Error) -> gl_core::Error {
    gl_core::Error::Storage(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_migracoes_estao_em_ordem() {
        let mut anterior = 0;
        for (versao, _) in MIGRACOES {
            assert!(*versao > anterior, "migração fora de ordem: {versao}");
            anterior = *versao;
        }
        assert_eq!(anterior, ULTIMA_VERSAO);
    }

    #[test]
    fn banco_novo_comeca_na_versao_zero() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (versao INTEGER PRIMARY KEY, aplicada_em INTEGER);",
        )
        .unwrap();
        assert_eq!(versao(&conn).unwrap(), 0);
    }

    #[test]
    fn banco_da_versao_1_recebe_a_2_sem_perder_dado() {
        // Este é o caso de quem já rodou `guilume ler C:` antes desta
        // mudança: o banco tem 315 mil linhas e versão 1. A migração 002
        // precisa entrar sem tocar nos arquivos.
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (versao INTEGER PRIMARY KEY, aplicada_em INTEGER);",
        )
        .unwrap();
        conn.execute_batch(MIGRACOES[0].1).unwrap();
        conn.execute(
            "INSERT INTO schema_version (versao, aplicada_em) VALUES (1, 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO volumes (letra, tipo, filesystem, visto_em)
             VALUES ('C:', 'interno', 'NTFS', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO arquivos
                (volume_id, nome, caminho, tipo, tamanho, modificado_em)
             VALUES (1, 'nota.pdf', 'C:\\Users\\Ana\\nota.pdf', 'documento', 42, 0)",
            [],
        )
        .unwrap();

        aplicar(&mut conn).unwrap();

        assert_eq!(versao(&conn).unwrap(), ULTIMA_VERSAO);
        let quantos: i64 = conn
            .query_row("SELECT COUNT(*) FROM arquivos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(quantos, 1, "a migração não perde arquivo já lido");

        // E os índices que não se pagavam saíram.
        let indice_busca: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                  WHERE type = 'index' AND name = 'idx_arquivos_busca'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(indice_busca, 0);
    }

    #[test]
    fn gatilho_da_migracao_2_soma_na_pasta() {
        // Prova que o gatilho existe e funciona, sem passar pelo código Rust:
        // é ele que mantém `pastas.tamanho` em dia.
        let mut db = crate::Db::em_memoria().unwrap();
        let conn = db.conn_raw();
        conn.execute(
            "INSERT INTO volumes (letra, tipo, filesystem, visto_em)
             VALUES ('C:', 'interno', 'NTFS', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO pastas (volume_id, nome, caminho, profundidade)
             VALUES (1, 'Videos', 'C:\\Videos', 1)",
            [],
        )
        .unwrap();
        let pasta_id: i64 = conn
            .query_row("SELECT id FROM pastas WHERE caminho = 'C:\\Videos'", [], |r| {
                r.get(0)
            })
            .unwrap();

        let inserir = |tamanho: i64| {
            conn.execute(
                "INSERT INTO arquivos
                    (volume_id, pasta_id, nome, caminho, tipo, tamanho, modificado_em)
                 VALUES (1, ?1, 'a.mp4', 'C:\\Videos\\a.mp4', 'video', ?2, 0)
                 ON CONFLICT(volume_id, caminho) DO UPDATE SET tamanho = excluded.tamanho",
                [pasta_id, tamanho],
            )
            .unwrap();
        };

        inserir(1_000);
        let (t, a): (i64, i64) = conn
            .query_row("SELECT tamanho, arquivos FROM pastas WHERE id = ?1", [pasta_id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!((t, a), (1_000, 1));

        // Regravar com outro tamanho ajusta, não soma de novo.
        inserir(2_500);
        let t: i64 = conn
            .query_row("SELECT tamanho FROM pastas WHERE id = ?1", [pasta_id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(t, 2_500, "regravação troca o valor, não acumula");
    }
}
