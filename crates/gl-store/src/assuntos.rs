//! Assuntos e as regras que ligam arquivos a eles.
//!
//! A pessoa cria um assunto ("Notas fiscais", cor verde, ícone de documento) e
//! diz o que entra nele de três jeitos:
//!
//! | Regra | Exemplo | Vale para |
//! | --- | --- | --- |
//! | `pasta` | `C:\Users\Ana\Documentos\Notas` | tudo dentro da pasta |
//! | `extensao` | `pdf` | todos os PDFs de todos os discos |
//! | `nome` | `nota fiscal` | arquivos cujo nome contém o texto |
//!
//! Também há a ligação `manual`, feita arquivo por arquivo na lista.

use crate::Db;
use gl_core::{Category, Cor, Result};
use rusqlite::{params, Row};

/// Tipo de regra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoRegra {
    /// Tudo dentro de uma pasta.
    Pasta,
    /// Todos os arquivos com a extensão.
    Extensao,
    /// Arquivos cujo nome contém o texto.
    Nome,
}

impl TipoRegra {
    /// Texto no banco.
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Pasta => "pasta",
            Self::Extensao => "extensao",
            Self::Nome => "nome",
        }
    }

    /// Descrição para a tela de assuntos.
    pub fn descricao(self) -> &'static str {
        match self {
            Self::Pasta => "Tudo dentro de uma pasta",
            Self::Extensao => "Todos os arquivos de um tipo",
            Self::Nome => "Arquivos com uma palavra no nome",
        }
    }
}

/// Uma regra ligada a um assunto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regra {
    /// Id no banco.
    pub id: i64,
    /// Assunto a que pertence.
    pub assunto: i64,
    /// Que tipo de correspondência.
    pub tipo: TipoRegra,
    /// O que comparar (pasta, extensão ou trecho do nome).
    pub valor: String,
}

impl Db {
    /// Cria um assunto e devolve o id.
    pub fn criar_assunto(&mut self, assunto: &Category) -> Result<i64> {
        if let Err(motivo) = assunto.validar(&self.assuntos()?) {
            return Err(gl_core::Error::Other(motivo.to_string()));
        }
        self.conn_raw()
            .execute(
                "INSERT INTO assuntos (nome, cor, icone, ordem, padrao, criado_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, strftime('%s','now'))",
                params![
                    assunto.nome.trim(),
                    assunto.cor.to_hex(),
                    assunto.icone,
                    assunto.ordem,
                    assunto.padrao as i32,
                ],
            )
            .map_err(erro)?;
        Ok(self.conn_raw().last_insert_rowid())
    }

    /// Todos os assuntos, na ordem escolhida.
    pub fn assuntos(&self) -> Result<Vec<Category>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, nome, cor, icone, ordem, padrao
                 FROM assuntos ORDER BY ordem, nome",
            )
            .map_err(erro)?;

        let resultado = stmt.query_map([], linha_para_assunto)
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }

    /// Muda nome, cor ou ícone. `padrao` nunca é apagado, só editado.
    pub fn atualizar_assunto(&mut self, assunto: &Category) -> Result<()> {
        if let Err(motivo) = assunto.validar(&self.assuntos()?) {
            return Err(gl_core::Error::Other(motivo.to_string()));
        }
        self.conn_raw()
            .execute(
                "UPDATE assuntos SET nome = ?1, cor = ?2, icone = ?3, ordem = ?4
                 WHERE id = ?5",
                params![
                    assunto.nome.trim(),
                    assunto.cor.to_hex(),
                    assunto.icone,
                    assunto.ordem,
                    assunto.id
                ],
            )
            .map_err(erro)?;
        Ok(())
    }

    /// Apaga um assunto e as regras dele. Os arquivos não são tocados.
    ///
    /// O assunto padrão não pode sair: se sair, os arquivos dele ficariam sem
    /// lugar e a pessoa não teria como desfazer.
    pub fn apagar_assunto(&mut self, id: i64) -> Result<()> {
        let padrao: i32 = self
            .conn_raw()
            .query_row("SELECT padrao FROM assuntos WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .map_err(erro)?;

        if padrao != 0 {
            return Err(gl_core::Error::Other(
                "Este é o assunto principal e não pode ser apagado.".into(),
            ));
        }

        self.conn_raw()
            .execute("DELETE FROM assuntos WHERE id = ?1", [id])
            .map_err(erro)?;
        Ok(())
    }

    /// Adiciona uma regra a um assunto.
    pub fn adicionar_regra(&mut self, assunto: i64, tipo: TipoRegra, valor: &str) -> Result<i64> {
        let valor = valor.trim();
        if valor.is_empty() {
            return Err(gl_core::Error::Other("Diga o que entra neste assunto.".into()));
        }
        self.conn_raw()
            .execute(
                "INSERT INTO regras_assunto (assunto_id, tipo, valor, criada_em)
                 VALUES (?1, ?2, ?3, strftime('%s','now'))",
                params![assunto, tipo.como_texto(), valor],
            )
            .map_err(erro)?;
        Ok(self.conn_raw().last_insert_rowid())
    }

    /// Regras de um assunto.
    pub fn regras(&self, assunto: i64) -> Result<Vec<Regra>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, assunto_id, tipo, valor FROM regras_assunto
                 WHERE assunto_id = ?1 ORDER BY id",
            )
            .map_err(erro)?;

        let resultado = stmt.query_map([assunto], |r| {
            let tipo: String = r.get(2)?;
            Ok(Regra {
                id: r.get(0)?,
                assunto: r.get(1)?,
                tipo: match tipo.as_str() {
                    "pasta" => TipoRegra::Pasta,
                    "extensao" => TipoRegra::Extensao,
                    _ => TipoRegra::Nome,
                },
                valor: r.get(3)?,
            })
        })
        .map_err(erro)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(erro);
        resultado
    }

    /// Remove uma regra (os arquivos continuam ligados até a próxima leitura).
    pub fn remover_regra(&mut self, id: i64) -> Result<()> {
        self.conn_raw()
            .execute("DELETE FROM regras_assunto WHERE id = ?1", [id])
            .map_err(erro)?;
        Ok(())
    }

    /// Quantos arquivos estão em cada assunto — para os cartões da tela.
    pub fn contagem_por_assunto(&self) -> Result<Vec<(i64, i64)>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT assunto_id, COUNT(*) FROM arquivo_assunto
                 GROUP BY assunto_id ORDER BY COUNT(*) DESC",
            )
            .map_err(erro)?;

        let resultado = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }
}

fn linha_para_assunto(r: &Row<'_>) -> rusqlite::Result<Category> {
    let cor: String = r.get(2)?;
    Ok(Category {
        id: r.get(0)?,
        nome: r.get(1)?,
        cor: Cor::from_hex(&cor).unwrap_or(Cor([0x80, 0x80, 0x80])),
        icone: r.get(3)?,
        ordem: r.get(4)?,
        padrao: r.get::<_, i32>(5)? != 0,
    })
}

fn erro(e: rusqlite::Error) -> gl_core::Error {
    gl_core::Error::Storage(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        Db::em_memoria().unwrap()
    }

    fn assunto(nome: &str) -> Category {
        Category {
            id: 0,
            nome: nome.into(),
            cor: Cor::from_hex("#3f9be8").unwrap(),
            icone: "doc".into(),
            ordem: 0,
            padrao: false,
        }
    }

    #[test]
    fn cria_e_le_assunto() {
        let mut db = db();
        let id = db.criar_assunto(&assunto("Notas fiscais")).unwrap();

        let lista = db.assuntos().unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].id, id);
        assert_eq!(lista[0].cor.to_hex(), "#3f9be8");
    }

    #[test]
    fn cor_e_nome_sobrevivem_ida_e_volta() {
        let mut db = db();
        db.criar_assunto(&assunto("Fotos")).unwrap();

        let mut lista = db.assuntos().unwrap();
        lista[0].cor = Cor::from_hex("#e6a68a").unwrap();
        lista[0].nome = "Fotos da família".into();
        db.atualizar_assunto(&lista[0]).unwrap();

        let depois = db.assuntos().unwrap();
        assert_eq!(depois[0].nome, "Fotos da família");
        assert_eq!(depois[0].cor.to_hex(), "#e6a68a");
    }

    #[test]
    fn nome_repetido_e_recusado_na_criacao() {
        let mut db = db();
        db.criar_assunto(&assunto("Fotos")).unwrap();
        assert!(db.criar_assunto(&assunto("fotos")).is_err());
    }

    #[test]
    fn assunto_padrao_nao_pode_ser_apagado() {
        let mut db = db();
        let mut padrao = assunto("Geral");
        padrao.padrao = true;
        let id = db.criar_assunto(&padrao).unwrap();

        let erro = db.apagar_assunto(id).unwrap_err();
        assert!(erro.user_message().contains("assunto principal"));
    }

    #[test]
    fn apagar_assunto_nao_apaga_arquivos() {
        let mut db = db();
        let id = db.criar_assunto(&assunto("Temporário")).unwrap();
        db.apagar_assunto(id).unwrap();

        let restantes: i64 = db
            .conn()
            .query_row("SELECT COUNT(*) FROM arquivos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(restantes, 0); // nada foi criado nem apagado
    }

    #[test]
    fn regras_vao_e_voltam() {
        let mut db = db();
        let id = db.criar_assunto(&assunto("Fotos")).unwrap();
        db.adicionar_regra(id, TipoRegra::Extensao, "jpg").unwrap();
        db.adicionar_regra(id, TipoRegra::Pasta, r"C:\Users\Ana\Fotos")
            .unwrap();

        let regras = db.regras(id).unwrap();
        assert_eq!(regras.len(), 2);
        assert_eq!(regras[0].tipo, TipoRegra::Extensao);
        assert_eq!(regras[1].valor, r"C:\Users\Ana\Fotos");

        db.remover_regra(regras[0].id).unwrap();
        assert_eq!(db.regras(id).unwrap().len(), 1);
    }

    #[test]
    fn regra_vazia_e_recusada() {
        let mut db = db();
        let id = db.criar_assunto(&assunto("Fotos")).unwrap();
        assert!(db.adicionar_regra(id, TipoRegra::Nome, "   ").is_err());
    }
}
