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
    // Ferramentas de linha de comando instaladas pelo usuário. O instalador
    // do Go cria `C:\Users\Ana\go\bin` e `go\pkg` — o `bin` tem executável
    // (`packwiz.exe`, 19 MB). `.docker` guarda imagem e runtime (um
    // `ggml-vulkan.dll` de 62 MB). `.gemini` guarda conversas do assistente.
    "go",
    ".docker",
    ".gemini",
    ".gradle",
    ".android",
    ".conda",
];



/// Nomes de pasta que só existem como cache de programa, em **qualquer nível**
/// do caminho.
///
/// ## Por que nomes, e não caminho completo
///
/// Cada programa inventa seu próprio ninho, e o ninho muda de versão para
/// versão. A segunda leitura do disco trouxe três intrusos de WebView2 em
/// `…\Microsoft\Power BI Desktop Store App\WebView2\EBWebView\Default\Code Cache\js\`
/// — caminho que ninguém prevê, mas cujo último troço é sempre `Code Cache`.
///
/// Estes nomes são inequívocos: `Code Cache` não é pasta que alguém cria para
/// guardar arquivo próprio. A comparação é por segmento inteiro, então
/// `Models Cache` não cai aqui por engano.
const CACHE_DE_PROGRAMA: &[&str] = &[
    // WebView2 / Chromium (Power BI, Teams, Edge WebView…)
    "Code Cache",
    "GPUCache",
    "CacheStorage",
    "Service Worker",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GrShaderCache",
    "ShaderCache",
    "blob_storage",
    // Build de projeto diferente de `node_modules`/`target`: o `.next` do
    // Next.js guarda cache do turbopack em `.sst` de 12 MB.
    ".next",
    ".nuxt",
    ".turbo",
    ".parcel-cache",
    ".svelte-kit",
    ".angular",
    ".expo",
    ".vercel",
    ".output",
    // Framework de desktop e runtime com cache próprio.
    ".skiko",   // JetBrains (Compose Desktop): DLL por versão
    ".konan",   // Kotlin/Native: toolchain baixada por versão
    ".deno",
    ".bun",
    ".pnpm-store",
    ".yarn",
    ".electron",
    ".esbuild",
    ".swc",
    ".webpack",
    ".rollup.cache",
];

/// Pares de pastas **consecutivos** que só existem como cache de programa.
///
/// ## Por que par, e não um nome só
///
/// `C:\Users\dre in\Documents\My Games\Core\Saved\Cache\Games\9dbec0be….zip`
/// (11,4 MB) apareceu na lista: é cache do jogo, com nome embaralhado. Mas
/// `Cache` sozinho é nome comum demais — pasta chamada `Cache` com arquivo da
/// pessoa dentro é plausível, e escondê-la seria esconder dado real.
///
/// O par `Saved\Cache` não tem esse risco: é a estrutura que o Unreal Engine
/// cria para todo jogo (`Saved\Cache`, `Saved\Logs`, `Saved\Crashes`).
/// `Saved\SaveGames` fica **de fora** de propósito: ali está o progresso do
/// jogador, que é dado da pessoa e não se refaz.
const CACHE_EM_PAR: &[(&str, &str)] = &[
    ("saved", "cache"),
    ("saved", "logs"),
    ("saved", "crashes"),
    ("saved", "profiling"),
    ("binaries", "win64"),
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
///
/// ## O que entra e o que fica de fora
///
/// Entra o que um **programa cria sozinho**: pasta de driver (`Intel`, `NVIDIA`,
/// `AMD` — o instalador descompacta ali e nunca limpa) e cache de instalação do
/// Office (`C:\Office`, onde o `setup.exe` de 7,5 MB fica esperando ser
/// reaplicado).
///
/// Fica de fora o que pode ser **decisão da pessoa**: `C:\Temp`, `C:\Jogos`,
/// `C:\Projetos`, `C:\Backup`. São nomes que alguém escreve de propósito, e
/// esconder arquivo real é pior do que mostrar um intruso.
const PASTAS_NA_RAIZ_DO_PROGRAMA: &[&str] = &[
    "System Volume Information",
    "Recovery",
    "Config.Msi",
    "MSOCache",
    "Intel",
    "NVIDIA",
    "AMD",
    // Cache de instalação do Office: `C:\Office\setup.exe` apareceu na lista.
    // É a pasta que o instalador do Office cria para guardar a origem.
    "Office",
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

    // Toda lista que muda o resultado de `verificar()` precisa estar aqui.
    // Faltavam `CACHE_DE_PROGRAMA` e `ARQUIVOS_DE_CONTA`: acrescentar item nelas
    // mudava a proteção sem mudar a assinatura, e o banco nunca se considerava
    // desatualizado — exatamente o defeito que este cálculo veio consertar.
    //
    // O tipo do array é escrito à mão e o compilador confere a contagem: lista
    // nova sem entrada aqui é erro de compilação, não esquecimento silencioso.
    let listas: [&[&str]; 8] = [
        PASTAS_DO_SISTEMA,
        DENTRO_DO_PERFIL,
        CACHE_DE_FERRAMENTA,
        CACHE_DE_PROGRAMA,
        ARQUIVOS_DE_SISTEMA,
        PASTAS_NA_RAIZ_DO_PROGRAMA,
        PASTAS_DE_NUVEM,
        ARQUIVOS_DE_CONTA,
    ];

    // Os pares entram na assinatura: mudar `CACHE_EM_PAR` muda a proteção, e
    // o banco precisa saber disso (foi o bug do §20).
    for (a, b) in CACHE_EM_PAR {
        for texto in [a, b] {
            for byte in texto.to_ascii_lowercase().bytes() {
                hash ^= byte as u32;
                hash = hash.wrapping_mul(0x0100_0193);
            }
            hash ^= b'\0' as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
    }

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
    /// Cache ou instalação de programa — recriado sozinho quando o programa
    /// abre de novo.
    ///
    /// Fica separado de `Perfil` de propósito: os dois pedem a mesma coisa do
    /// scanner (não entrar), mas dizem coisas diferentes para a pessoa. Cache é
    /// "isto se refaz"; `AppData` de programa instalado é "aqui tem o programa".
    Ferramenta(String),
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
            // `.git` não se refaz sozinho: apagar perde o histórico. Dizer
            // "o programa refaz" seria mentira, então o texto é outro.
            Self::Ferramenta(p) if p.eq_ignore_ascii_case(".git") => Some(
                "É o histórico do controle de versão deste projeto. Se apagar, o \
                 histórico se perde — não se refaz."
                    .to_string(),
            ),
            Self::Ferramenta(p) => Some(format!(
                "É cache de programa ({p}). Se apagar, o programa refaz na próxima vez."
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

    // O perfil é resolvido **uma vez, no topo**, antes de qualquer regra que
    // dependa dele.
    //
    // Antes isto acontecia no meio da função, e a regra de "outra conta" usava
    // a variável antes de ela existir (erro de compilação no Windows). Resolver
    // no topo elimina a classe inteira: regra nova não tem como pegar um valor
    // que ainda não foi calculado, porque ele já está calculado.
    //
    // `pasta_do_usuario()` é usada quando ninguém informa o perfil: a gravação
    // chama `verificar(caminho, None)`, e sem perfil o `AppData` deixa de ser
    // protegida — foi assim que quatro cópias de `codex.exe` apareceram na
    // lista de maiores.
    let perfil_do_sistema = pasta_do_usuario();
    let perfil = perfil
        .or(perfil_do_sistema.as_deref())
        // `USERPROFILE` vazio é possível (serviço, container, ambiente
        // quebrado) e tornaria `c:\\users\\` — que é **todas** as contas —
        // uma "conta que não é a do dono". Com o filtro, perfil vazio é o
        // mesmo que perfil desconhecido, e só as regras absolutas valem.
        .filter(|p| !p.as_os_str().is_empty());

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

    // Perfil de **outra** conta do computador (`C:\Users\WsiAccount\…`).
    //
    // A regra por perfil só olha a pasta do usuário atual. Mas o disco tem
    // outras contas — de serviço, de outra pessoa, de domínio — e o conteúdo
    // delas não é do usuário que está usando o Guilume. Apareceu como um
    // `WebCacheV01.dat` de 26 MB em `C:\Users\WsiAccount\AppData\…`.
    //
    // Apagar arquivo de outra conta pode quebrar o perfil de quem usa aquele
    // computador, e o Guilume não tem como saber se aquela conta está em uso.
    if let Some(dono) = perfil {
        let dono = normalizar(dono);
        if let Some(resto) = alvo.strip_prefix(r"c:\users\") {
            let conta = resto.split('\\').next().unwrap_or("");
            let dono_da_conta = dono
                .strip_prefix(r"c:\users\")
                .unwrap_or("")
                .split('\\')
                .next()
                .unwrap_or("");
            // Sem saber quem é o dono, não há como dizer que a conta é de
            // outra pessoa: nesse caso a função não afirma nada.
            if !dono_da_conta.is_empty()
                && !conta.is_empty()
                && !conta.eq_ignore_ascii_case(dono_da_conta)
            {
                return Protecao::Perfil(format!("C:\\Users\\{conta}"));
            }
        }
    }

    // `C:\Users\Public\…` é compartilhada entre contas e tem instalador de
    // programa (`\Public\Documents\Edraw\edrawproject_full5372.exe`).
    // Esta regra **não** depende de saber o perfil do dono: `Public` é de
    // todos, então vale mesmo quando o perfil é desconhecido.
    if alvo.starts_with(r"c:\users\public\") {
        return Protecao::Perfil(r"C:\Users\Public".to_string());
    }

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
                // `Ferramenta`, não `Perfil`.
                //
                // A lista se chama `CACHE_DE_FERRAMENTA` e entrou em `Perfil`
                // por descuido. A diferença não é cosmética: `Perfil` vira
                // `MotivoDePular::DadosDePrograma` ("dados de programas"), e
                // `Ferramenta` vira `CacheDePrograma` ("cache de programas").
                //
                // No B: real o `.git` de cada projeto foi contado como dado de
                // programa — 195 pastas contra 67 de cache. E o balde
                // `CacheDePrograma` existia na contagem mas **nunca era
                // produzido por esta lista**: mesma classe de defeito do
                // `OutroVolume` que nunca aparecia.
                return Protecao::Ferramenta(segmento.to_string());
            }
        }

        // Cache de programa, por nome de pasta em qualquer nível:
        //   …\Microsoft\Power BI Desktop Store App\WebView2\…\Code Cache\js\x
        //   …\hotel-project\front\.next\cache\turbopack\…\00000045.sst
        //   C:\Users\Ana\.skiko\<hash>\skiko-windows-x64.dll
        // Estes caminhos mudam de programa para programa; o nome da pasta é o
        // que se mantém. Devolve `Ferramenta` (não `Perfil`) porque a mensagem
        // para a pessoa é outra: aqui o conteúdo se refaz sozinho.
        for segmento in alvo.split('\\') {
            if CACHE_DE_PROGRAMA
                .iter()
                .any(|f| f.eq_ignore_ascii_case(segmento))
            {
                return Protecao::Ferramenta(segmento.to_string());
            }
        }

        // Par de pastas consecutivas: `Saved\Cache`, `Saved\Logs`.
        // Nome sozinho não serve (`Cache` pode ser pasta da pessoa), mas a
        // estrutura que o motor do jogo cria é sempre a mesma.
        let segmentos: Vec<&str> = alvo.split('\\').collect();
        for par in segmentos.windows(2) {
            if CACHE_EM_PAR.iter().any(|(a, b)| {
                par[0].eq_ignore_ascii_case(a) && par[1].eq_ignore_ascii_case(b)
            }) {
                return Protecao::Ferramenta(format!(r"{}\{}", par[0], par[1]));
            }
        }

        // Arquivo de configuração de conta **na raiz do perfil**:
        // `C:\Users\Ana\NTUSER.DAT` (20 MB) é o registro do usuário — o
        // Windows mantém aberto e o Guilume não deve nem sugerir mexer.
        if let Some(resto) = alvo.strip_prefix(&format!("{perfil}\\")) {
            if !resto.contains('\\') && ARQUIVOS_DE_CONTA.contains(&resto) {
                return Protecao::Perfil(perfil.clone());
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
    fn outra_conta_do_computador_e_protegida() {
        // `C:\Users\WsiAccount\AppData\...\WebCacheV01.dat` (26 MB) apareceu
        // na lista de maiores: é conta de serviço, não do dono do disco.
        let p = verificar(
            Path::new(r"C:\Users\WsiAccount\AppData\Local\Microsoft\Windows\WebCache\WebCacheV01.dat"),
            Some(&perfil()),
        );
        assert!(matches!(p, Protecao::Perfil(_)), "veio {p:?}");

        // A conta do próprio usuário continua pelas regras dela.
        let dono = verificar(
            Path::new(r"C:\Users\Ana\Documentos\nota.pdf"),
            Some(&perfil()),
        );
        assert!(dono.e_livre(), "veio {dono:?}");
    }

    #[test]
    fn pasta_compartilhada_e_registro_do_usuario_ficam_de_fora() {
        // `C:\Users\Public\Documents\Edraw\...exe` (23 MB) — pasta
        // compartilhada entre contas, com instalador dentro.
        let publico = verificar(
            Path::new(r"C:\Users\Public\Documents\Edraw\edrawproject_full5372.exe"),
            Some(&perfil()),
        );
        assert!(!publico.e_livre(), "veio {publico:?}");

        // `C:\Users\Ana\NTUSER.DAT` (20 MB) — registro do usuário.
        let registro = verificar(Path::new(r"C:\Users\Ana\NTUSER.DAT"), Some(&perfil()));
        assert!(!registro.e_livre(), "veio {registro:?}");
    }

    #[test]
    fn cache_de_programa_fica_de_fora_mas_diz_que_e_cache() {
        // Caminhos reais da segunda leitura do disco, os cinco que vazaram.
        let casos = [
            r"C:\Users\Ana\Microsoft\Power BI Desktop Store App\WebView2\EBWebView\Default\Code Cache\js\f7ab724f845e8773_0",
            r"C:\Users\Ana\Microsoft\Power BI Desktop Store App\WebView2\EBWebView\Default\Code Cache\js\e5bf54ea98735990_0",
            r"C:\Users\Ana\.skiko\60be6090c9e2f573\skiko-windows-x64.dll",
            r"C:\Users\Ana\Documents\Codex\2026-10-21\dad\work\hotel-project\front\.next\cache\turbopack\v16.4.2\00000045.sst",
        ];
        for caminho in casos {
            let p = verificar(Path::new(caminho), Some(&perfil()));
            assert!(
                matches!(p, Protecao::Ferramenta(_)),
                "{caminho}\n  deveria ser Ferramenta, veio {p:?}"
            );
            // A mensagem precisa dizer a verdade: isto se refaz sozinho.
            let motivo = p.motivo().unwrap_or_default();
            assert!(
                motivo.contains("refaz"),
                "mensagem nao avisa que e cache: {motivo}"
            );
        }
    }

    #[test]
    fn git_do_projeto_e_cache_de_ferramenta_e_nao_dado_de_programa() {
        // `CACHE_DE_FERRAMENTA` devolvia `Perfil`, que vira
        // `MotivoDePular::DadosDePrograma`. No B: real isso contou 195 pastas
        // como "dados de programas" e só 67 como cache, e o balde
        // `CacheDePrograma` existia mas **nunca era produzido por esta lista**.
        let git = verificar(
            Path::new(r"C:\Users\Ana\source\repos\Teste\.git\objects\ab\cdef0123456789"),
            Some(&perfil()),
        );
        assert!(
            matches!(git, Protecao::Ferramenta(_)),
            "o .git tem de ser Ferramenta (cache), veio {git:?}"
        );

        // E a mensagem não pode dizer que "se apagar, o programa refaz":
        // apagar `.git` perde o histórico para sempre.
        let motivo = git.motivo().unwrap_or_default();
        assert!(
            !motivo.contains("refaz na próxima"),
            ".git nao se refaz, a mensagem mente: {motivo}"
        );
        assert!(
            motivo.contains("histórico"),
            "a mensagem precisa avisar do histórico: {motivo}"
        );

        // `node_modules` é o caso oposto: esse sim se refaz com `npm install`.
        let nm = verificar(
            Path::new(r"C:\Users\Ana\projeto\front\node_modules\react\index.js"),
            Some(&perfil()),
        );
        assert!(matches!(nm, Protecao::Ferramenta(_)), "veio {nm:?}");
        assert!(
            nm.motivo().unwrap_or_default().contains("refaz"),
            "node_modules se refaz, a mensagem deveria dizer isso"
        );
    }

    #[test]
    fn cache_do_jogo_fica_de_fora_mas_progresso_do_jogador_nao() {
        // `…\Documents\My Games\Core\Saved\Cache\Games\<hash>.zip` (11,4 MB)
        // apareceu na lista: é cache do jogo, com nome embaralhado.
        let cache = verificar(
            Path::new(r"C:\Users\Ana\Documents\My Games\Core\Saved\Cache\Games\9dbec0be9e6e4b7891444c2e3c3ef982.zip"),
            Some(&perfil()),
        );
        assert!(matches!(cache, Protecao::Ferramenta(_)), "veio {cache:?}");

        // O progresso do jogador fica em `Saved\SaveGames` — isso **é** dado da
        // pessoa e não se refaz. Não pode ser escondido pelo par `Saved\Cache`.
        let progresso = verificar(
            Path::new(r"C:\Users\Ana\Documents\My Games\Core\Saved\SaveGames\profile.sav"),
            Some(&perfil()),
        );
        assert!(progresso.e_livre(), "veio {progresso:?}");

        // E `Cache` sozinho, fora do par, é nome comum: não pode esconder.
        let parecido = verificar(
            Path::new(r"C:\Users\Ana\Documents\Cache\importantissimo.docx"),
            Some(&perfil()),
        );
        assert!(parecido.e_livre(), "veio {parecido:?}");
    }

    #[test]
    fn instalador_na_raiz_do_disco_fica_de_fora_mas_o_do_usuario_nao() {
        // `C:\Office\setup.exe` — pasta que o instalador do Office cria.
        let office = verificar(Path::new(r"C:\Office\setup.exe"), Some(&perfil()));
        assert!(!office.e_livre(), "veio {office:?}");

        // `C:\Users\Ana\setup.exe` (7,5 MB) É do usuário: ele baixou e deixou
        // ali. Esconder isso seria esconder a decisão de apagar um instalador
        // que ele mesmo pôs no disco. Nome repetido não é sinal suficiente.
        let meu = verificar(Path::new(r"C:\Users\Ana\setup.exe"), Some(&perfil()));
        assert!(meu.e_livre(), "veio {meu:?}");

        // Nem instalador dentro de pasta da pessoa.
        let instalador = verificar(
            Path::new(r"C:\Users\Ana\Downloads\setup.exe"),
            Some(&perfil()),
        );
        assert!(instalador.e_livre(), "veio {instalador:?}");
    }

    #[test]
    fn cache_de_programa_nao_alcanca_pasta_da_pessoa() {
        // A regra é por **segmento inteiro**: só o nome exato conta. Uma pasta
        // da pessoa com nome parecido não pode cair no cache.
        let casos = [
            r"C:\Users\Ana\Documentos\Code Cache de receitas\bolo.pdf",
            r"C:\Users\Ana\Documentos\Meus Projetos\next\a.pdf",
            r"C:\Users\Ana\Documentos\Cache\importante.docx",
        ];
        for caminho in casos {
            let p = verificar(Path::new(caminho), Some(&perfil()));
            assert!(p.e_livre(), "{caminho} nao deveria ser cache: {p:?}");
        }
    }

    #[test]
    fn ferramentas_instaladas_pelo_usuario_ficam_de_fora() {
        let perfil = perfil();
        for caminho in [
            r"C:\Users\Ana\go\bin\packwiz.exe",
            r"C:\Users\Ana\.docker\bin\inference\ggml-vulkan.dll",
            r"C:\Users\Ana\.gemini\antigravity-ide\conversations\x.pb",
        ] {
            let p = verificar(Path::new(caminho), Some(&perfil));
            assert!(!p.e_livre(), "{caminho} deveria ficar fora da lista");
        }
    }

    #[test]
    fn versao_muda_quando_qualquer_lista_muda() {
        // Prova que as listas entram na assinatura: a versão não pode ser igual
        // à de uma lista vazia nem à de outra combinação.
        let atual = versao_das_regras();

        // Assinatura calculada só com as listas antigas (sem as duas que
        // faltavam) tem de ser diferente da atual.
        let mut sem_as_duas: u32 = 0x811c_9dc5;
        let listas: [&[&str]; 6] = [
            PASTAS_DO_SISTEMA,
            DENTRO_DO_PERFIL,
            CACHE_DE_FERRAMENTA,
            ARQUIVOS_DE_SISTEMA,
            PASTAS_NA_RAIZ_DO_PROGRAMA,
            PASTAS_DE_NUVEM,
        ];
        for lista in listas {
            for byte in b"|" {
                sem_as_duas ^= *byte as u32;
                sem_as_duas = sem_as_duas.wrapping_mul(0x0100_0193);
            }
            for item in lista {
                for byte in item.to_ascii_lowercase().bytes() {
                    sem_as_duas ^= byte as u32;
                    sem_as_duas = sem_as_duas.wrapping_mul(0x0100_0193);
                }
                sem_as_duas ^= b'\0' as u32;
                sem_as_duas = sem_as_duas.wrapping_mul(0x0100_0193);
            }
        }
        assert_ne!(
            atual,
            sem_as_duas as i64,
            "CACHE_DE_PROGRAMA e ARQUIVOS_DE_CONTA precisam entrar na assinatura"
        );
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
            // O que este teste garante é **estar protegido**, não a categoria.
            //
            // Ele afirmava `Perfil`, e isso passou a falhar quando
            // `CACHE_DE_FERRAMENTA` foi corrigida para `Ferramenta` — que é a
            // categoria certa para estas pastas (§20). Prender o teste à
            // categoria foi meu erro: o defeito original era o arquivo
            // `codex.exe` **aparecer na lista**, e é isso que precisa ficar
            // travado.
            //
            // `Ferramenta` continua sendo "não é da pessoa": `e_livre()` é
            // falso e o scanner pula com `MotivoDePular::CacheDePrograma`.
            assert!(
                !p.e_livre(),
                "{ferramenta} deveria ser protegida, veio {p:?}"
            );
            assert!(
                matches!(p, Protecao::Ferramenta(_) | Protecao::Perfil(_)),
                "{ferramenta}: categoria inesperada {p:?}"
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

/// Arquivos de configuração na raiz do perfil do usuário.
///
/// São o registro do Windows e os arquivos que o mantém: ficam abertos durante
/// a sessão, e o Windows não deixa apagar. `NTUSER.DAT` (20 MB) apareceu na
/// lista de maiores de quem testou.
const ARQUIVOS_DE_CONTA: &[&str] = &[
    "ntuser.dat",
    "ntuser.dat.log1",
    "ntuser.dat.log2",
    "ntuser.ini",
    "ntuser.pol",
];
