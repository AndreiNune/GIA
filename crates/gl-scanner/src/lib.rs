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

    // Bytes das pastas barradas, por motivo.
    //
    // Contar as pastas não bastava: a tela dizia "201,7 GB fora da leitura" e
    // não sabia dizer **onde**. Num disco real com 85% fora, "Windows,
    // Program Files e dados de programas" era um chute — e um chute que não
    // fechava a conta, porque sobravam dezenas de GB sem endereço.
    //
    // Medir custa caro (é uma varredura da pasta barrada), por isso só as
    // pastas grandes são medidas. Ver `LIMITE_DE_MEDICAO`.
    sistema_bytes: Cell<u64>,
    dados_de_programa_bytes: Cell<u64>,
    cache_de_programa_bytes: Cell<u64>,
    nuvem_bytes: Cell<u64>,
    outro_volume_bytes: Cell<u64>,
    sem_acesso_bytes: Cell<u64>,

    // Quantas pastas eram grandes demais para medir, por motivo.
    //
    // Existe porque omitir isso é mentir por omissão: com limite de 40 GB,
    // `C:\Windows` (~42 GB) não era medida e a linha "pastas do sistema"
    // saía com 208 MB num disco com 40 GB de Windows. Melhor dizer "1 pasta
    // grande demais para medir" que apresentar uma soma que parece completa.
    sistema_grandes: Cell<u64>,
    dados_de_programa_grandes: Cell<u64>,
    cache_de_programa_grandes: Cell<u64>,
    nuvem_grandes: Cell<u64>,
    outro_volume_grandes: Cell<u64>,
    sem_acesso_grandes: Cell<u64>,
}

/// Até este tamanho (em bytes) uma pasta barrada é medida para saber quanto
/// ocupa. Acima disso a medição custaria mais que a leitura inteira.
///
/// 40 GB cobre `C:\Windows` (≈42 GB) e `Program Files` (≈26 GB) — as duas
/// maiores — sem varrer nada absurdo. Tudo que passar disso aparece como
/// "não medido", que é honesto.
const LIMITE_DE_MEDICAO: u64 = 40_000_000_000;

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

    /// Soma os bytes de uma pasta que ficou de fora.
    fn mais_bytes(&self, motivo: MotivoDePular, bytes: u64) {
        let campo = match motivo {
            MotivoDePular::Sistema => &self.sistema_bytes,
            MotivoDePular::DadosDePrograma => &self.dados_de_programa_bytes,
            MotivoDePular::CacheDePrograma => &self.cache_de_programa_bytes,
            MotivoDePular::Nuvem => &self.nuvem_bytes,
            MotivoDePular::OutroVolume => &self.outro_volume_bytes,
            MotivoDePular::SemAcesso => &self.sem_acesso_bytes,
        };
        campo.set(campo.get() + bytes);
    }

    /// Registra uma pasta que passou do limite de medição.
    fn mais_grande_demais(&self, motivo: MotivoDePular) {
        let campo = match motivo {
            MotivoDePular::Sistema => &self.sistema_grandes,
            MotivoDePular::DadosDePrograma => &self.dados_de_programa_grandes,
            MotivoDePular::CacheDePrograma => &self.cache_de_programa_grandes,
            MotivoDePular::Nuvem => &self.nuvem_grandes,
            MotivoDePular::OutroVolume => &self.outro_volume_grandes,
            MotivoDePular::SemAcesso => &self.sem_acesso_grandes,
        };
        campo.set(campo.get() + 1);
    }

    /// Pastas grandes demais para medir, por motivo.
    fn grandes_por_motivo(&self) -> Vec<(MotivoDePular, u64)> {
        [
            (MotivoDePular::Sistema, self.sistema_grandes.get()),
            (
                MotivoDePular::DadosDePrograma,
                self.dados_de_programa_grandes.get(),
            ),
            (
                MotivoDePular::CacheDePrograma,
                self.cache_de_programa_grandes.get(),
            ),
            (MotivoDePular::Nuvem, self.nuvem_grandes.get()),
            (MotivoDePular::OutroVolume, self.outro_volume_grandes.get()),
            (MotivoDePular::SemAcesso, self.sem_acesso_grandes.get()),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .collect()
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

    /// Bytes que ficaram de fora, por motivo, do maior para o menor.
    fn bytes_por_motivo(&self) -> Vec<(MotivoDePular, u64)> {
        let mut lista: Vec<(MotivoDePular, u64)> = [
            (MotivoDePular::Sistema, self.sistema_bytes.get()),
            (
                MotivoDePular::DadosDePrograma,
                self.dados_de_programa_bytes.get(),
            ),
            (
                MotivoDePular::CacheDePrograma,
                self.cache_de_programa_bytes.get(),
            ),
            (MotivoDePular::Nuvem, self.nuvem_bytes.get()),
            (MotivoDePular::OutroVolume, self.outro_volume_bytes.get()),
            (MotivoDePular::SemAcesso, self.sem_acesso_bytes.get()),
        ]
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .collect();
        lista.sort_by(|a, b| b.1.cmp(&a.1));
        lista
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
    /// Bytes das pastas puladas, por motivo, do maior para o menor.
    ///
    /// Responde "os 201 GB fora da leitura estão **onde**", que contar pastas
    /// não responde. Pasta que passou de [`LIMITE_DE_MEDICAO`] não é medida e
    /// fica fora desta soma — ver `nao_medido`.
    pub bytes_pulados: Vec<(MotivoDePular, u64)>,
    /// Pastas que passaram do limite de medição, por motivo.
    ///
    /// Elas **não** aparecem em `bytes_pulados` — não foram medidas. Sem esta
    /// lista separada, a soma de `bytes_pulados` parece completa quando não é.
    pub grandes_sem_medida: Vec<(MotivoDePular, u64)>,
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

        // Pastas podadas, para medir depois. `RefCell` pelo mesmo motivo do
        // `Cell` acima: o `filter_entry` é `FnMut` e não pode ter a posse.
        let barradas: std::cell::RefCell<Vec<(PathBuf, MotivoDePular)>> =
            std::cell::RefCell::new(Vec::new());

        // `filter_entry` é obrigatório para o walkdir **não descer** nas pastas
        // barradas (sem ele, os arquivos de C:\Windows seriam somados). Como
        // ele recebe `FnMut` e precisa podar, a contagem vive em `Cell`.
        let caminhante = WalkDir::new(&self.raiz)
            .follow_links(false)
            .min_depth(1)
            .into_iter()
            .filter_entry(|e| {
                // Link (simbólico ou junção do Windows) é contado **antes** de
                // qualquer outra pergunta.
                //
                // O `walkdir` já não desce nele — `follow_links(false)` faz
                // `!dent.file_type().is_symlink() && dent.is_dir()` ser falso,
                // e em Rust uma junção do Windows é reportada como symlink. O
                // arquivo não entra no índice, e isso sempre esteve certo.
                //
                // O que faltava era **dizer que ficou de fora**. Sem esta
                // linha, uma pasta `bazel-out` ou um `node_modules` linkado
                // desapareciam sem aparecer em nenhuma linha do resumo: não
                // contavam como sistema, nem como cache, nem como sem acesso,
                // nem como nada. O `MotivoDePular::OutroVolume` existia desde
                // o começo, era somado no resumo — e nenhum código o produzia.
                //
                // `path_is_symlink` não depende de `follow_links`: é a
                // propriedade da entrada, não do alvo. E o `filter_entry` é
                // chamado para a entrada mesmo quando ela não vai ser
                // percorrida, então é aqui que dá para contá-la.
                if e.path_is_symlink() {
                    puladas.mais(MotivoDePular::OutroVolume);
                    barradas
                        .borrow_mut()
                        .push((e.path().to_path_buf(), MotivoDePular::OutroVolume));
                    return false;
                }
                if !e.file_type().is_dir() {
                    return true; // arquivo nunca é barrado aqui
                }
                match self.filtro.avaliar(e.path()) {
                    None => true,
                    Some(motivo) => {
                        puladas.mais(motivo);
                        // Guarda o caminho: a medição acontece **depois** da
                        // varredura. Medir aqui dentro congelaria a barra de
                        // progresso enquanto `C:\Windows` é percorrido.
                        barradas.borrow_mut().push((e.path().to_path_buf(), motivo));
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

        // Aviso final da varredura principal.
        ao_progredir(&progresso);

        // Agora sim: medir o que ficou de fora. Feito em passada separada,
        // depois da varredura, por dois motivos:
        //
        // 1. medir dentro do `filter_entry` congelaria a barra de progresso
        //    enquanto `C:\Windows` é percorrido — e barra parada parece
        //    travamento;
        // 2. o resumo da varredura já está pronto, então a mensagem do que
        //    está sendo medido pode ser honesta ("medindo o que ficou de
        //    fora"), em vez de reaproveitar o texto do andamento.
        //
        // `into_inner` leva a lista embora. O `caminhante` já foi consumido
        // pelo `for` acima, então o empréstimo que o `filter_entry` fazia da
        // `RefCell` terminou junto — e daqui para a frente ninguém segura
        // empréstimo nenhum enquanto a medição roda.
        let barradas = barradas.into_inner();
        for (caminho, motivo) in barradas {
            progresso.medindo = caminho.display().to_string();
            ao_progredir(&progresso);
            match medir_pasta(&caminho, |_| {}) {
                Medida::Tamanho(bytes) => puladas.mais_bytes(motivo, bytes),
                // Conta a pasta como "enorme" — entra na lista pelo nome, sem
                // número. Ver `bytes_grandes_demais`.
                Medida::GrandeDemais => puladas.mais_grande_demais(motivo),
                Medida::Nada => {}
            }
        }
        progresso.medindo.clear();
        ao_progredir(&progresso);

        Ok(Resultado {
            itens: progresso.arquivos,
            pastas: progresso.pastas,
            bytes: progresso.bytes,
            duracao: inicio.elapsed(),
            puladas: puladas.para_vetor(),
            bytes_pulados: puladas.bytes_por_motivo(),
            grandes_sem_medida: puladas.grandes_por_motivo(),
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

/// Quanto ocupa uma pasta que a leitura não vai entrar.
///
/// Existe porque "85% do disco ficou de fora" não é informação acionável: a
/// pessoa precisa saber **o que** ficou de fora e quanto pesa. Contar pastas
/// (`C:\Windows`, `C:\Program Files`…) não dá tamanho.
///
/// Duas decisões que evitam custo absurdo:
///
/// * para no primeiro erro (permissão, ponto de montagem) e devolve `None` —
///   número parcial seria pior que número nenhum;
/// * desiste depois de [`LIMITE_DE_MEDICAO`], então uma pasta enorme aparece
///   como "não medido" em vez de travar a leitura por minutos.
///
/// Devolve `None` também para pasta vazia: somar zero é o mesmo que não medir,
/// e assim a lista não enche de motivo com 0 B.
/// Resultado da medição de uma pasta barrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medida {
    /// Quanto ocupa.
    Tamanho(u64),
    /// Não foi medida porque passa do limite. O valor **não** é zero nem
    /// desconhecido: é grande, e omitir isso foi o defeito que fez a linha
    /// "pastas do sistema: 208 MB" aparecer num disco com 40 GB de Windows.
    GrandeDemais,
    /// Vazia ou ilegível: não entra na lista.
    Nada,
}

fn medir_pasta(raiz: &Path, mut ao_progredir: impl FnMut(usize)) -> Medida {
    medir_pasta_ate(raiz, LIMITE_DE_MEDICAO, &mut ao_progredir)
}

/// O corpo de [`medir_pasta`], com o limite como parâmetro.
///
/// Existe por causa de um teste que tentou criar um arquivo de 40 GB com
/// `set_len` e recebeu `StorageFull`: no Windows, `set_len` **aloca** em vez de
/// criar arquivo esparso. O teste queria verificar a decisão "passa do limite,
/// não mede" e, para isso, precisava de um disco com 40 GB livres.
///
/// Com o limite injetável, a mesma decisão é testada com um arquivo de 1 KB.
fn medir_pasta_ate(
    raiz: &Path,
    limite: u64,
    ao_progredir: &mut dyn FnMut(usize),
) -> Medida {
    let mut total = 0u64;
    let mut vistos = 0usize;
    for entrada in WalkDir::new(raiz).follow_links(false).into_iter() {
        let Ok(entrada) = entrada else {
            return Medida::Nada; // permissão, sumiu no meio: parcial não serve
        };
        vistos += 1;
        // Sem este aviso, medir `C:\Windows` parece travamento: a tela de
        // progresso para de andar enquanto a varredura continua. Foi esse
        // mesmo silêncio que fez `retrato` parecer travado no §4.
        if vistos % 500 == 0 {
            ao_progredir(vistos);
        }
        if entrada.file_type().is_file() {
            let Ok(meta) = entrada.metadata() else {
                return Medida::Nada;
            };
            total = total.saturating_add(meta.len());
            if total > limite {
                // Grande demais para medir. Isto **não** é "não tem tamanho":
                // é "tem, e é enorme". Quem chama precisa mostrar a pasta na
                // lista, senão `C:\Windows` some e "pastas do sistema" sai
                // com 208 MB num disco com 40 GB de Windows.
                return Medida::GrandeDemais;
            }
        }
    }
    if total > 0 {
        Medida::Tamanho(total)
    } else {
        Medida::Nada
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

    /// Cria um link simbólico de diretório dentro de `pai` apontando para
    /// `alvo`. Devolve `false` quando o sistema não deixa criar link — no
    /// Windows sem privilégio de administrador isso é o normal.
    // Duas definições da mesma função, uma por sistema — o mesmo padrão do
    // `abrir_alvo` em `gl-platform`.
    //
    // A primeira versão era **uma** função com dois blocos `#[cfg]` dentro.
    // Não compila: os dois blocos viram expressões em sequência, e a que
    // sobra não devolve `bool`. Bloco `cfg` solto dentro de função é sempre
    // essa armadilha.
    #[cfg(unix)]
    fn tentar_link(pai: &std::path::Path, alvo: &std::path::Path) -> bool {
        std::os::unix::fs::symlink(alvo, pai).is_ok()
    }

    #[cfg(windows)]
    fn tentar_link(pai: &std::path::Path, alvo: &std::path::Path) -> bool {
        // No Windows, `symlink_dir` exige privilégio (Modo de Desenvolvedor ou
        // administrador). Quando falha, o teste se pula — ver o `eprintln` no
        // corpo do teste.
        std::os::windows::fs::symlink_dir(alvo, pai).is_ok()
    }

    #[test]
    fn link_e_contado_como_outro_volume_e_nao_como_pasta_do_sistema() {
        // O defeito: `MotivoDePular::OutroVolume` existia, era somado no
        // resumo e **nenhum código o produzia**. Uma junção do Windows (ou
        // symlink) era pulada em silêncio pelo `walkdir` e não aparecia em
        // linha nenhuma: não contava como sistema, nem como cache, nem como
        // sem acesso, nem como nada.
        //
        // O arquivo sempre esteve fora do índice — o que faltava era dizer que
        // ficou de fora.
        //
        // Consequência prática no disco B: (931 GB, cheio de projeto): 20
        // junções de build e o resumo não mencionava nenhuma.
        // Duas pastas temporárias **separadas**: a raiz que será lida e a pasta
        // que o link aponta.
        //
        // Na primeira versão o alvo ficava *dentro* da raiz — e então o
        // `dentro.txt` era lido de qualquer jeito, pelo caminho real, e o
        // teste media outra coisa. Alvo fora é o que torna o assert
        // significativo: se `r.bytes` for 100, a leitura comprovadamente não
        // entrou no link.
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path().join("lido");
        let fora = dir.path().join("fora");
        fs::create_dir(&raiz).unwrap();
        fs::create_dir(&fora).unwrap();

        // Um arquivo normal, para a leitura ter o que contar.
        fs::write(raiz.join("normal.txt"), vec![0u8; 100]).unwrap();

        // O alvo, com conteúdo. Se a leitura entrasse no link, este arquivo
        // apareceria no índice e nos bytes.
        let alvo = fora.join("alvo");
        fs::create_dir(&alvo).unwrap();
        fs::write(alvo.join("dentro.txt"), vec![0u8; 5000]).unwrap();

        if !tentar_link(&raiz.join("atalho"), &alvo) {
            // Sem permissão para criar link (Windows comum): o teste não pode
            // provar nada. Pular é honesto; passar em silêncio fingindo que
            // testou, não.
            eprintln!("link não pôde ser criado neste sistema; teste pulado");
            return;
        }

        let leitura = Leitura::nova(&raiz, Filtro::default())
            .com_intervalo_de_aviso(Duration::ZERO);
        let r = leitura.executar(|_| {}).unwrap();

        // 1. O link foi contado, e no motivo certo.
        let quantos = r
            .puladas
            .iter()
            .find(|(m, _)| *m == MotivoDePular::OutroVolume)
            .map(|(_, n)| *n);
        assert_eq!(
            quantos,
            Some(1),
            "o link tinha de entrar em OutroVolume; puladas: {:?}",
            r.puladas
        );

        // 2. E não foi contado como outra coisa.
        for motivo in [
            MotivoDePular::Sistema,
            MotivoDePular::DadosDePrograma,
            MotivoDePular::CacheDePrograma,
            MotivoDePular::Nuvem,
            MotivoDePular::SemAcesso,
        ] {
            assert!(
                !r.puladas.iter().any(|(m, _)| *m == motivo),
                "o link não pode ser contado como {motivo:?}"
            );
        }

        // 3. O conteúdo do alvo ficou FORA dos bytes lidos. Isto é o que o
        //    link protege: sem ele, o mesmo arquivo seria contado duas vezes
        //    (uma pelo caminho real, outra pelo atalho).
        assert_eq!(r.bytes, 100, "só normal.txt; o alvo não pode ser somado");

        // 4. E o tamanho do que ficou fora foi medido.
        let bytes = r
            .bytes_pulados
            .iter()
            .find(|(m, _)| *m == MotivoDePular::OutroVolume)
            .map(|(_, b)| *b);
        assert_eq!(
            bytes,
            Some(5000),
            "o resumo precisa dizer quanto o atalho esconde; veio {bytes:?}"
        );
    }

    #[test]
    fn pasta_barrada_diz_quanto_ocupa() {
        // Contar pastas barradas não responde a pergunta que a pessoa faz
        // diante de "201 GB fora da leitura": **onde** estão esses 201 GB?
        //
        // Aqui `AppData` tem 3 KB. A leitura precisa dizer 3 KB, e não só
        // "1 pasta de dados de programas".
        let dir = arvore_com_appdata();

        let leitura = Leitura::nova(dir.path(), filtro_barrando_appdata(dir.path()))
            .com_intervalo_de_aviso(Duration::ZERO);
        let r = leitura.executar(|_| {}).unwrap();

        let bytes = r
            .bytes_pulados
            .iter()
            .find(|(m, _)| *m == MotivoDePular::DadosDePrograma)
            .map(|(_, b)| *b)
            .expect("a pasta barrada precisa ter tamanho medido");

        assert_eq!(bytes, 3072, "o tamanho de dentro.txt, que ficou de fora");

        // E o que entrou continua sendo só o que entrou.
        assert_eq!(r.bytes, 2048, "foto.jpg");
    }

    #[test]
    fn medicao_de_pasta_grande_desiste_em_vez_de_travar() {
        // `C:\Windows` tem dezenas de milhares de arquivos. Medir isso pode
        // custar mais que a leitura inteira, então acima do limite a resposta
        // honesta é "não sei" — não um número parcial nem uma varredura
        // eterna.
        //
        // O limite é de 1 KB aqui. A primeira versão deste teste usava o
        // limite real (40 GB) com um arquivo `set_len`, e o Windows respondeu
        // `StorageFull`: lá `set_len` **aloca**, não cria arquivo esparso. O
        // teste tentou ocupar 40 GB num disco com 2,3 GB livres — e não
        // testava o que dizia testar.
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("enorme");
        fs::create_dir(&pasta).unwrap();
        fs::write(pasta.join("dois_k.bin"), vec![0u8; 2048]).unwrap();

        assert_eq!(
            medir_pasta_ate(&pasta, 1024, &mut |_| {}),
            Medida::GrandeDemais,
            "pasta acima do limite: dizer que é grande, não sumir"
        );

        // E o mesmo conteúdo, com limite maior, é medido normalmente — o que
        // prova que a decisão depende do limite, e não do caminho.
        assert_eq!(
            medir_pasta_ate(&pasta, 10_000, &mut |_| {}),
            Medida::Tamanho(2048)
        );
    }

    #[test]
    fn pasta_grande_demais_aparece_na_lista_em_vez_de_sumir() {
        // O defeito real: com limite de 40 GB, `C:\Windows` (~42 GB) não era
        // medida e simplesmente não entrava na lista. A saída dizia
        //
        //   pastas do sistema   208,2 MB
        //
        // num disco com 40 GB de Windows. A maior pasta do disco sumia em
        // silêncio, e a soma parecia completa.
        //
        // Aqui o limite que importa é o de produção; o teste verifica a
        // **decisão** (pasta grande entra na contagem de "grande demais" e não
        // na soma de bytes), usando `medir_pasta_ate` com limite pequeno.
        let dir = tempfile::tempdir().unwrap();
        let pasta_barrada = dir.path().join("AppData");
        fs::create_dir(&pasta_barrada).unwrap();
        fs::write(pasta_barrada.join("pequeno.txt"), vec![0u8; 100]).unwrap();
        fs::write(pasta_barrada.join("grande.bin"), vec![0u8; 2048]).unwrap();

        // Limite de 1 KB: a pasta passa.
        assert_eq!(
            medir_pasta_ate(&pasta_barrada, 1024, &mut |_| {}),
            Medida::GrandeDemais
        );

        // O que o `Resultado` precisa carregar: a pasta aparece em
        // `grandes_sem_medida`, e a soma de `bytes_pulados` não a inclui.
        let contagem = Contagem::default();
        contagem.mais(MotivoDePular::DadosDePrograma);
        contagem.mais_grande_demais(MotivoDePular::DadosDePrograma);

        let grandes = contagem.grandes_por_motivo();
        assert_eq!(grandes, vec![(MotivoDePular::DadosDePrograma, 1)]);
        assert!(
            contagem.bytes_por_motivo().is_empty(),
            "pasta não medida não pode entrar na soma de bytes"
        );
    }

    #[test]
    fn pasta_vazia_nao_entra_na_lista_de_tamanhos() {
        // Somar zero não informa nada e enche a lista de motivos com 0 B.
        let dir = tempfile::tempdir().unwrap();
        let vazia = dir.path().join("vazia");
        fs::create_dir(&vazia).unwrap();

        assert_eq!(medir_pasta(&vazia, |_| {}), Medida::Nada);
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
