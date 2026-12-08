//! Arquivos: gravação em lote, contagem, busca e maiores.
//!
//! Toda consulta aqui é servida por índice. As três perguntas que a interface
//! faz o tempo todo — "o que ocupa mais espaço?", "onde estão os arquivos
//! grandes?", "cadê o arquivo que eu procuro?" — estão respondidas neste
//! arquivo, e nenhuma delas lê o disco.

use crate::Db;
use gl_core::{EntryKind, FileRecord, Result};
use rusqlite::{params, Row};
use std::path::Path;

/// Um arquivo qualquer, sem precisar do tipo `ItemLido` do scanner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArquivoNovo {
    /// Caminho completo.
    pub caminho: String,
    /// Nome com extensão.
    pub nome: String,
    /// Tipo deduzido.
    pub kind: EntryKind,
    /// Tamanho em bytes.
    pub tamanho: u64,
    /// Modificado em (epoch).
    pub modificado_em: i64,
    /// Último acesso (epoch).
    pub aberto_em: Option<i64>,
}

/// Um arquivo agrupado por pasta, para o "onde está o espaço".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastaGrande {
    /// Caminho da pasta.
    pub caminho: String,
    /// Soma dos arquivos dela.
    pub bytes: u64,
    /// Quantos arquivos.
    pub arquivos: i64,
}

impl Db {
    /// Grava (ou atualiza) um lote de arquivos do disco.
    ///
    /// A chave é `(volume, caminho)`: regravar a mesma leitura atualiza em vez
    /// de duplicar. Quem sumiu do disco **não** é apagado — fica com
    /// `lido_em` antigo, e a Etapa 3 decide o que fazer com isso.
    pub fn gravar_itens(&mut self, volume_id: i64, itens: &[ArquivoNovo]) -> Result<()> {
        if itens.is_empty() {
            return Ok(());
        }

        let tx = self.conn_raw().transaction().map_err(erro)?;
        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO arquivos
                        (volume_id, pasta_id, nome, nome_busca, caminho, tipo, tamanho,
                         modificado_em, aberto_em, protegido, em_uso, lido_em)
                     VALUES (?1, NULL, ?2, ?9, ?3, ?4, ?5, ?6, ?7, ?8, 0, strftime('%s','now'))
                     ON CONFLICT(volume_id, caminho) DO UPDATE SET
                        nome          = excluded.nome,
                        nome_busca    = excluded.nome_busca,
                        tipo          = excluded.tipo,
                        tamanho       = excluded.tamanho,
                        modificado_em = excluded.modificado_em,
                        aberto_em     = COALESCE(excluded.aberto_em, arquivos.aberto_em),
                        lido_em       = excluded.lido_em",
                )
                .map_err(erro)?;

            for item in itens {
                // `caminho` aqui é texto (não PathBuf): é o que o banco guarda.
                let protegido =
                    !gl_platform::protected::verificar(Path::new(&item.caminho), None).e_livre();

                stmt.execute(params![
                    volume_id,
                    item.nome,
                    item.caminho,
                    tipo_para_texto(item.kind),
                    item.tamanho as i64,
                    item.modificado_em,
                    item.aberto_em,
                    protegido as i32,
                    normalizar(&item.nome),
                ])
                .map_err(erro)?;
            }
        }
        tx.commit().map_err(erro)?;
        Ok(())
    }

    /// Quantos arquivos existem no banco para um disco.
    pub fn contar_arquivos(&self, volume_id: i64) -> Result<i64> {
        self.conn()
            .query_row(
                "SELECT COUNT(*) FROM arquivos WHERE volume_id = ?1",
                [volume_id],
                |r| r.get(0),
            )
            .map_err(erro)
    }

    /// Soma dos tamanhos de um disco.
    pub fn tamanho_total(&self, volume_id: i64) -> Result<u64> {
        let total: i64 = self
            .conn()
            .query_row(
                "SELECT COALESCE(SUM(tamanho), 0) FROM arquivos WHERE volume_id = ?1",
                [volume_id],
                |r| r.get(0),
            )
            .map_err(erro)?;
        Ok(total as u64)
    }

    /// Os maiores arquivos, do maior para o menor.
    ///
    /// `pasta` limita a uma pasta (prefixo de caminho); `None` olha o disco
    /// inteiro. `acima_de` filtra por tamanho mínimo em bytes.
    pub fn maiores(
        &self,
        volume_id: i64,
        pasta: Option<&str>,
        acima_de: u64,
        limite: usize,
    ) -> Result<Vec<FileRecord>> {
        let mut sql = String::from(
            "SELECT id, volume_id, COALESCE(pasta_id, 0), nome, caminho, tipo,
                    tamanho, modificado_em, aberto_em, protegido, em_uso
             FROM arquivos
             WHERE volume_id = ?1 AND tamanho >= ?2",
        );
        if pasta.is_some() {
            sql.push_str(" AND caminho LIKE ?3");
        }
        sql.push_str(" ORDER BY tamanho DESC LIMIT ?4");

        let limite = limite.min(10_000) as i64;
        let padrao = pasta.map(|p| format!("{}%", p.trim_end_matches('\\')));

        let mut stmt = self.conn().prepare(&sql).map_err(erro)?;

        let resultado = match padrao {
            Some(p) => stmt
                .query_map(
                    params![volume_id, acima_de as i64, p, limite],
                    linha_para_arquivo,
                )
                .map_err(erro)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(erro),
            None => stmt
                .query_map(
                    params![volume_id, acima_de as i64, "", limite],
                    linha_para_arquivo,
                )
                .map_err(erro)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(erro),
        };
        resultado
    }

    /// Pastas que mais ocupam espaço.
    ///
    /// A primeira versão disto usava `reverse()`/`instr()` no SQL para cortar o
    /// caminho no último separador. **`reverse` não existe no SQLite** — e,
    /// mesmo se existisse, seria esperteza demais para uma consulta que vai ser
    /// lida por outra pessoa. Aqui o agrupamento é feito em Rust, com
    /// `Path::parent()`, que é a operação certa para a tarefa.
    ///
    /// Para a árvore completa (soma de cada pasta e de todas as subpastas), a
    /// Etapa 3 acumula em `pastas.tamanho`.
    pub fn pastas_que_mais_ocupam(
        &self,
        volume_id: i64,
        limite: usize,
    ) -> Result<Vec<PastaGrande>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT caminho, tamanho FROM arquivos
                 WHERE volume_id = ?1
                 ORDER BY tamanho DESC
                 LIMIT 500000",
            )
            .map_err(erro)?;

        let linhas_resultado = stmt
            .query_map([volume_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>();
        let linhas = linhas_resultado.map_err(erro)?;

        let mut por_pasta: std::collections::HashMap<String, (u64, i64)> =
            std::collections::HashMap::new();

        for (caminho, tamanho) in linhas {
            let pasta = Path::new(&caminho)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let entrada = por_pasta.entry(pasta).or_insert((0, 0));
            entrada.0 += tamanho;
            entrada.1 += 1;
        }

        let mut lista: Vec<PastaGrande> = por_pasta
            .into_iter()
            .map(|(caminho, (bytes, arquivos))| PastaGrande {
                caminho,
                bytes,
                arquivos,
            })
            .collect();

        // Maior primeiro; empate pelo caminho, para a lista não dançar entre
        // duas execuções.
        lista.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.caminho.cmp(&b.caminho)));
        lista.truncate(limite.min(1_000));
        Ok(lista)
    }

    /// Busca por parte do nome.
    ///
    /// Quatro decisões que valem registro:
    ///
    /// * **A busca é literal**: `%` e `_` digitados pela pessoa são tratados
    ///   como texto, não como curinga. Quem digita "50%" procura "50%".
    /// * **Acento não importa**: "orcamento" encontra "Orçamento". O `lower()`
    ///   do SQLite só mexe em ASCII, então a normalização é feita em Rust e o
    ///   banco guarda a coluna `nome_busca` já pronta.
    /// * **Hífen, ponto e sublinhado não separam palavra**: "nota fiscal"
    ///   encontra `nota-fiscal-fevereiro.pdf`.
    /// * **Todas as palavras precisam aparecer, em qualquer ordem**:
    ///   "escritorio contrato" encontra `Contrato - Escritório.pdf`. É o que a
    ///   pessoa espera ao digitar duas palavras.
    ///
    /// O filtro por tipo usa duas consultas explícitas, e não parâmetros
    /// montados na mão: a primeira palavra vai sempre como `?1`, e as demais
    /// entram por `?2`, `?3`… Montar SQL por concatenação com `Box<dyn ToSql>`
    /// funciona, mas é difícil de ler — e a busca é o lugar do código em que
    /// qualquer erro vira "não acho meus arquivos".
    pub fn buscar(
        &self,
        termo: &str,
        tipo: Option<EntryKind>,
        limite: usize,
    ) -> Result<Vec<FileRecord>> {
        let normalizado = normalizar(termo);
        if normalizado.is_empty() {
            return Ok(Vec::new());
        }

        let palavras: Vec<String> = normalizado
            .split_whitespace()
            .map(|p| format!("%{}%", escapar_like(p)))
            .collect();

        let limite = limite.min(5_000) as i64;
        let quantas = palavras.len();

        // ?1 é a primeira palavra; as próximas ocupam ?2..?n; o tipo (quando
        // existe) vem depois, e o limite por último.
        let mut sql = String::from(
            "SELECT id, volume_id, COALESCE(pasta_id, 0), nome, caminho, tipo,
                    tamanho, modificado_em, aberto_em, protegido, em_uso
             FROM arquivos
             WHERE nome_busca LIKE ?1 ESCAPE '\\'",
        );
        for i in 1..quantas {
            sql.push_str(&format!(
                " AND nome_busca LIKE ?{} ESCAPE '\\'",
                i + 1
            ));
        }

        let posicao_tipo = quantas + 1;
        if tipo.is_some() {
            sql.push_str(&format!(" AND tipo = ?{posicao_tipo}"));
        }
        let posicao_limite = if tipo.is_some() {
            posicao_tipo + 1
        } else {
            posicao_tipo
        };
        sql.push_str(&format!(" ORDER BY tamanho DESC LIMIT ?{posicao_limite}"));

        let mut stmt = self.conn().prepare(&sql).map_err(erro)?;

        // `params_from_iter` aceita uma lista heterogênea de parâmetros
        // (texto, texto, …, inteiro), o que dispensa um ramo por combinação.
        let mut parametros: Vec<rusqlite::types::Value> = palavras
            .iter()
            .map(|p| rusqlite::types::Value::Text(p.clone()))
            .collect();
        if let Some(t) = tipo {
            parametros.push(rusqlite::types::Value::Text(
                tipo_para_texto(t).to_string(),
            ));
        }
        parametros.push(rusqlite::types::Value::Integer(limite));

        let resultado = stmt
            .query_map(rusqlite::params_from_iter(parametros), linha_para_arquivo)
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }

    /// Um arquivo pelo id.
    pub fn arquivo(&self, id: i64) -> Result<Option<FileRecord>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT id, volume_id, COALESCE(pasta_id, 0), nome, caminho, tipo,
                        tamanho, modificado_em, aberto_em, protegido, em_uso
                 FROM arquivos WHERE id = ?1",
            )
            .map_err(erro)?;

        let mut linhas = stmt.query_map([id], linha_para_arquivo).map_err(erro)?;
        match linhas.next() {
            Some(Ok(a)) => Ok(Some(a)),
            Some(Err(e)) => Err(erro(e)),
            None => Ok(None),
        }
    }

    /// Marca uma pasta como lida (usado pela árvore).
    pub fn marcar_pasta_lida(&mut self, volume_id: i64, caminho: &str) -> Result<()> {
        self.conn_raw()
            .execute(
                "UPDATE pastas SET lido_em = strftime('%s','now')
                 WHERE volume_id = ?1 AND caminho = ?2",
                params![volume_id, caminho],
            )
            .map_err(erro)?;
        Ok(())
    }
}

/// Minúsculas, sem acento e com separadores de palavra trocados por espaço.
///
/// `"Orçamento-2026.pdf"` → `"orcamento 2026.pdf"`, que é o que a busca compara
/// com `"orcamento"` e com `"orcamento 2026"`. Assim quem digita com espaço
/// encontra o arquivo que usa hífen, ponto ou sublinhado.
pub fn normalizar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());

    for c in texto.to_lowercase().chars() {
        let trocado = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            '-' | '_' | '.' | ',' | ';' | ':' | '/' => ' ',
            outro => outro,
        };
        saida.push(trocado);
    }

    // Espaços repetidos viram um só: "nota   fiscal" busca igual a "nota fiscal".
    saida.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn escapar_like(texto: &str) -> String {
    texto
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub(crate) fn linha_para_arquivo(r: &Row<'_>) -> rusqlite::Result<FileRecord> {
    let tipo: String = r.get(5)?;
    Ok(FileRecord {
        id: gl_core::FileId(r.get(0)?),
        volume: gl_core::VolumeId(r.get(1)?),
        pasta: gl_core::FolderId(r.get(2)?),
        nome: r.get(3)?,
        caminho: std::path::PathBuf::from(r.get::<_, String>(4)?),
        kind: tipo_de_texto(&tipo),
        tamanho: r.get::<_, i64>(6)? as u64,
        modificado_em: r.get(7)?,
        aberto_em: r.get(8)?,
        assunto: None,
        protegido: r.get::<_, i32>(9)? != 0,
        em_uso: r.get::<_, i32>(10)? != 0,
    })
}

pub(crate) fn tipo_para_texto(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Pasta => "pasta",
        EntryKind::Documento => "documento",
        EntryKind::Imagem => "imagem",
        EntryKind::Video => "video",
        EntryKind::Audio => "audio",
        EntryKind::Programa => "programa",
        EntryKind::Compactado => "compactado",
        EntryKind::Outro => "outro",
    }
}

pub(crate) fn tipo_de_texto(texto: &str) -> EntryKind {
    match texto {
        "pasta" => EntryKind::Pasta,
        "documento" => EntryKind::Documento,
        "imagem" => EntryKind::Imagem,
        "video" => EntryKind::Video,
        "audio" => EntryKind::Audio,
        "programa" => EntryKind::Programa,
        "compactado" => EntryKind::Compactado,
        _ => EntryKind::Outro,
    }
}

fn erro(e: rusqlite::Error) -> gl_core::Error {
    gl_core::Error::Storage(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gl_core::EntryKind;

    fn item(nome: &str, tamanho: u64, pasta: &str) -> ArquivoNovo {
        ArquivoNovo {
            caminho: format!(r"C:\Users\Ana\{pasta}\{nome}"),
            nome: nome.into(),
            kind: EntryKind::pela_extensao(nome),
            tamanho,
            modificado_em: 1_700_000_000,
            aberto_em: None,
        }
    }

    fn banco_com_disco() -> (Db, i64) {
        let mut db = Db::em_memoria().unwrap();
        db.salvar_volumes(&[gl_core::Volume {
            id: gl_core::VolumeId::NOVO,
            letra: "C:".into(),
            rotulo: "Windows".into(),
            kind: gl_core::VolumeKind::Interno,
            filesystem: gl_core::FileSystem::Ntfs,
            total: 512_000_000_000,
            livre: 71_000_000_000,
            online: true,
        }])
        .unwrap();
        let id = db.volume_por_letra("C:").unwrap().unwrap().id.0;
        (db, id)
    }

    #[test]
    fn grava_e_conta() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[item("a.pdf", 100, "Doc"), item("b.jpg", 200, "Doc")],
        )
        .unwrap();

        assert_eq!(db.contar_arquivos(v).unwrap(), 2);
        assert_eq!(db.tamanho_total(v).unwrap(), 300);
    }

    #[test]
    fn regravar_atualiza_em_vez_de_duplicar() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("a.pdf", 100, "Doc")]).unwrap();
        db.gravar_itens(v, &[item("a.pdf", 900, "Doc")]).unwrap();

        assert_eq!(db.contar_arquivos(v).unwrap(), 1);
        assert_eq!(db.tamanho_total(v).unwrap(), 900);
    }

    #[test]
    fn lote_vazio_nao_faz_nada() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[]).unwrap();
        assert_eq!(db.contar_arquivos(v).unwrap(), 0);
    }

    #[test]
    fn maiores_vem_em_ordem_decrescente() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("pequeno.txt", 10, "A"),
                item("grande.mkv", 5_000, "A"),
                item("medio.pdf", 500, "B"),
            ],
        )
        .unwrap();

        let lista = db.maiores(v, None, 0, 10).unwrap();
        assert_eq!(lista[0].nome, "grande.mkv");
        assert_eq!(lista[1].nome, "medio.pdf");
        assert_eq!(lista[2].nome, "pequeno.txt");
    }

    #[test]
    fn maiores_respeitam_tamanho_minimo_e_limite() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("a.txt", 10, "A"),
                item("b.txt", 1_000, "A"),
                item("c.txt", 2_000, "A"),
            ],
        )
        .unwrap();

        let acima = db.maiores(v, None, 500, 10).unwrap();
        assert_eq!(acima.len(), 2);

        let dois = db.maiores(v, None, 0, 2).unwrap();
        assert_eq!(dois.len(), 2);
    }

    #[test]
    fn maiores_por_pasta_usam_prefixo() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("foto.jpg", 900, r"Fotos\2024"),
                item("video.mp4", 5_000, r"Fotos\2024"),
                item("nota.pdf", 700, "Documentos"),
            ],
        )
        .unwrap();

        let lista = db.maiores(v, Some(r"C:\Users\Ana\Fotos"), 0, 10).unwrap();
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].nome, "video.mp4");
    }

    #[test]
    fn busca_encontra_por_parte_do_nome_sem_ligar_para_maiusculas() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("Nota Fiscal Janeiro.pdf", 100, "Doc"),
                item("nota-fiscal-fevereiro.pdf", 200, "Doc"),
                item("foto.jpg", 50, "Doc"),
            ],
        )
        .unwrap();

        // Espaço no nome e hífen no outro: a busca não deve exigir que a
        // pessoa adivinhe o separador.
        let achados = db.buscar("nota fiscal", None, 10).unwrap();
        assert_eq!(achados.len(), 2, "espaço e hífen devem dar no mesmo");
    }

    #[test]
    fn busca_ignora_acento() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("Orçamento 2026.xlsx", 100, "Doc"),
                item("Ação judicial.pdf", 200, "Doc"),
                item("relatorio.pdf", 50, "Doc"),
            ],
        )
        .unwrap();

        assert_eq!(db.buscar("orcamento", None, 10).unwrap().len(), 1);
        assert_eq!(db.buscar("ação", None, 10).unwrap().len(), 1);
        // E o contrário também: quem digita com acento acha sem acento.
        assert_eq!(db.buscar("ação judicial", None, 10).unwrap().len(), 1);
    }

    #[test]
    fn busca_nao_liga_para_espacos_repetidos() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("nota fiscal.pdf", 10, "Doc")]).unwrap();
        assert_eq!(db.buscar("nota    fiscal", None, 10).unwrap().len(), 1);
    }

    #[test]
    fn normalizar_tira_acento_separador_e_caixa() {
        // O ponto **também** vira espaço: é o que faz "orcamento 2026"
        // encontrar "Orçamento-2026.pdf". Por isso "pdf" fica separado.
        assert_eq!(normalizar("Orçamento-2026.pdf"), "orcamento 2026 pdf");
        assert_eq!(normalizar("Nota   FISCAL"), "nota fiscal");
        assert_eq!(normalizar("Ação_JUDICIAL"), "acao judicial");
        assert_eq!(normalizar("relatorio_final-v2.txt"), "relatorio final v2 txt");
    }

    #[test]
    fn busca_acha_o_arquivo_por_qualquer_pedaco_do_nome() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("Orçamento-2026.pdf", 100, "Doc"),
                item("relatorio_final-v2.txt", 50, "Doc"),
            ],
        )
        .unwrap();

        for termo in ["orçamento", "orcamento", "2026", "pdf", "ORÇAMENTO 2026"] {
            assert_eq!(
                db.buscar(termo, None, 10).unwrap().len(),
                1,
                "não achou com {termo:?}"
            );
        }
        assert_eq!(db.buscar("relatorio v2", None, 10).unwrap().len(), 1);
    }

    #[test]
    fn busca_trata_porcento_como_texto_e_nao_como_curinga() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("desconto 50%.pdf", 100, "Doc"),
                item("relatorio.pdf", 200, "Doc"),
            ],
        )
        .unwrap();

        let achados = db.buscar("50%", None, 10).unwrap();
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].nome, "desconto 50%.pdf");
    }

    #[test]
    fn busca_vazia_nao_devolve_o_disco_inteiro() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("a.pdf", 1, "Doc")]).unwrap();
        assert!(db.buscar("   ", None, 10).unwrap().is_empty());
    }

    #[test]
    fn busca_por_tipo() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("relatorio.pdf", 100, "Doc"),
                item("relatorio.jpg", 200, "Doc"),
            ],
        )
        .unwrap();

        let imagens = db.buscar("relatorio", Some(EntryKind::Imagem), 10).unwrap();
        assert_eq!(imagens.len(), 1);
        assert_eq!(imagens[0].nome, "relatorio.jpg");
    }

    #[test]
    fn arquivo_por_id() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("a.pdf", 42, "Doc")]).unwrap();
        let achado = db.buscar("a.pdf", None, 1).unwrap().remove(0);

        let de_novo = db.arquivo(achado.id.0).unwrap().unwrap();
        assert_eq!(de_novo.tamanho, 42);
        assert!(db.arquivo(9_999).unwrap().is_none());
    }

    #[test]
    fn pastas_que_mais_ocupam_agrupam_pela_pasta_do_arquivo() {
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("a.bin", 1_000, r"Videos"),
                item("b.bin", 2_000, r"Videos"),
                item("c.bin", 500, r"Documentos"),
            ],
        )
        .unwrap();

        let pastas = db.pastas_que_mais_ocupam(v, 10).unwrap();
        assert_eq!(pastas.len(), 2, "Videos e Documentos");
        assert_eq!(pastas[0].bytes, 3_000);
        assert_eq!(pastas[0].arquivos, 2);
        assert!(pastas[0].caminho.ends_with("Videos"), "pasta: {}", pastas[0].caminho);
    }
}
