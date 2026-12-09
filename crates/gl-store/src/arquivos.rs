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

/// Uma pasta como ela está guardada, para montar a árvore na tela.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastaNaArvore {
    /// Caminho completo.
    pub caminho: String,
    /// Quantos níveis abaixo da raiz do disco (a raiz é 0).
    pub profundidade: i64,
    /// Bytes dos arquivos que estão **diretamente** nela.
    pub bytes: u64,
    /// Quantos arquivos diretamente nela.
    pub arquivos: i64,
    /// `true` para `Windows`, `AppData` e afins.
    pub protegida: bool,
}

impl Db {
    /// Grava (ou atualiza) um lote de arquivos do disco.
    ///
    /// A chave é `(volume, caminho)`: regravar a mesma leitura atualiza em vez
    /// de duplicar. Quem sumiu do disco **não** é apagado — fica com
    /// `lido_em` antigo, e a Etapa 3 decide o que fazer com isso.
    pub fn gravar_itens(&mut self, volume_id: i64, itens: &[ArquivoNovo]) -> Result<()> {
        self.gravar_itens_para(volume_id, itens, None)
    }

    /// Igual a [`Db::gravar_itens`], com o perfil do usuário explícito.
    ///
    /// Existe por um defeito real de teste: `verificar(caminho, None)` cai em
    /// `pasta_do_usuario()`, que numa máquina de verdade devolve
    /// `C:\Users\<a conta de quem roda>`. Nos testes, que gravam
    /// `C:\Users\Ana\...`, a regra de "outra conta do computador" marcava
    /// **todos** os arquivos como protegidos e as consultas de `maiores`
    /// voltavam vazias.
    ///
    /// O teste passava em Linux (sem `USERPROFILE`, `pasta_do_usuario()` é
    /// `None` e a regra não se aplica) e falhava no Windows — o pior tipo de
    /// teste: verde na máquina de quem escreveu, vermelho na de quem usa.
    ///
    /// Receber o perfil permite ao teste dizer de quem é `C:\Users\Ana` em
    /// vez de herdar o nome da conta real.
    pub fn gravar_itens_para(
        &mut self,
        volume_id: i64,
        itens: &[ArquivoNovo],
        perfil: Option<&Path>,
    ) -> Result<()> {
        if itens.is_empty() {
            return Ok(());
        }

        let tx = self.conn_raw().transaction().map_err(erro)?;

        // A pasta de cada arquivo é resolvida e criada **antes** das gravações:
        // o gatilho da migração 002 soma em `pastas` usando `pasta_id`, então
        // ele precisa existir na hora do INSERT.
        let pastas = garantir_pastas(&tx, volume_id, itens)?;

        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT INTO arquivos
                        (volume_id, pasta_id, nome, nome_busca, caminho, tipo, tamanho,
                         modificado_em, aberto_em, protegido, em_uso, lido_em)
                     VALUES (?1, ?10, ?2, ?9, ?3, ?4, ?5, ?6, ?7, ?8, 0, strftime('%s','now'))
                     ON CONFLICT(volume_id, caminho) DO UPDATE SET
                        nome          = excluded.nome,
                        nome_busca    = excluded.nome_busca,
                        tipo          = excluded.tipo,
                        tamanho       = excluded.tamanho,
                        modificado_em = excluded.modificado_em,
                        aberto_em     = COALESCE(excluded.aberto_em, arquivos.aberto_em),
                        -- `pasta_id` e `protegido` também: quem leu o disco quando a
                        -- tabela `pastas` ainda estava vazia ficou com `NULL` em
                        -- tudo, e sem estas duas linhas reler o disco nunca
                        -- consertaria. O gatilho `arquivos_ajustam_na_pasta`
                        -- cuida de mover a soma de uma pasta para a outra.
                        pasta_id      = excluded.pasta_id,
                        protegido     = excluded.protegido,
                        lido_em       = excluded.lido_em",
                )
                .map_err(erro)?;

            for item in itens {
                // `caminho` aqui é texto (não PathBuf): é o que o banco guarda.
                let protegido =
                    !gl_platform::protected::verificar(Path::new(&item.caminho), perfil).e_livre();

                let pasta_id = pasta_de(&item.caminho).and_then(|p| pastas.get(&p).copied());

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
                    pasta_id,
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
    ///
    /// ## Por que arquivo protegido fica de fora
    ///
    /// A primeira leitura de um disco real devolveu isto no topo da lista:
    /// `pagefile.sys`, quatro cópias de `codex.exe` dentro de extensões do
    /// editor e dois objetos internos do `.git`. Os números estavam certos —
    /// os arquivos são grandes mesmo. Mas a pergunta da pessoa era "o que está
    /// ocupando **o meu** disco?", e a resposta útil não é o arquivo de
    /// paginação do Windows nem o cache do editor.
    ///
    /// A lista mostra o que a pessoa pode decidir. Quem quiser ver tudo passa
    /// `incluir_protegidos = true` — é o que a tela de Configurações faz.
    pub fn maiores(
        &self,
        volume_id: i64,
        pasta: Option<&str>,
        acima_de: u64,
        limite: usize,
        incluir_protegidos: bool,
    ) -> Result<Vec<FileRecord>> {
        let mut sql = String::from(
            "SELECT id, volume_id, COALESCE(pasta_id, 0), nome, caminho, tipo,
                    tamanho, modificado_em, aberto_em, protegido, em_uso
             FROM arquivos
             WHERE volume_id = ?1 AND tamanho >= ?2",
        );
        if !incluir_protegidos {
            sql.push_str(" AND protegido = 0");
        }
        let posicao_pasta = 3;
        if pasta.is_some() {
            sql.push_str(&format!(" AND caminho LIKE ?{posicao_pasta}"));
        }
        let posicao_limite = if pasta.is_some() {
            posicao_pasta + 1
        } else {
            posicao_pasta
        };
        sql.push_str(&format!(" ORDER BY tamanho DESC LIMIT ?{posicao_limite}"));

        let limite = limite.min(10_000) as i64;
        let padrao = pasta.map(|p| format!("{}%", p.trim_end_matches('\\')));

        // Lista heterogênea (inteiro, inteiro, [texto], inteiro) montada uma
        // vez só: evita um ramo de código por combinação de filtros.
        let mut parametros = vec![
            rusqlite::types::Value::Integer(volume_id),
            rusqlite::types::Value::Integer(acima_de as i64),
        ];
        if let Some(p) = padrao {
            parametros.push(rusqlite::types::Value::Text(p));
        }
        parametros.push(rusqlite::types::Value::Integer(limite));

        let mut stmt = self.conn().prepare(&sql).map_err(erro)?;
        // `query_map` guarda emprestado o `stmt`: a coleta precisa terminar
        // antes de a função sair, senão o temporário vive mais que o `stmt`.
        let resultado = stmt
            .query_map(rusqlite::params_from_iter(parametros), linha_para_arquivo)
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }

    /// Pastas que mais ocupam espaço, por soma **direta** dos arquivos.
    ///
    /// A CLI **não** usa esta função: ela pede [`Db::pastas_do_disco`] e soma a
    /// árvore, porque a pergunta da pessoa inclui as subpastas. Esta aqui
    /// responde "o que está direto na pasta" e serve de apoio a testes e à
    /// conferência de números.
    ///
    /// Lê `pastas`, que é mantida em dia pela gravação — não varre mais os
    /// arquivos a cada pergunta. Antes disto, cada chamada lia até 500 mil
    /// linhas de `arquivos` e agrupava em Rust; a soma de uma pasta não muda
    /// entre duas consultas, então era trabalho repetido.
    ///
    /// O número aqui é o que está **na pasta**, sem as subpastas. A soma da
    /// árvore é outro cálculo (Etapa 3), e é barato justamente porque este já
    /// está pronto.
    pub fn pastas_que_mais_ocupam(
        &self,
        volume_id: i64,
        limite: usize,
        incluir_protegidas: bool,
    ) -> Result<Vec<PastaGrande>> {
        let mut sql = String::from(
            "SELECT caminho, tamanho, arquivos FROM pastas
             WHERE volume_id = ?1 AND arquivos > 0",
        );
        if !incluir_protegidas {
            sql.push_str(" AND protegida = 0");
        }
        sql.push_str(" ORDER BY tamanho DESC, caminho ASC LIMIT ?2");

        let mut stmt = self.conn().prepare(&sql).map_err(erro)?;
        let lista = stmt
            .query_map(params![volume_id, limite.min(1_000) as i64], |r| {
                Ok(PastaGrande {
                    caminho: r.get(0)?,
                    bytes: r.get::<_, i64>(1)? as u64,
                    arquivos: r.get(2)?,
                })
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        lista
    }

    /// Bytes e quantidade de arquivos **soltos na raiz** do disco.
    ///
    /// `C:\pagefile.sys`, `C:\setup.exe`: arquivos que não estão em pasta
    /// nenhuma. Sem esta conta eles sumiriam do total da árvore, e o número da
    /// tela ficaria menor que o disco — erro que ninguém nota, porque continua
    /// plausível.
    ///
    /// ## Por que pelo caminho, e não por `pasta_id IS NULL`
    ///
    /// A primeira versão usava `pasta_id IS NULL`. Parece certo — a gravação
    /// guarda `NULL` quando `pasta_de` não acha pai —, mas parte do banco foi
    /// gravada quando a tabela `pastas` estava vazia, e ali `pasta_id` é `NULL`
    /// em **todos** os arquivos.
    ///
    /// Resultado: `bytes_soltos_na_raiz` dizia que os 34,9 GB do disco estavam
    /// soltos na raiz, enquanto `arvore_dos_arquivos` punha os mesmos arquivos
    /// dentro de pastas pelo caminho. A árvore somava os dois e o total virava
    /// 63,3 GB num disco de 239 GB — cada arquivo contado duas vezes.
    ///
    /// O caminho é a única fonte de verdade: é a mesma regra que a árvore usa.
    /// Duas fontes para a mesma pergunta sempre acabam discordando.
    pub fn bytes_soltos_na_raiz(&self, volume_id: i64) -> Result<(u64, u64)> {
        // `pasta_de` devolve `None` para `C:\setup.exe` e para `C:`; a
        // comparação em SQL seria outra regra para a mesma coisa. Uma
        // varredura de caminho custa o mesmo que a da árvore e não pode
        // discordar dela.
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT caminho, tamanho FROM arquivos
                  WHERE volume_id = ?1 AND tipo <> 'pasta'",
            )
            .map_err(erro)?;
        let linhas = stmt
            .query_map([volume_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro)?;

        let mut bytes = 0u64;
        let mut quantos = 0u64;
        for (caminho, tamanho) in linhas {
            if pasta_de(&caminho.replace('/', "\\")).is_none() {
                bytes += tamanho;
                quantos += 1;
            }
        }
        Ok((bytes, quantos))
    }

    /// Todas as pastas de um disco, da mais rasa para a mais funda.
    ///
    /// É a matéria-prima da árvore: com os caminhos em ordem, montar a
    /// hierarquia na tela é uma passada só, sem consulta por pasta. Ordenado
    /// por caminho (e não por id), a pasta sempre vem antes das filhas, o que
    /// permite somar de baixo para cima em uma única varredura.
    pub fn pastas_do_disco(&self, volume_id: i64) -> Result<Vec<PastaNaArvore>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT caminho, profundidade, tamanho, arquivos, protegida
                   FROM pastas
                  WHERE volume_id = ?1
                  ORDER BY caminho ASC",
            )
            .map_err(erro)?;

        let resultado = stmt
            .query_map([volume_id], |r| {
                Ok(PastaNaArvore {
                    caminho: r.get(0)?,
                    profundidade: r.get(1)?,
                    bytes: r.get::<_, i64>(2)? as u64,
                    arquivos: r.get(3)?,
                    protegida: r.get::<_, i32>(4)? != 0,
                })
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro);
        resultado
    }

    /// Monta a árvore de pastas **a partir dos arquivos**, sem depender da
    /// tabela `pastas`.
    ///
    /// ## Por que isto existe
    ///
    /// A tabela `pastas` só é preenchida durante uma leitura. Quem leu o disco
    /// com uma versão antiga tem centenas de milhares de arquivos e **zero
    /// pastas** — e o `retrato C:` respondeu "0 pastas catalogadas" com o disco
    /// inteiro indexado.
    ///
    /// Pior: a mensagem na tela dizia "calculando a partir dos arquivos" e o
    /// cálculo não existia. A tela afirmava algo que o código não fazia.
    ///
    /// Aqui a linhagem de cada arquivo é derivada do caminho, e cada pasta
    /// aparece uma vez. Uma varredura de `arquivos` (0,3 s para 315 mil linhas)
    /// resolve o que a tabela não tem.
    ///
    /// A proteção é recalculada por caminho, e não lida do arquivo: uma pasta
    /// que hoje é cache pode ter sido gravada quando a regra ainda não existia.
    pub fn arvore_dos_arquivos(&self, volume_id: i64) -> Result<Vec<PastaNaArvore>> {
        use std::collections::HashMap;

        let mut stmt = self
            .conn()
            .prepare(
                "SELECT caminho, tamanho FROM arquivos
                  WHERE volume_id = ?1 AND tipo <> 'pasta'",
            )
            .map_err(erro)?;

        let linhas = stmt
            .query_map([volume_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro)?;
        drop(stmt);

        // caminho da pasta -> (bytes direto nela, quantos arquivos direto nela)
        let mut diretos: HashMap<String, (u64, i64)> = HashMap::new();

        for (caminho, tamanho) in linhas {
            let normalizado = caminho.replace('/', "\\");
            let Some(pasta) = pasta_de(&normalizado) else {
                continue; // arquivo solto na raiz do disco: não tem pasta
            };
            for ancestral in linhagem(&pasta) {
                // Ancestral entra na árvore exista ou não arquivo direto nele:
                // `C:\\Users` precisa aparecer mesmo que todo arquivo do perfil
                // esteja dois níveis abaixo.
                diretos.entry(ancestral).or_insert((0, 0));
            }
            let entrada = diretos.entry(pasta).or_insert((0, 0));
            entrada.0 += tamanho;
            entrada.1 += 1;
        }

        let mut saida: Vec<PastaNaArvore> = diretos
            .into_iter()
            .map(|(caminho, (bytes, arquivos))| PastaNaArvore {
                profundidade: profundidade_de(&caminho),
                protegida: !gl_platform::protected::verificar(Path::new(&caminho), None).e_livre(),
                caminho,
                bytes,
                arquivos,
            })
            .collect();

        // A montagem da árvore espera ordenação por caminho: a pasta antes das
        // filhas. Ordenar aqui evita que cada consumidor tenha de lembrar.
        saida.sort_by(|a, b| a.caminho.cmp(&b.caminho));
        Ok(saida)
    }

    /// Pastas calculadas agora, a partir dos arquivos já guardados.
    ///
    /// ## Por que existe, se `pastas` já tem a soma
    ///
    /// `pastas` só é preenchida **durante uma leitura** — quem leu o disco com
    /// uma versão anterior do Guilume tem 315 mil arquivos e zero pastas. A
    /// primeira execução de `guilume pastas C:` respondeu "nenhuma pasta
    /// guardada", o que é verdade e não ajuda em nada.
    ///
    /// Agrupar na hora custa uma varredura de `arquivos` (~0,3 s para 315 mil
    /// linhas). Para uma pergunta feita de vez em quando, é barato; a tabela
    /// `pastas` continua sendo o caminho rápido da interface.
    pub fn pastas_calculadas(&self, volume_id: i64) -> Result<Vec<PastaGrande>> {
        let mut stmt = self
            .conn()
            .prepare(
                "SELECT caminho, tamanho FROM arquivos
                  WHERE volume_id = ?1 AND protegido = 0",
            )
            .map_err(erro)?;

        let linhas = stmt
            .query_map([volume_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
            })
            .map_err(erro)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(erro)?;
        drop(stmt);

        let mut por_pasta: std::collections::HashMap<String, (u64, i64)> =
            std::collections::HashMap::new();

        for (caminho, tamanho) in linhas {
            let normalizado = caminho.replace('/', "\\");
            let Some(posicao) = normalizado.rfind('\\') else {
                continue;
            };
            let pasta = &normalizado[..posicao];
            if pasta.is_empty() || pasta.ends_with(':') {
                continue; // raiz do disco não é pasta
            }
            let entrada = por_pasta.entry(pasta.to_string()).or_insert((0, 0));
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

        lista.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.caminho.cmp(&b.caminho)));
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

/// Cria as pastas do lote (e os ancestrais delas) e devolve
/// `caminho da pasta → id`.
///
/// ## Por que a pasta-pai também entra
///
/// A árvore da Etapa 3 precisa das pastas que **só contêm subpastas** — por
/// exemplo `C:\Users` com 40 subpastas e nenhum arquivo solto. Se só as
/// pastas com arquivo direto fossem criadas, a árvore teria buracos e a soma
/// da árvore erraria para menos.
///
/// ## Por que a soma não acontece aqui
///
/// Quem soma é o gatilho da migração 002, na hora do `INSERT`/`UPDATE` do
/// arquivo. A primeira versão somava aqui, em Rust, e a simulação mostrou o
/// defeito: reler o disco somava tudo outra vez. Com gatilho, a regra é uma
/// só e vale para qualquer caminho que grave um arquivo.
fn garantir_pastas(
    tx: &rusqlite::Transaction<'_>,
    volume_id: i64,
    itens: &[ArquivoNovo],
) -> Result<std::collections::HashMap<String, i64>> {
    use std::collections::HashMap;

    let mut ids: HashMap<String, i64> = HashMap::new();
    let mut caminhos: Vec<String> = Vec::new();

    for item in itens {
        let Some(pasta) = pasta_de(&item.caminho) else {
            continue; // arquivo na raiz do disco: não tem pasta
        };
        for ancestral in linhagem(&pasta) {
            if ids.contains_key(&ancestral) {
                continue;
            }
            if !caminhos.contains(&ancestral) {
                caminhos.push(ancestral);
            }
        }
    }

    if caminhos.is_empty() {
        return Ok(ids);
    }

    {
        let mut criar = tx
            .prepare_cached(
                "INSERT OR IGNORE INTO pastas
                    (volume_id, pai_id, nome, caminho, profundidade, protegida)
                 VALUES (?1, NULL, ?2, ?3, ?4, ?5)",
            )
            .map_err(erro)?;

        for caminho in &caminhos {
            let nome = caminho.rsplit('\\').next().unwrap_or(caminho).to_string();
            // A proteção é decidida aqui, não na consulta: gravar o marcador
            // agora evita recalcular prefixo em cada listagem da interface.
            let protegida =
                !gl_platform::protected::verificar(Path::new(caminho), None).e_livre();
            criar
                .execute(params![
                    volume_id,
                    nome,
                    caminho,
                    profundidade_de(caminho),
                    protegida as i32
                ])
                .map_err(erro)?;
        }
    }

    {
        let mut achar = tx
            .prepare_cached(
                "SELECT id FROM pastas WHERE volume_id = ?1 AND caminho = ?2",
            )
            .map_err(erro)?;
        // Carimba a pasta como vista nesta leitura. É o que permite, no fim da
        // varredura, distinguir "esta pasta existe" de "esta pasta existia na
        // leitura passada" — e apagar só a segunda.
        let mut carimbar = tx
            .prepare_cached(
                "UPDATE pastas SET lido_em = strftime('%s','now') WHERE id = ?1",
            )
            .map_err(erro)?;

        for caminho in caminhos {
            let id: i64 = achar
                .query_row(params![volume_id, &caminho], |r| r.get(0))
                .map_err(erro)?;
            carimbar.execute([id]).map_err(erro)?;
            ids.insert(caminho, id);
        }
    }

    Ok(ids)
}

impl Db {
    /// O "agora" do banco, em segundos desde 1970.
    ///
    /// Usar esta função em vez de `SystemTime` do processo não é preciosismo:
    /// os carimbos `lido_em` são escritos por `strftime('%s','now')` **dentro
    /// do SQLite**, e a limpeza compara com este número. Se as duas fontes
    /// divergirem — fuso, NTP ajustando o relógio no meio de uma leitura de
    /// minutos, hora do Windows errada — a comparação falha e a limpeza apaga
    /// o que acabou de ser gravado.
    ///
    /// Uma fonte só torna a divergência impossível.
    pub fn agora_do_banco(&self) -> Result<i64> {
        // `conn()` (imutável): consulta não precisa de `&mut`. `conn_raw`
        // exigiria `&mut self` e obrigaria `ler_disco` a ter o banco mutável
        // só para ler um relógio.
        // `CAST(... AS INTEGER)` não é enfeite: `strftime('%s','now')`
        // devolve **TEXTO** (o modificador `%s` produz uma string, como todos
        // os de `strftime`). Sem o cast, `r.get::<_, i64>(0)` falha com
        //
        //   Invalid column type Text at index: 0,
        //   name: strftime('%s','now')
        //
        // — exatamente o que aconteceu na primeira leitura do disco B:.
        //
        // E não havia teste: a função foi escrita, usada como primeira linha
        // de `ler_disco`, e nunca exercitada. A falha esperou a primeira
        // leitura de verdade para aparecer.
        self.conn()
            .query_row("SELECT CAST(strftime('%s','now') AS INTEGER)", [], |r| {
                r.get::<_, i64>(0)
            })
            .map_err(erro)
    }

    /// Apaga o que a leitura passada viu e esta não viu.
    ///
    /// Chamado no fim de uma leitura completa. Sem isso, arquivo apagado do
    /// disco continua na tabela para sempre — e como todas as somas leem a
    /// tabela, ele continua **ocupando espaço na conta**. Apagar 5 GB e reler
    /// o disco não devolvia os 5 GB ao número.
    ///
    /// Uma leitura interrompida no meio não pode chamar isto: o que faltou
    /// apareceria como apagado. Quem decide é o `ler`, que só chega ao fim
    /// quando a varredura terminou.
    ///
    /// `lido_em` é gravado pela própria leitura (`strftime('%s','now')`). Tudo
    /// que ficou com carimbo anterior ao início da varredura é resto das
    /// anteriores.
    pub fn apagar_nao_vistos(&mut self, volume_id: i64, desde: i64) -> Result<(u64, u64)> {
        let tx = self.conn_raw().transaction().map_err(erro)?;

        // Arquivos primeiro: o gatilho `arquivos_saem_da_pasta` desconta o
        // tamanho da pasta, então a soma em `pastas` já está certa quando a
        // pasta for apagada.
        let arquivos = tx
            .execute(
                "DELETE FROM arquivos
                  WHERE volume_id = ?1 AND (lido_em IS NULL OR lido_em < ?2)",
                params![volume_id, desde],
            )
            .map_err(erro)?;

        let pastas = tx
            .execute(
                "DELETE FROM pastas
                  WHERE volume_id = ?1 AND (lido_em IS NULL OR lido_em < ?2)",
                params![volume_id, desde],
            )
            .map_err(erro)?;

        tx.commit().map_err(erro)?;
        Ok((arquivos as u64, pastas as u64))
    }
}

/// Caminho da pasta onde o arquivo está (`C:\a\b.txt` → `C:\a`).
///
/// Devolve `None` para o que está na raiz (`C:\b.txt`), porque a raiz não é
/// uma pasta da árvore — é o disco.
fn pasta_de(caminho: &str) -> Option<String> {
    let normalizado = caminho.replace('/', "\\");
    let pasta = normalizado.rfind('\\').map(|i| &normalizado[..i])?;
    if pasta.is_empty() || pasta.ends_with(':') {
        None
    } else {
        Some(pasta.to_string())
    }
}

/// A pasta e todas as pastas acima dela, da mais rasa para a mais funda.
fn linhagem(pasta: &str) -> Vec<String> {
    let mut saida = Vec::new();
    let mut atual = pasta;
    loop {
        saida.push(atual.to_string());
        match atual.rfind('\\') {
            Some(i) if i > 2 => atual = &atual[..i],
            _ => break,
        }
    }
    saida.reverse();
    saida
}

/// `C:\a\b` → 2 (a raiz do disco é profundidade 0).
fn profundidade_de(pasta: &str) -> i64 {
    pasta.matches('\\').count() as i64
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

    #[test]
    fn arvore_dos_arquivos_deriva_pastas_quando_a_tabela_esta_vazia() {
        // O caso real: banco com 315 mil arquivos e ZERO pastas (leitura feita
        // por versão antiga). Antes, `retrato C:` respondia "0 pastas
        // catalogadas" e a tela não mostrava nada.
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(
            v,
            &[
                item("grande.zip", 700_000, r"Meu Drive\FACUL"),
                item("filme.mp4", 80_000, r"Downloads"),
                item("nota.pdf", 1_000, r"Documents"),
            ],
        )
        .unwrap();

        // `gravar_itens` preenche `pastas` pelos gatilhos — mas quem leu o
        // disco numa versão antiga não tem nada lá. O teste apaga a tabela de
        // propósito, para exercitar exatamente o caso que o comando enfrentou.
        db.conn_raw().execute("DELETE FROM pastas", []).unwrap();
        assert!(db.pastas_do_disco(v).unwrap().is_empty(), "precisa estar vazio");

        let arvore = db.arvore_dos_arquivos(v).unwrap();

        let caminhos: Vec<&str> = arvore.iter().map(|p| p.caminho.as_str()).collect();
        assert!(
            caminhos.contains(&r"C:\Users\Ana\Meu Drive\FACUL"),
            "faltou a pasta: {caminhos:?}"
        );
        // Ancestral sem arquivo direto também precisa existir, senão a árvore
        // não tem onde pendurar a pasta filha.
        assert!(
            caminhos.contains(&r"C:\Users\Ana\Meu Drive"),
            "faltou o ancestral: {caminhos:?}"
        );
        assert!(caminhos.contains(&r"C:\Users"), "faltou C:\\Users: {caminhos:?}");

        // Bytes são só os arquivos DIRETOS na pasta (a soma da árvore é outra).
        let facul = arvore
            .iter()
            .find(|p| p.caminho.ends_with("FACUL"))
            .expect("FACUL");
        assert_eq!((facul.bytes, facul.arquivos), (700_000, 1));

        // A raiz do disco não é pasta e não pode aparecer.
        assert!(!caminhos.contains(&"C:"), "a raiz virou pasta: {caminhos:?}");
    }

    #[test]
    fn arquivo_nao_e_contado_duas_vezes_entre_pasta_e_raiz() {
        // O bug que fez o total virar 63,3 GB num disco de 239 GB.
        //
        // Sequência real: o banco foi gravado quando a tabela `pastas` estava
        // vazia, então `pasta_id` é NULL em todos os arquivos. A árvore derivada
        // punha os arquivos dentro de pastas pelo caminho, e
        // `bytes_soltos_na_raiz` — que olhava `pasta_id IS NULL` — dizia que os
        // mesmos arquivos estavam soltos na raiz. Somados: cada byte duas vezes.
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[
                item("grande.zip", 700_000, r"Meu Drive\FACUL"),
                item("filme.mp4", 80_000, r"Downloads"),
            ],
        )
        .unwrap();

        // Simula o banco antigo: `pastas` vazia e `pasta_id` NULL em tudo.
        {
            let conn = db.conn_raw();
            conn.execute("DELETE FROM pastas", []).unwrap();
            conn.execute("UPDATE arquivos SET pasta_id = NULL", []).unwrap();
        }

        let arvore = db.arvore_dos_arquivos(v).unwrap();
        let (soltos, quantos_soltos) = db.bytes_soltos_na_raiz(v).unwrap();

        let soma_pastas: u64 = arvore.iter().map(|p| p.bytes).sum();
        let total_na_arvore = soma_pastas + soltos;
        let soma_dos_arquivos = 700_000 + 80_000;

        assert_eq!(
            quantos_soltos, 0,
            "nenhum destes arquivos está na raiz do disco"
        );
        assert_eq!(
            total_na_arvore, soma_dos_arquivos,
            "cada byte tem de ser contado uma vez só: pastas {soma_pastas} + soltos {soltos}"
        );
    }

    #[test]
    fn arquivo_solto_na_raiz_entra_na_conta() {
        // O outro lado: `C:\setup.exe` não tem pasta e precisa aparecer, senão
        // o total da árvore fica menor que o disco.
        let (mut db, v) = banco_com_disco();
        let solto = ArquivoNovo {
            caminho: r"C:\setup.exe".into(),
            nome: "setup.exe".into(),
            kind: EntryKind::Programa,
            tamanho: 7_500_000,
            modificado_em: 1_700_000_000,
            aberto_em: None,
        };
        gravar(&mut db, v, &[solto, item("nota.pdf", 1_000, "Documents")])
            .unwrap();

        let (soltos, quantos) = db.bytes_soltos_na_raiz(v).unwrap();
        assert_eq!((soltos, quantos), (7_500_000, 1), "só o setup.exe está solto");
    }

    #[test]
    fn reler_o_disco_conserta_pasta_id_nulo() {
        // Quem leu o disco com a tabela `pastas` vazia ficou com `pasta_id` NULL
        // em tudo. O `ON CONFLICT DO UPDATE` não atualizava a coluna, então
        // reler o disco NUNCA consertava — o defeito era permanente.
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("nota.pdf", 1_000, "Documents")])
            .unwrap();
        db.conn_raw()
            .execute("UPDATE arquivos SET pasta_id = NULL", [])
            .unwrap();

        let nulos: i64 = {
            let conn = db.conn_raw();
            conn.query_row(
                "SELECT COUNT(*) FROM arquivos WHERE pasta_id IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(nulos, 1, "cenário montado: um arquivo sem pasta");

        // Reler o mesmo disco, com a mesma regra de agora.
        db.gravar_itens(v, &[item("nota.pdf", 1_000, "Documents")])
            .unwrap();

        let ainda_nulos: i64 = {
            let conn = db.conn_raw();
            conn.query_row(
                "SELECT COUNT(*) FROM arquivos WHERE pasta_id IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(ainda_nulos, 0, "a releitura tem de reconectar o arquivo à pasta");
    }

    #[test]
    fn arquivo_apagado_do_disco_para_de_contar_depois_da_releitura() {
        // O bug: quem sumiu do disco não era apagado da tabela, e todas as
        // somas leem a tabela. Apagar 5 GB e reler o disco não devolvia os
        // 5 GB ao número — o arquivo continuava contando para sempre.
        //
        // Reproduzido com SQLite real antes da correção: um disco com 200
        // bytes de verdade somava 5.200.
        let (mut db, v) = banco_com_disco();

        db.gravar_itens(
            v,
            &[
                item("a.bin", 100, "Documents"),
                item("grande.bin", 5_000, "Documents"),
                item("b.bin", 100, "Documents"),
            ],
        )
        .unwrap();

        // A leitura 1 foi ontem. Envelhecer o carimbo é o que torna o cenário
        // real: sem isso, tudo teria o mesmo segundo e não haveria "antigo".
        db.conn_raw()
            .execute("UPDATE arquivos SET lido_em = strftime('%s','now') - 86400", [])
            .unwrap();
        db.conn_raw()
            .execute("UPDATE pastas SET lido_em = strftime('%s','now') - 86400", [])
            .unwrap();

        let total_antes: i64 = db
            .conn_raw()
            .query_row("SELECT SUM(tamanho) FROM arquivos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total_antes, 5_200);

        // A pessoa apaga `grande.bin` e relê o disco agora.
        let comecou_em: i64 = db
            .conn_raw()
            .query_row("SELECT strftime('%s','now') - 60", [], |r| r.get(0))
            .unwrap();

        db.gravar_itens(
            v,
            &[item("a.bin", 100, "Documents"), item("b.bin", 100, "Documents")],
        )
        .unwrap();

        let (arquivos, _pastas) = db.apagar_nao_vistos(v, comecou_em).unwrap();
        assert_eq!(arquivos, 1, "só o arquivo apagado devia sair");

        let total_depois: i64 = db
            .conn_raw()
            .query_row("SELECT SUM(tamanho) FROM arquivos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total_depois, 200, "os 5 GB apagados continuaram contando");
    }

    #[test]
    fn limpeza_nao_apaga_pasta_que_ainda_tem_arquivo() {
        // Cuidado oposto: apagar a pasta errada derrubaria a soma dela. A
        // pasta visitada nesta leitura tem de sobreviver.
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("nota.pdf", 1_000, "Documents")])
            .unwrap();

        // Nenhuma linha é anterior à leitura que acabou de gravar tudo.
        let agora: i64 = db
            .conn_raw()
            .query_row("SELECT strftime('%s','now') - 10", [], |r| r.get(0))
            .unwrap();
        let (arquivos, pastas) = db.apagar_nao_vistos(v, agora).unwrap();

        assert_eq!(arquivos, 0);
        assert_eq!(pastas, 0);

        let total: i64 = db
            .conn_raw()
            .query_row("SELECT SUM(tamanho) FROM arquivos", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 1_000, "a limpeza levou o que era atual");
    }

    #[test]
    fn arvore_dos_arquivos_vem_ordenada_por_caminho() {
        // A montagem da árvore depende disto: a pasta antes das filhas. Sem a
        // ordem, a filha cai na raiz — o bug do §23, mas pelo outro lado.
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("a.txt", 10, r"Zulu"), item("b.txt", 10, r"Alfa")])
            .unwrap();

        let arvore = db.arvore_dos_arquivos(v).unwrap();
        let caminhos: Vec<&str> = arvore.iter().map(|p| p.caminho.as_str()).collect();
        let mut ordenado = caminhos.clone();
        ordenado.sort();
        assert_eq!(caminhos, ordenado, "precisa vir ordenada por caminho");
    }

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

    /// O perfil que os testes fingem ser: `C:\Users\Ana`.
    ///
    /// Sem isto, `verificar(caminho, None)` cai em `pasta_do_usuario()`, que
    /// numa máquina real é `C:\Users\<conta de quem roda>`. Os testes gravam
    /// `C:\Users\Ana\...` e a regra de "outra conta" marcava tudo como
    /// protegido — a lista de `maiores` voltava vazia e o teste falhava por
    /// `index out of bounds`, num lugar que não tinha nada a ver com o
    /// defeito.
    fn perfil_de_teste() -> std::path::PathBuf {
        std::path::PathBuf::from(r"C:\Users\Ana")
    }

    /// Grava com o perfil de teste: `C:\Users\Ana` é a conta do dono.
    ///
    /// Devolve o `Result` em vez de dar `unwrap` aqui dentro: quem chama já
    /// escrevia `.unwrap()`, e engolir o erro no meio esconderia qual teste
    /// falhou. Erro de gravação aparece na linha do teste, não no helper.
    fn gravar(db: &mut Db, v: i64, itens: &[ArquivoNovo]) -> Result<()> {
        db.gravar_itens_para(v, itens, Some(&perfil_de_teste()))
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
    fn perfil_explicito_decide_de_quem_e_a_conta() {
        // O defeito que derrubou quatro testes de uma vez:
        //
        // `gravar_itens` chamava `verificar(caminho, None)`, e sem perfil
        // explícito a regra de "outra conta do computador" usa
        // `pasta_do_usuario()` — a conta de **quem roda**. Numa máquina
        // Windows de verdade isso é `C:\Users\<pessoa>`, então todo
        // `C:\Users\Ana\...` dos testes virava protegido e as consultas de
        // `maiores` voltavam vazias (`index out of bounds: the len is 0`).
        //
        // Passava em Linux porque lá `USERPROFILE` não existe, a regra não se
        // aplica, e o teste fica verde por acidente. O pior tipo de teste:
        // verde na máquina de quem escreveu, vermelho na de quem usa.
        let (mut db, v) = banco_com_disco();

        // `C:\Users\Ana` como dono: os arquivos dela são livres.
        db.gravar_itens_para(
            v,
            &[item("meu.pdf", 1_000, "Doc")],
            Some(Path::new(r"C:\Users\Ana")),
        )
        .unwrap();
        assert_eq!(
            db.maiores(v, None, 0, 10, false).unwrap().len(),
            1,
            "arquivo da conta do dono não pode ser barrado"
        );

        // A mesma gravação dizendo que o dono é outro: agora é conta alheia.
        let (mut db2, v2) = banco_com_disco();
        db2.gravar_itens_para(
            v2,
            &[item("meu.pdf", 1_000, "Doc")],
            Some(Path::new(r"C:\Users\OutraPessoa")),
        )
        .unwrap();
        assert!(
            db2.maiores(v2, None, 0, 10, false).unwrap().is_empty(),
            "conta de outra pessoa tem de ficar fora"
        );
    }

    #[test]
    fn agora_do_banco_devolve_inteiro_de_verdade() {
        // Esta função não tinha teste. Foi escrita, virou a primeira linha de
        // `ler_disco`, e a falha esperou a primeira leitura real:
        //
        //   Invalid column type Text at index: 0, name: strftime('%s','now')
        //
        // `strftime('%s', …)` devolve TEXTO. `r.get::<_, i64>(0)` não converte
        // sozinho e falha. O `CAST(... AS INTEGER)` é o que conserta.
        //
        // O teste não confere só "deu certo": confere que o valor é plausível
        // e que é inteiro, porque a função existe justamente para alimentar
        // uma comparação `<` de inteiros.
        let db = Db::em_memoria().unwrap();

        let agora = db.agora_do_banco().expect("agora_do_banco falhou");

        // Depois de 2020 (1.577.836.800) e antes de 2100: um segundo de 1970
        // seria sinal de conversão errada, não de sucesso.
        assert!(
            agora > 1_577_836_800 && agora < 4_102_444_800,
            "valor implausível para um timestamp: {agora}"
        );

        // Chamar duas vezes não pode regredir (o relógio é do banco, mas um
        // cast mal feito poderia devolver lixo a cada chamada).
        let de_novo = db.agora_do_banco().unwrap();
        assert!(de_novo >= agora, "{agora} -> {de_novo}: o tempo andou para trás");
    }

    #[test]
    fn agora_do_banco_bate_com_o_carimbo_que_a_propria_leitura_grava() {
        // A razão de existir da função: o número dela é comparado com o
        // `lido_em` que o SQLite grava. Se as duas expressões discordarem em
        // tipo ou em escala, a limpeza apaga o que acabou de ser gravado.
        //
        // Aqui a comparação é feita em SQL, com o mesmo `strftime` que a
        // gravação usa — que é exatamente o confronto real.
        let db = Db::em_memoria().unwrap();
        let agora = db.agora_do_banco().unwrap();

        let carimbo: i64 = db
            .conn()
            .query_row("SELECT CAST(strftime('%s','now') AS INTEGER)", [], |r| {
                r.get(0)
            })
            .unwrap();

        assert!(
            (carimbo - agora).abs() <= 2,
            "a função e a expressão de gravação divergem: {agora} vs {carimbo}"
        );
    }

    #[test]
    fn maiores_vem_em_ordem_decrescente() {
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[
                item("pequeno.txt", 10, "A"),
                item("grande.mkv", 5_000, "A"),
                item("medio.pdf", 500, "B"),
            ],
        )
        .unwrap();

        let lista = db.maiores(v, None, 0, 10, false).unwrap();
        assert_eq!(lista[0].nome, "grande.mkv");
        assert_eq!(lista[1].nome, "medio.pdf");
        assert_eq!(lista[2].nome, "pequeno.txt");
    }

    #[test]
    fn maiores_respeitam_tamanho_minimo_e_limite() {
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[
                item("a.txt", 10, "A"),
                item("b.txt", 1_000, "A"),
                item("c.txt", 2_000, "A"),
            ],
        )
        .unwrap();

        let acima = db.maiores(v, None, 500, 10, false).unwrap();
        assert_eq!(acima.len(), 2);

        let dois = db.maiores(v, None, 0, 2, false).unwrap();
        assert_eq!(dois.len(), 2);
    }

    #[test]
    fn maiores_por_pasta_usam_prefixo() {
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[
                item("foto.jpg", 900, r"Fotos\2024"),
                item("video.mp4", 5_000, r"Fotos\2024"),
                item("nota.pdf", 700, "Documentos"),
            ],
        )
        .unwrap();

        let lista = db.maiores(v, Some(r"C:\Users\Ana\Fotos"), 0, 10, false).unwrap();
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
        gravar(
            &mut db,
            v,
            &[
                item("a.bin", 1_000, r"Videos"),
                item("b.bin", 2_000, r"Videos"),
                item("c.bin", 500, r"Documentos"),
            ],
        )
        .unwrap();

        let pastas = db.pastas_que_mais_ocupam(v, 10, true).unwrap();
        assert_eq!(pastas.len(), 2, "Videos e Documentos");
        assert_eq!(pastas[0].bytes, 3_000);
        assert_eq!(pastas[0].arquivos, 2);
        assert!(pastas[0].caminho.ends_with("Videos"), "pasta: {}", pastas[0].caminho);
    }

    #[test]
    fn arquivo_de_pasta_protegida_fica_fora_dos_maiores() {
        let (mut db, v) = banco_com_disco();
        // O arquivo de paginação do Windows: real, enorme e não é da pessoa.
        let paginacao = ArquivoNovo {
            caminho: r"C:\pagefile.sys".into(),
            nome: "pagefile.sys".into(),
            kind: EntryKind::Outro,
            tamanho: 6_300_000_000,
            modificado_em: 1_700_000_000,
            aberto_em: None,
        };

        gravar(
            &mut db,
            v,
            &[item("meu-video.mp4", 700_000_000, "Videos"), paginacao],
        )
        .unwrap();

        let da_pessoa = db.maiores(v, None, 0, 10, false).unwrap();
        assert_eq!(da_pessoa.len(), 1, "pagefile.sys não deve aparecer");
        assert_eq!(da_pessoa[0].nome, "meu-video.mp4");

        // Quem pedir a lista completa (Configurações) vê tudo.
        let tudo = db.maiores(v, None, 0, 10, true).unwrap();
        assert_eq!(tudo.len(), 2);
        assert_eq!(tudo[0].nome, "pagefile.sys");
    }

    #[test]
    fn pasta_sem_arquivo_direto_continua_na_arvore() {
        // A árvore precisa das pastas que só contêm subpastas; senão o
        // caminho até um arquivo fundo fica com buracos.
        let (mut db, v) = banco_com_disco();
        db.gravar_itens(v, &[item("fundo.txt", 10, r"A\B\C")])
            .unwrap();

        let arvore = db.pastas_do_disco(v).unwrap();
        let caminhos: Vec<&str> = arvore.iter().map(|p| p.caminho.as_str()).collect();

        assert!(caminhos.iter().any(|c| c.ends_with(r"\A")), "{caminhos:?}");
        assert!(caminhos.iter().any(|c| c.ends_with(r"\A\B")), "{caminhos:?}");
        assert!(caminhos.iter().any(|c| c.ends_with(r"\A\B\C")), "{caminhos:?}");

        // Só a pasta do arquivo soma bytes; as de cima somam depois (árvore).
        let c = arvore
            .iter()
            .find(|p| p.caminho.ends_with(r"A\B\C"))
            .unwrap();
        assert_eq!(c.bytes, 10);
        assert_eq!(c.arquivos, 1);
        assert_eq!(c.profundidade, 5, r"C:\Users\Ana\A\B\C");

        let a = arvore.iter().find(|p| p.caminho.ends_with(r"\A")).unwrap();
        assert_eq!(a.bytes, 0, "pasta que só tem subpasta não soma direto");

        // Ordem por caminho: a pasta sempre vem antes das filhas — é o que
        // permite somar a árvore numa passada só.
        let pos_a = arvore.iter().position(|p| p.caminho.ends_with(r"\A")).unwrap();
        let pos_c = arvore
            .iter()
            .position(|p| p.caminho.ends_with(r"A\B\C"))
            .unwrap();
        assert!(pos_a < pos_c);
    }

    #[test]
    fn soma_da_pasta_sobrevive_a_regravacao() {
        // A leitura é refeita várias vezes; o tamanho da pasta não pode
        // inflar a cada leitura.
        let (mut db, v) = banco_com_disco();
        gravar(&mut db, v, &[item("a.bin", 1_000, "Videos")]).unwrap();
        gravar(&mut db, v, &[item("a.bin", 1_000, "Videos")]).unwrap();
        gravar(&mut db, v, &[item("a.bin", 1_000, "Videos")]).unwrap();

        let pastas = db.pastas_que_mais_ocupam(v, 10, true).unwrap();
        let videos = pastas.iter().find(|p| p.caminho.ends_with("Videos")).unwrap();
        assert_eq!(videos.bytes, 1_000, "três leituras, um arquivo de 1 KB");
        assert_eq!(videos.arquivos, 1);
    }

    #[test]
    fn arquivo_na_raiz_do_disco_nao_cria_pasta() {
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[ArquivoNovo {
                caminho: r"C:\solto.txt".into(),
                nome: "solto.txt".into(),
                kind: EntryKind::Documento,
                tamanho: 5,
                modificado_em: 0,
                aberto_em: None,
            }],
        )
        .unwrap();

        assert_eq!(db.contar_arquivos(v).unwrap(), 1);
        assert!(
            db.pastas_que_mais_ocupam(v, 10, true).unwrap().is_empty(),
            "a raiz do disco não é pasta"
        );
    }

    #[test]
    fn soma_da_pasta_bate_com_a_soma_dos_arquivos() {
        // Guarda-corpo contra descompasso entre o gatilho e o que está em
        // `arquivos`: se um caminho de gravação novo esquecer o `pasta_id`, a
        // soma da pasta fica menor que a dos arquivos e este teste acusa.
        let (mut db, v) = banco_com_disco();
        gravar(
            &mut db,
            v,
            &[
                item("a.bin", 1_000, r"Videos\2024"),
                item("b.bin", 2_000, r"Videos\2024"),
                item("c.bin", 500, "Documentos"),
            ],
        )
        .unwrap();
        // Uma releitura, que é o caso normal: o Guilume lê o disco toda vez
        // que abre.
        gravar(
            &mut db,
            v,
            &[
                item("a.bin", 1_000, r"Videos\2024"),
                item("b.bin", 2_000, r"Videos\2024"),
                item("c.bin", 500, "Documentos"),
            ],
        )
        .unwrap();

        let soma_arquivos = db.tamanho_total(v).unwrap();
        let soma_pastas: u64 = db
            .pastas_que_mais_ocupam(v, 100, true)
            .unwrap()
            .iter()
            .map(|p| p.bytes)
            .sum();
        assert_eq!(
            soma_pastas, soma_arquivos,
            "pastas e arquivos têm de somar o mesmo"
        );

        let videos = db
            .pastas_que_mais_ocupam(v, 100, true)
            .unwrap()
            .into_iter()
            .find(|p| p.caminho.ends_with(r"Videos\2024"))
            .unwrap();
        assert_eq!((videos.bytes, videos.arquivos), (3_000, 2));
    }

    #[test]
    fn pasta_de_caminho_ignora_barra_ao_contrario() {
        assert_eq!(pasta_de(r"C:\a\b.txt").as_deref(), Some(r"C:\a"));
        assert_eq!(pasta_de("C:/a/b.txt").as_deref(), Some(r"C:\a"));
        assert_eq!(pasta_de(r"C:\solto.txt"), None);
    }
}
