//! Pastas protegidas — o que o Guilume **nunca** toca.
//!
//! "Protegida" aqui não é permissão do Windows nem pasta de sistema: é a lista
//! de lugares em que uma ação automática não deve nem sugerir mudança, porque o
//! risco de quebrar o computador ou perder dado é alto.
//!
//! ## A lista
//!
//! * pastas do sistema (`Windows`, `Program Files`, `ProgramData`…);
//! * pasta de programas instalados do usuário (`AppData`);
//! * pontos de restauração e a lixeira;
//! * pastas de sincronização em nuvem, quando o usuário não pediu explicitamente
//!   para incluí-las (uma limpeza ali apaga o arquivo em todos os aparelhos).
//!
//! ## Regra
//!
//! A verificação é por **prefixo de caminho**, comparando sem diferenciar
//! maiúsculas (o Windows também não diferencia), e sempre com separador no fim
//! para que `C:\Windows10Upgrade` não seja confundida com `C:\Windows`.

use std::path::{Path, PathBuf};

/// Locais protegidos, em caminho completo.
const PASTAS_DO_SISTEMA: &[&str] = &[
    r"C:\Windows",
    r"C:\Program Files",
    r"C:\Program Files (x86)",
    r"C:\ProgramData",
    r"C:\Recovery",
    r"C:\$Recycle.Bin",
    r"C:\System Volume Information",
    r"C:\PerfLogs",
    r"C:\Boot",
    r"C:\EFI",
];

/// Subpastas do perfil do usuário que entram na proteção.
const DENTRO_DO_PERFIL: &[&str] = &[
    "AppData",
    "Application Data",
    "Local Settings",
    ".ssh",
    ".gnupg",
];

/// Pastas de ferramentas de programação, dentro do perfil.
///
/// ## Por que esta lista existe
///
/// A lista de proteção acima responde "o Guilume pode mexer aqui?". A resposta
/// é `AppData`: programa instalado, não mexer.
///
/// Só que a primeira leitura real de um disco colocou **quatro cópias de
/// `codex.exe`** entre os maiores arquivos, dentro de
/// `C:\Users\dre in\.vscode\extensions\…`, e o `pagefile.sys` (protegido por
/// regra absoluta) tinha sumido da lista. Ou seja: a filtragem funcionou, a
/// lista de proteção é que estava incompleta para essa pergunta.
///
/// Estas pastas são cache e instalação de ferramenta — nunca são "os arquivos
/// da pessoa", e são grandes justamente porque repetem a mesma coisa várias
/// vezes por versão. Entram na mesma categoria de `AppData`: aparecem só em
/// "ver tudo".
const CACHE_DE_FERRAMENTA: &[&str] = &[
    ".vscode",
    ".vscode-insiders",
    ".cursor",
    ".antigravity",
    ".antigravity-ide",
    ".codex",
    ".rustup",
    ".cargo",
    ".gradle",
    ".m2",
    ".nuget",
    ".expo",
    ".bun",
    ".npm",
    ".cache",
    // Repositório: os objetos não têm nome nem extensão útil, e o mesmo
    // conteúdo aparece duas vezes (objeto + cópia de trabalho).
    ".git",
    // Visual Studio: `C:\Users\dre in\source\repos\Teste\.vs\Teste\ipch\…`
    // apareceu com um `MAIN.ipch` de 89 MB. É cache de indexação, refeito
    // sozinho quando o programa abre.
    ".vs",
    ".idea",
    ".venv",
    // `node_modules` e `__pycache__` são inequívocos. `target` **não** entra:
    // é nome comum demais ("target" pode ser uma pasta de trabalho da pessoa),
    // e errar aqui esconde arquivo real. Fica de fora até haver sinal melhor
    // que o nome — o que é assunto da Etapa 3.
    "node_modules",
    "__pycache__",
];



/// Arquivos soltos na raiz de um disco que não são da pessoa.
///
/// ## Por que lista de arquivo, e não de pasta
///
/// `C:\pagefile.sys` (6,3 GB na máquina de quem testou) está **na raiz do
/// disco**, não dentro de `C:\Windows`. A proteção por pasta não o alcança —
/// e por isso ele apareceu em primeiro lugar na lista de maiores arquivos
/// mesmo depois de a filtragem estar funcionando.
///
/// Comparado só quando o caminho tem exatamente dois níveis
/// (`C:\nome`): um arquivo chamado `hiberfil.sys` dentro de `Documentos` é
/// outra coisa e não deve ser tratado como arquivo de sistema.
const ARQUIVOS_DE_SISTEMA: &[&str] = &[
    "pagefile.sys",
    "hiberfil.sys",
    "swapfile.sys",
    "dumpstack.log.tmp",
    "dumpstack.log",
];

/// Pastas na raiz do disco mantidas por programas, não pela pessoa.
///
/// ## Por que esta lista existe
///
/// `C:\$AV_AVG\$VAULT\…` apareceu na lista de maiores de quem testou com dois
/// arquivos `.dat` de 100 MB: é o cofre do antivírus. Não dá para prever o nome
/// de todo programa, mas dá para reconhecer a **forma**: pasta na raiz do disco
/// começando com `$`, que é a convenção do Windows para pasta oculta de
/// programa (`$Recycle.Bin`, `$WinREAgent`, `$AV_*`).
///
/// Não é regra de segurança (o antivírus cuida disso): é a diferença entre "o
/// que ocupa o seu disco" e "o que ocupa o disco".
const PASTAS_NA_RAIZ_DO_PROGRAMA: &[&str] = &[
    "System Volume Information",
    "Recovery",
    "Config.Msi",
    "MSOCache",
    "Intel",
    "NVIDIA",
    "AMD",
];

/// Pastas de sincronização — protegidas salvo pedido explícito.
const PASTAS_DE_NUVEM: &[&str] = &[
    r"OneDrive",
    r"Dropbox",
    r"Google Drive",
    r"iCloudDrive",
];

/// Assinatura das listas acima — um número que muda quando elas mudam.
///
/// ## Por que isto existe
///
/// O banco guarda `arquivos.protegido` já decidido, por desempenho. Quando as
/// listas de proteção mudam, esse dado envelhece e precisa ser refeito — o
/// gatilho é comparar uma **versão das regras** guardada no banco.
///
/// A versão era um número escrito à mão (`REGRAS_DE_PROTECAO = 3`), com um
/// comentário dizendo "incremente quando mexer nas listas". Numa rodada eu
/// melhorei as listas e **não** incrementei o número: o banco nunca se
/// considerou desatualizado e nada foi reaplicado. O comentário não rodou.
///
/// Aqui a conta é feita sobre o conteúdo das listas: mudar qualquer entrada
/// muda a assinatura, sem depender de alguém lembrar de nada. É a diferença
/// entre uma regra escrita e uma regra que o computador aplica.
pub fn versao_das_regras() -> i64 {
    // FNV-1a de 32 bits, acumulado sobre a lista inteira. Não precisa ser
    // criptográfico: precisa mudar quando o texto mudar.
    let mut hash: u32 = 0x811c_9dc5;

    let listas: [&[&str]; 6] = [
        PASTAS_DO_SISTEMA,
        DENTRO_DO_PERFIL,
        CACHE_DE_FERRAMENTA,
        ARQUIVOS_DE_SISTEMA,
        PASTAS_NA_RAIZ_DO_PROGRAMA,
        PASTAS_DE_NUVEM,
    ];

    for lista in listas {
        // O separador marca onde uma lista termina e a próxima começa; sem ele,
        // juntar ["ab","c"] e ["a","bc"] daria a mesma assinatura.
        for byte in b"|" {
            hash ^= *byte as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
        for item in lista {
            for byte in item.to_ascii_lowercase().bytes() {
                hash ^= byte as u32;
                hash = hash.wrapping_mul(0x0100_0193);
            }
            hash ^= b'\0' as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
    }

    // 31 bits: cabe folgado num INTEGER do SQLite, que é assinado de 64.
    (hash & 0x7fff_ffff) as i64
}

/// Resultado da verificação.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Protecao {
    /// Caminho livre para entrar na organização.
    Livre,
    /// Dentro de uma pasta do sistema.
    Sistema(String),
    /// Dentro de `AppData`, `.ssh` e afins.
    Perfil(String),
    /// Dentro de uma pasta sincronizada com a nuvem.
    Nuvem(String),
}

impl Protecao {
    /// `true` quando a ação é permitida.
    pub fn e_livre(&self) -> bool {
        matches!(self, Self::Livre)
    }

    /// Motivo, em linguagem de uso — é o texto que a interface mostra quando
    /// o item aparece marcado na lista.
    pub fn motivo(&self) -> Option<String> {
        match self {
            Self::Livre => None,
            Self::Sistema(p) if p.ends_with(':') => Some(format!(
                "É um arquivo do próprio Windows, em {p}. O Guilume não mexe aí."
            )),
            Self::Sistema(p) => Some(format!(
                "Está em {p}, uma pasta do sistema. O Guilume não mexe aí."
            )),
            Self::Perfil(p) => Some(format!(
                "Está em {p}, onde os programas guardam dados. O Guilume não mexe aí."
            )),
            Self::Nuvem(p) => Some(format!(
                "Está em {p}. Apagar aqui apaga também nos outros aparelhos."
            )),
        }
    }
}

/// Verifica se o caminho está protegido.
///
/// `perfil` é a pasta do usuário (`C:\Users\Ana`); passe `None` quando não
/// souber, e só as pastas do sistema serão consideradas.
pub fn verificar(caminho: &Path, perfil: Option<&Path>) -> Protecao {
    let alvo = normalizar(caminho);

    for sistema in PASTAS_DO_SISTEMA {
        if dentro_de(&alvo, sistema) {
            return Protecao::Sistema((*sistema).to_string());
        }
    }

    // Pasta mantida por programa na raiz do disco: `C:\AMD\…`,
    // `C:\$AV_AVG\…`, `C:\Config.Msi\…`.
    if alvo.matches('\\').count() >= 1 {
        let raiz = alvo.split('\\').nth(1).unwrap_or("");
        let de_programa = raiz.starts_with('$')
            || PASTAS_NA_RAIZ_DO_PROGRAMA
                .iter()
                .any(|p| p.eq_ignore_ascii_case(raiz));
        if de_programa && !raiz.is_empty() {
            return Protecao::Sistema(raiz.to_string());
        }
    }

    // Arquivo de sistema na raiz do disco: `C:\pagefile.sys`.
    //
    // A conta dos separadores é o que limita a regra à raiz: `C:\pagefile.sys`
    // tem uma barra, `C:\Users\Ana\pagefile.sys` tem três.
    if alvo.matches('\\').count() == 1 {
        let nome = alvo.rsplit('\\').next().unwrap_or("");
        if ARQUIVOS_DE_SISTEMA.contains(&nome) {
            // A "pasta" devolvida é o próprio conjunto (`c:`), para a mensagem
            // na tela ficar coerente com as outras.
            let onde = alvo.split('\\').next().unwrap_or("disco");
            return Protecao::Sistema(onde.to_string());
        }
    }

    // O perfil também é usado para decidir `AppData` de um arquivo **fora** do
    // perfil informado. A primeira filtragem de `maiores` deixou passar quatro
    // cópias de `codex.exe` em `C:\Users\dre in\.vscode\extensions\...`: a
    // gravação chama `verificar(caminho, None)` e, sem perfil, `AppData` não é
    // protegida. Usar o perfil do próprio sistema fecha isso para o uso normal
    // (não para um disco de outro computador, que é caso raro e explícito).
    let dono_do_sistema = pasta_do_usuario();
    let perfil = perfil.or(dono_do_sistema.as_deref());

    if let Some(perfil) = perfil {
        let perfil = normalizar(perfil);
        for sub in DENTRO_DO_PERFIL {
            let pasta = format!("{perfil}\\{sub}");
            if dentro_de(&alvo, &pasta) {
                return Protecao::Perfil(pasta);
            }
        }
        // Pastas de ferramenta podem aparecer em qualquer nível — não só
        // direto no perfil:
        //   C:\Users\Ana\.cargo\…
        //   C:\Users\Ana\Documents\projeto\front\node_modules\…
        //   C:\Users\Ana\source\repos\Teste\.vs\…
        // Por isso a busca é por segmento do caminho, e não por prefixo de uma
        // pasta fixa. A comparação é sem ligar para maiúsculas, porque o
        // Windows também não liga.
        for segmento in alvo.split('\\') {
            if CACHE_DE_FERRAMENTA
                .iter()
                .any(|f| f.eq_ignore_ascii_case(segmento))
            {
                return Protecao::Perfil(segmento.to_string());
            }
        }
        for nuvem in PASTAS_DE_NUVEM {
            let pasta = format!("{perfil}\\{nuvem}");
            if dentro_de(&alvo, &pasta) {
                return Protecao::Nuvem(pasta);
            }
        }
    }

    Protecao::Livre
}

/// Caminhos que o Guilume **pode** ler mesmo quando estão protegidos: a
/// interface mostra o tamanho da pasta `Windows` em "Meus espaços", só não
/// oferece limpá-la.
pub fn pode_ler(caminho: &Path) -> bool {
    !normalizar(caminho).is_empty()
}

fn normalizar(caminho: &Path) -> String {
    caminho
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn dentro_de(alvo: &str, pasta: &str) -> bool {
    let pasta = pasta.trim_end_matches('\\').to_lowercase();
    alvo == pasta || alvo.starts_with(&format!("{pasta}\\"))
}

/// Atalho para quem já tem o perfil resolvido.
pub fn pasta_do_usuario() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perfil() -> PathBuf {
        PathBuf::from(r"C:\Users\Ana")
    }

    #[test]
    fn versao_das_regras_e_calculada_e_estavel() {
        // O número que decide se o banco precisa ser reclassificado era escrito
        // à mão, e numa rodada as listas mudaram sem ele mudar — o banco nunca
        // se considerou desatualizado. Agora é calculado sobre o conteúdo.
        let primeira = versao_das_regras();
        assert_eq!(primeira, versao_das_regras(), "precisa ser estável");
        assert!(primeira > 0 && primeira <= 0x7fff_ffff, "cabe em inteiro");
        assert_ne!(
            primeira, 3,
            "não pode ser um número escolhido a dedo (era 3 à mão)"
        );
    }

    #[test]
    fn pasta_do_sistema_e_protegida() {
        let p = verificar(Path::new(r"C:\Windows\System32\drivers"), Some(&perfil()));
        assert!(matches!(p, Protecao::Sistema(_)));
    }

    #[test]
    fn prefixo_parecido_nao_engana() {
        // C:\Windows10Upgrade não é C:\Windows
        let p = verificar(Path::new(r"C:\Windows10Upgrade\backup.bin"), Some(&perfil()));
        assert_eq!(p, Protecao::Livre);
    }

    #[test]
    fn appdata_e_protegida() {
        let p = verificar(
            Path::new(r"C:\Users\Ana\AppData\Local\Temp\x.tmp"),
            Some(&perfil()),
        );
        assert!(matches!(p, Protecao::Perfil(_)));
    }

    #[test]
    fn nuvem_tem_aviso_proprio() {
        let p = verificar(
            Path::new(r"C:\Users\Ana\OneDrive\Fotos\2024\praia.jpg"),
            Some(&perfil()),
        );
        assert!(matches!(p, Protecao::Nuvem(_)));
        assert!(p.motivo().unwrap().contains("outros aparelhos"));
    }

    #[test]
    fn documentos_do_usuario_e_livre() {
        let p = verificar(Path::new(r"C:\Users\Ana\Documentos\nota.pdf"), Some(&perfil()));
        assert!(p.e_livre());
        assert_eq!(p.motivo(), None);
    }

    #[test]
    fn compara_sem_ligar_para_maiusculas_e_barra() {
        let p = verificar(Path::new("c:/program files/App/x.dll"), Some(&perfil()));
        assert!(matches!(p, Protecao::Sistema(_)));
    }

    #[test]
    fn pasta_do_sistema_e_absoluta_mas_appdata_depende_do_perfil() {
        // C:\Windows é protegida em qualquer perfil.
        assert!(matches!(
            verificar(Path::new(r"C:\Windows\System32"), Some(Path::new(r"D:\outro"))),
            Protecao::Sistema(_)
        ));

        // AppData só é protegida DENTRO do perfil informado. Se o perfil não
        // é o dono daquela pasta, a pasta não é "dados de programa".
        assert!(matches!(
            verificar(
                Path::new(r"C:\Users\Ana\AppData\Local"),
                Some(Path::new(r"C:\Users\Ana"))
            ),
            Protecao::Perfil(_)
        ));
    }

    #[test]
    fn cache_de_ferramenta_no_perfil_e_protegido_mesmo_sem_perfil() {
        // Caso real: quatro cópias de `codex.exe` em `.vscode\extensions\…`
        // apareceram entre os maiores arquivos do disco, enquanto o
        // `pagefile.sys` (regra absoluta) estava filtrado. A gravação chama
        // `verificar(caminho, None)` — sem perfil, só a regra absoluta valia.
        let Some(perfil) = pasta_do_usuario() else {
            return; // sem perfil definido, o teste não tem o que afirmar
        };

        for ferramenta in [r".vscode\extensions\x\bin\codex.exe", r".cargo\bin\cargo.exe"] {
            let caminho = perfil.join(ferramenta);
            let p = verificar(&caminho, None);
            assert!(
                matches!(p, Protecao::Perfil(_)),
                "{ferramenta} deveria ser protegida, veio {p:?}"
            );
        }

        // E o que é da pessoa continua livre, com ou sem perfil.
        let documento = perfil.join(r"Documentos\nota fiscal.pdf");
        assert!(verificar(&documento, None).e_livre());
    }

    #[test]
    fn arquivo_de_sistema_na_raiz_do_disco_e_protegido() {
        // `C:\pagefile.sys` está na raiz, não em `C:\Windows`: a proteção
        // por pasta não o alcançava e ele aparecia como maior arquivo.
        let p = verificar(Path::new(r"C:\pagefile.sys"), Some(&perfil()));
        assert!(matches!(p, Protecao::Sistema(_)), "veio {p:?}");
        assert!(p.motivo().unwrap().contains("arquivo do próprio Windows"));

        // Comparação sem ligar para maiúsculas, como no resto do Windows.
        assert!(matches!(
            verificar(Path::new(r"D:\HIBERFIL.SYS"), None),
            Protecao::Sistema(_)
        ));
    }

    #[test]
    fn arquivo_com_nome_de_sistema_fora_da_raiz_nao_e_protegido() {
        // Um `pagefile.sys` dentro de `Documentos` é outra coisa: pode ser
        // cópia antiga da pessoa, e o Guilume deve poder mexer.
        let p = verificar(
            Path::new(r"C:\Users\Ana\Documentos\pagefile.sys"),
            Some(&perfil()),
        );
        assert!(p.e_livre(), "veio {p:?}");
    }

    #[test]
    fn sem_perfil_ainda_protege_o_sistema() {
        let p = verificar(Path::new(r"C:\Program Files\x"), None);
        assert!(matches!(p, Protecao::Sistema(_)));
    }
}
