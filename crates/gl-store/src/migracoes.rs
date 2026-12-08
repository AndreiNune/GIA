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
const MIGRACOES: &[(i64, &str)] = &[(1, include_str!("../migrations/001_inicial.sql"))];

/// Última versão conhecida por este binário.
pub const ULTIMA_VERSAO: i64 = 1;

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
}
