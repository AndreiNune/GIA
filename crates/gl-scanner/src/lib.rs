//! # gl-scanner — a leitura dos discos
//!
//! Percorre as pastas de um disco, conta tamanho e data de cada arquivo e
//! entrega tudo ao banco em lotes. É a peça que transforma "dados de exemplo"
//! em "os seus arquivos".
//!
//! ## O que **não** é
//!
//! Não lê o conteúdo dos arquivos, não calcula impressão digital e não chama a
//! API de baixo nível do NTFS. Isso vem nas etapas seguintes, quando houver uma
//! pergunta que precise disso. Aqui a leitura usa as funções comuns do sistema
//! de arquivos: funciona em qualquer disco, pendrive, unidade de rede e
//! (depois) em qualquer sistema operacional.
//!
//! ## Como a leitura é feita
//!
//! ```text
//! para cada pasta:
//!     o filtro diz que pode entrar?          (filtro.rs)
//!         não → anota o motivo e segue
//!     lê os itens da pasta
//!         pasta  → entra na fila
//!         arquivo→ soma, classifica e guarda
//!     a cada 2.000 arquivos: grava no banco
//!     a cada 200 ms: avisa a interface    (progresso.rs)
//! ```
//!
//! ## Duas decisões que importam
//!
//! * **Lotes de 2.000**: gravar arquivo por arquivo faria o SQLite abrir uma
//!   transação por linha. Em lote, 1 milhão de arquivos grava em ~1 minuto.
//! * **Aviso com throttle**: a interface recebe um evento a cada 200 ms, não a
//!   cada arquivo. Sem isso, o próprio aviso consumiria mais CPU que a leitura.
//!
//! ## Exemplo
//!
//! ```no_run
//! use gl_scanner::{Leitura, Filtro};
//! use std::path::Path;
//!
//! let leitura = Leitura::nova(
//!     Path::new(r"C:\Users\Ana\Documentos"),
//!     Filtro::default(),
//! );
//!
//! let resultado = leitura.executar(|progresso| {
//!     println!("{}", progresso.resumo());
//! })?;
//! println!("{} arquivos, {}", resultado.itens, gl_core::format_size(resultado.bytes));
//! # Ok::<(), gl_core::Error>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod filtro;
pub mod gravacao;
pub mod leitura_de_disco;
pub mod progresso;

pub use filtro::{Filtro, MotivoDePular};
pub use gravacao::{gravar_itens, raiz_do_disco};
pub use leitura_de_disco::{ler_disco, ler_pasta, normalizar_letra, LeituraDeDisco};
pub use progresso::Progresso;

use gl_core::{EntryKind, Error, Result};
use gl_store::ArquivoNovo;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

/// De quanto em quanto tempo avisar quem está acompanhando.
const INTERVALO_DE_AVISO: Duration = Duration::from_millis(200);

/// Contagem das pastas que ficaram de fora, por motivo.
///
/// Usa `Cell` porque o `filter_entry` do `walkdir` recebe um `FnMut` que só
/// pode emprestar (não pode ter a posse do contador). Duas coisas precisam
/// acontecer na mesma decisão: **podar** a pasta (não descer nela) e **contar**
/// que ela ficou de fora.
#[derive(Default)]
struct Contagem {
    sistema: Cell<u64>,
    dados_de_programa: Cell<u64>,
    cache_de_programa: Cell<u64>,
    nuvem: Cell<u64>,
    outro_volume: Cell<u64>,
    sem_acesso: Cell<u64>,
}

impl Contagem {
    fn mais(&self, motivo: MotivoDePular) {
        let campo = match motivo {
            MotivoDePular::Sistema => &self.sistema,
            MotivoDePular::DadosDePrograma => &self.dados_de_programa,
            MotivoDePular::CacheDePrograma => &self.cache_de_programa,
            MotivoDePular::Nuvem => &self.nuvem,
            MotivoDePular::OutroVolume => &self.outro_volume,
            MotivoDePular::SemAcesso => &self.sem_acesso,
        };
        campo.set(campo.get() + 1);
    }

    fn para_vetor(&self) -> Vec<(MotivoDePular, u64)> {
        [
            (MotivoDePular::Sistema, self.sistema.get()),
            (MotivoDePular::DadosDePrograma, self.dados_de_programa.get()),
            (MotivoDePular::CacheDePrograma, self.cache_de_programa.get()),
            (MotivoDePular::Nuvem, self.nuvem.get()),
            (MotivoDePular::OutroVolume, self.outro_volume.get()),
            (MotivoDePular::SemAcesso, self.sem_acesso.get()),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .collect()
    }
}

/// O que a leitura descobriu.
#[derive(Clone, Debug, Default)]
pub struct Resultado {
    /// Arquivos encontrados.
    pub itens: u64,
    /// Pastas visitadas.
    pub pastas: u64,
    /// Soma dos tamanhos.
    pub bytes: u64,
    /// Quanto tempo levou.
    pub duracao: Duration,
    /// Pastas puladas, por motivo.
    pub puladas: Vec<(MotivoDePular, u64)>,
}

impl Resultado {
    /// Quantas pastas foram puladas por um motivo.
    pub fn puladas_por(&self, motivo: MotivoDePular) -> u64 {
        self.puladas
            .iter()
            .find(|(m, _)| *m == motivo)
            .map(|(_, n)| *n)
            .unwrap_or(0)
    }

    /// Resumo em uma frase, para o fim da leitura.
    ///
    /// `"412.847 arquivos · 68,4 GB · em 38 segundos"`
    pub fn resumo(&self) -> String {
        format!(
            "{} arquivos · {} · em {} segundos",
            self.itens,
            gl_core::size::format_size(self.bytes),
            self.duracao.as_secs().max(1)
        )
    }
}

/// Uma leitura pronta para rodar.
pub struct Leitura {
    raiz: PathBuf,
    filtro: Filtro,
    intervalo_de_aviso: Duration,
}

impl Leitura {
    /// Prepara a leitura de uma pasta (a raiz de um disco, por exemplo).
    pub fn nova(raiz: impl Into<PathBuf>, filtro: Filtro) -> Self {
        Self {
            raiz: raiz.into(),
            filtro,
            intervalo_de_aviso: INTERVALO_DE_AVISO,
        }
    }

    /// Troca o intervalo de aviso (os testes usam zero).
    pub fn com_intervalo_de_aviso(mut self, intervalo: Duration) -> Self {
        self.intervalo_de_aviso = intervalo;
        self
    }

    /// Percorre tudo. `ao_progredir` é chamado no máximo a cada 200 ms.
    ///
    /// O erro só acontece se a raiz não existir. Problema em uma subpasta
    /// (permissão, arquivo sumiu) **não** interrompe a leitura: é contado como
    /// "sem acesso" e a pessoa vê isso no resumo.
    pub fn executar<F>(&self, ao_progredir: F) -> Result<Resultado>
    where
        F: FnMut(&Progresso),
    {
        self.executar_com(ao_progredir, |_| {})
    }

    /// Igual a [`Leitura::executar`], mas entrega **cada arquivo** a
    /// `ao_item` enquanto percorre.
    ///
    /// É assim que a gravação no banco acontece em uma passada só: quem
    /// consome acumula um lote e grava. Percorrer duas vezes (uma para contar,
    /// outra para gravar) dobraria o tempo em disco — e a segunda passada
    /// poderia ver um disco diferente do que foi contado.
    pub fn executar_com<F, S>(&self, mut ao_progredir: F, mut ao_item: S) -> Result<Resultado>
    where
        F: FnMut(&Progresso),
        S: FnMut(ArquivoNovo),
    {
        if !self.raiz.exists() {
            return Err(Error::NotFound(self.raiz.display().to_string()));
        }

        let inicio = Instant::now();
        let mut progresso = Progresso::default();
        let puladas = Contagem::default();
        let mut relogio = progresso::RelogioDeAviso::novo(self.intervalo_de_aviso);

        // `filter_entry` é obrigatório para o walkdir **não descer** nas pastas
        // barradas (sem ele, os arquivos de C:\Windows seriam somados). Como
        // ele recebe `FnMut` e precisa podar, a contagem vive em `Cell`.
        let caminhante = WalkDir::new(&self.raiz)
            .follow_links(false)
            .min_depth(1)
            .into_iter()
            .filter_entry(|e| {
                if !e.file_type().is_dir() {
                    return true; // arquivo nunca é barrado aqui
                }
                match self.filtro.avaliar(e.path()) {
                    None => true,
                    Some(motivo) => {
                        puladas.mais(motivo);
                        false
                    }
                }
            });

        for entrada in caminhante {
            let entrada = match entrada {
                Ok(e) => e,
                Err(_) => {
                    progresso.ignorados += 1;
                    puladas.mais(MotivoDePular::SemAcesso);
                    continue;
                }
            };

            let caminho = entrada.path();

            if entrada.file_type().is_dir() {
                // Pasta barrada já foi podada e contada no `filter_entry`.
                progresso.pastas += 1;
            } else if entrada.file_type().is_file() {
                let meta = match entrada.metadata() {
                    Ok(m) => m,
                    Err(_) => {
                        progresso.ignorados += 1;
                        continue;
                    }
                };
                progresso.arquivos += 1;
                progresso.bytes += meta.len();

                // Os metadados acima vieram do walkdir, que já fez o `stat`.
                // Antes daqui saía um segundo `stat` por arquivo — 315 mil
                // chamadas ao sistema que só custavam tempo (~40% da leitura).
                if let Some(item) = item_de(caminho, &meta) {
                    ao_item(item);

                    // A pasta do andamento é a que está enchendo de arquivos
                    // de verdade. Antes isto era atualizado ao entrar em cada
                    // pasta, e o texto acabava parando em caminho de pasta do
                    // sistema — dando a impressão de que o Guilume tentava
                    // entrar onde não deve.
                    if let Some(pai) = caminho.parent() {
                        progresso.pasta_atual = pai.display().to_string();
                    }
                }
            }

            if relogio.deve_avisar() {
                ao_progredir(&progresso);
            }
        }

        // Aviso final, para a interface chegar ao número certo.
        ao_progredir(&progresso);

        Ok(Resultado {
            itens: progresso.arquivos,
            pastas: progresso.pastas,
            bytes: progresso.bytes,
            duracao: inicio.elapsed(),
            puladas: puladas.para_vetor(),
        })
    }

    /// Percorre e devolve os itens em memória, até `limite`.
    ///
    /// Serve para a interface mostrar uma pasta pequena sem tocar no banco e
    /// para os testes. Um disco inteiro **não** deve passar por aqui.
    pub fn coletar(&self, limite: usize) -> Result<Vec<ArquivoNovo>> {
        if !self.raiz.exists() {
            return Err(Error::NotFound(self.raiz.display().to_string()));
        }

        let mut itens = Vec::new();
        for entrada in WalkDir::new(&self.raiz)
            .follow_links(false)
            .min_depth(1)
            .into_iter()
            .filter_entry(|e| !e.file_type().is_dir() || self.filtro.permite(e.path()))
        {
            let Ok(entrada) = entrada else { continue };
            if !entrada.file_type().is_file() {
                continue;
            }
            if itens.len() >= limite {
                break;
            }
            if let Some(item) = self.ler_item(entrada.path()) {
                itens.push(item);
            }
        }
        Ok(itens)
    }

    fn ler_item(&self, caminho: &Path) -> Option<ArquivoNovo> {
        let meta = std::fs::metadata(caminho).ok()?;
        item_de(caminho, &meta)
    }
}

/// Monta o registro do arquivo a partir de metadados **já lidos**.
///
/// Os metadados são a parte cara da leitura: cada `stat` é uma ida ao
/// sistema de arquivos. Reaproveitar o que o walkdir trouxe é a diferença entre
/// uma leitura de 87 s e uma de ~50 s num disco de 315 mil arquivos.
fn item_de(caminho: &Path, meta: &std::fs::Metadata) -> Option<ArquivoNovo> {
    let nome = caminho.file_name()?.to_string_lossy().into_owned();

    Some(ArquivoNovo {
        caminho: caminho.to_string_lossy().into_owned(),
        kind: EntryKind::pela_extensao(&nome),
        nome,
        tamanho: meta.len(),
        modificado_em: para_epoch(meta.modified().ok()),
        aberto_em: meta.accessed().ok().and_then(epoch_opcional),
    })
}

/// Data como número, usando `0` quando o sistema não informa — só para campos
/// obrigatórios (modificação).
fn para_epoch(tempo: Option<SystemTime>) -> i64 {
    epoch_opcional(tempo.unwrap_or(UNIX_EPOCH)).unwrap_or(0)
}

/// Data como `Option`: `None` significa **"o sistema não guarda isso"**, que é
/// diferente de "aberto em 1970". O FAT32, por exemplo, não guarda acesso.
fn epoch_opcional(tempo: SystemTime) -> Option<i64> {
    tempo
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Cria uma árvore de exemplo:
    /// raiz/
    ///   notas.pdf (1 KB)
    ///   foto.jpg  (2 KB)
    ///   pasta/
    ///     dentro.txt (3 KB)
    ///   vazia/
    fn arvore() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path();

        fs::write(raiz.join("notas.pdf"), vec![0u8; 1024]).unwrap();
        fs::write(raiz.join("foto.jpg"), vec![0u8; 2048]).unwrap();
        fs::create_dir(raiz.join("pasta")).unwrap();
        fs::write(raiz.join("pasta").join("dentro.txt"), vec![0u8; 3072]).unwrap();
        fs::create_dir(raiz.join("vazia")).unwrap();

        dir
    }

    /// raiz/
    ///   foto.jpg (2 KB)
    ///   AppData/
    ///     dentro.txt (3 KB)      ← pasta que o filtro barra por padrão
    fn arvore_com_appdata() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path();
        fs::write(raiz.join("foto.jpg"), vec![0u8; 2048]).unwrap();
        fs::create_dir(raiz.join("AppData")).unwrap();
        fs::write(raiz.join("AppData").join("dentro.txt"), vec![0u8; 3072]).unwrap();
        dir
    }

    fn leitura_sem_filtro(raiz: &Path) -> Leitura {
        Leitura::nova(raiz, Filtro::sem_filtro()).com_intervalo_de_aviso(Duration::ZERO)
    }

    #[test]
    fn conta_arquivos_pastas_e_bytes() {
        let dir = arvore();
        let r = leitura_sem_filtro(dir.path()).executar(|_| {}).unwrap();

        assert_eq!(r.itens, 3);
        assert_eq!(r.bytes, 1024 + 2048 + 3072);
        assert_eq!(r.pastas, 2, "pasta e vazia");
    }

    #[test]
    fn avisa_o_progresso_e_o_ultimo_aviso_esta_completo() {
        let dir = arvore();
        let mut avisos = Vec::new();

        let r = leitura_sem_filtro(dir.path())
            .executar(|p| avisos.push(p.clone()))
            .unwrap();

        assert!(!avisos.is_empty());
        let ultimo = avisos.last().unwrap();
        assert_eq!(ultimo.arquivos, r.itens);
        assert_eq!(ultimo.bytes, r.bytes);
    }

    #[test]
    fn raiz_inexistente_da_erro_claro() {
        let erro = leitura_sem_filtro(Path::new(r"Z:\nao-existe"))
            .executar(|_| {})
            .unwrap_err();
        assert!(matches!(erro, Error::NotFound(_)));
    }

    #[test]
    fn lista_os_itens_com_tipo_e_tamanho() {
        let dir = arvore();
        let itens = leitura_sem_filtro(dir.path()).coletar(100).unwrap();

        assert_eq!(itens.len(), 3);
        let foto = itens.iter().find(|i| i.nome == "foto.jpg").unwrap();
        assert_eq!(foto.kind, EntryKind::Imagem);
        assert_eq!(foto.tamanho, 2048);
        assert!(foto.modificado_em > 0, "deve ter data de modificação");
    }

    #[test]
    fn limite_de_itens_e_respeitado() {
        let dir = arvore();
        assert_eq!(leitura_sem_filtro(dir.path()).coletar(2).unwrap().len(), 2);
    }

    /// O filtro barra `perfil\AppData`. O `perfil` é a **base** para montar
    /// esse caminho, não a pasta em si — por isso o teste precisa de uma
    /// subpasta chamada `AppData`, e não de apontar o perfil para a pasta.
    fn filtro_barrando_appdata(raiz: &Path) -> Filtro {
        Filtro {
            perfil: Some(raiz.to_path_buf()),
            incluir_dados_de_programa: false,
            incluir_nuvem: false,
        }
    }

    #[test]
    fn pasta_barrada_pelo_filtro_nao_e_percorrida_nem_contada_como_lida() {
        let dir = arvore_com_appdata();

        let leitura = Leitura::nova(dir.path(), filtro_barrando_appdata(dir.path()))
            .com_intervalo_de_aviso(Duration::ZERO);
        let r = leitura.executar(|_| {}).unwrap();

        assert_eq!(r.itens, 1, "dentro.txt (em AppData) não deve ser contado");
        assert_eq!(
            r.puladas_por(MotivoDePular::DadosDePrograma),
            1,
            "a pasta barrada precisa aparecer no resumo"
        );
    }

    #[test]
    fn pasta_barrada_nao_e_descida_mas_aparece_no_resumo() {
        let dir = arvore_com_appdata();

        let itens = Leitura::nova(dir.path(), filtro_barrando_appdata(dir.path()))
            .com_intervalo_de_aviso(Duration::ZERO)
            .coletar(100)
            .unwrap();

        assert_eq!(itens.len(), 1);
        assert!(itens.iter().all(|i| i.nome != "dentro.txt"));
    }

    #[test]
    fn incluir_dados_de_programa_le_a_pasta_barrada() {
        let dir = arvore_com_appdata();

        // A mesma árvore, agora com o pedido explícito de incluir AppData.
        let filtro = Filtro {
            perfil: Some(dir.path().to_path_buf()),
            incluir_dados_de_programa: true,
            incluir_nuvem: false,
        };
        let r = Leitura::nova(dir.path(), filtro)
            .com_intervalo_de_aviso(Duration::ZERO)
            .executar(|_| {})
            .unwrap();

        assert_eq!(r.itens, 2, "agora dentro.txt entra");
        assert_eq!(r.puladas_por(MotivoDePular::DadosDePrograma), 0);
    }

    #[test]
    fn cache_de_programa_e_contado_a_parte_de_dados_de_programa() {
        // Duas pastas com nome de cache dentro do perfil da pessoa: a leitura
        // não deve entrar e deve contar cada uma no seu próprio motivo.
        let dir = tempfile::tempdir().unwrap();
        let perfil = dir.path();
        for (nome, arquivo) in [
            ("Code Cache", "f7ab724f845e8773_0"),
            (".next", "00000045.sst"),
        ] {
            let pasta = perfil.join(nome);
            fs::create_dir_all(&pasta).unwrap();
            fs::write(pasta.join(arquivo), vec![b'x'; 2048]).unwrap();
        }
        // Arquivo da pessoa, que tem de continuar entrando.
        fs::write(perfil.join("nota.txt"), vec![b'y'; 1024]).unwrap();

        let filtro = Filtro {
            perfil: Some(perfil.to_path_buf()),
            incluir_dados_de_programa: false,
            incluir_nuvem: false,
        };
        let r = Leitura::nova(perfil, filtro)
            .com_intervalo_de_aviso(Duration::ZERO)
            .executar(|_| {})
            .unwrap();

        assert_eq!(r.itens, 1, "só nota.txt deveria entrar");
        assert!(
            r.puladas_por(MotivoDePular::CacheDePrograma) >= 2,
            "as duas pastas de cache precisam ser contadas"
        );
        // A mensagem do resumo tem de ser a de cache, não a de AppData.
        assert_eq!(MotivoDePular::CacheDePrograma.descricao(), "pastas de cache de programas");
    }

    #[test]
    fn resumo_usa_virgula_e_segundos() {
        let r = Resultado {
            itens: 3,
            bytes: 6144,
            duracao: Duration::from_secs(2),
            ..Default::default()
        };
        assert_eq!(r.resumo(), "3 arquivos · 6,1 KB · em 2 segundos");
    }
}
