//! `guilume` — a linha de comando.
//!
//! Existe para três coisas, nesta ordem de importância:
//!
//! 1. **diagnóstico**: quando a janela não abre, o `guilume diagnosticar` diz
//!    o que está acontecendo sem precisar de suporte;
//! 2. **automação**: agendar a leitura dos discos de madrugada;
//! 3. **desenvolvimento**: exercitar banco e discos sem abrir a interface.
//!
//! ```text
//! guilume volumes            # lista os discos
//! guilume ler C:             # lê o disco e guarda no banco
//! guilume maiores C:         # os 20 maiores arquivos
//! guilume buscar nota        # procura pelo nome
//! guilume abrir C: 3         # abre no Explorer o 3º de "maiores"
//! guilume diagnosticar       # onde ficam os dados, estado do banco
//! guilume assuntos           # lista os assuntos criados
//! ```
//!
//! Toda saída é em português e pensada para ser lida por uma pessoa — não é
//! um formato de máquina. Quem precisar de máquina usa a API do daemon (Etapa 4).

#![forbid(unsafe_code)]

use gl_core::{format_size, Result};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("ajuda");

    let resultado = match comando {
        "volumes" | "discos" => volumes(),
        "ler" | "scan" => ler(args.get(1).map(String::as_str).unwrap_or("")),
        "maiores" | "grandes" => {
            // `guilume maiores C: 20 tudo` inclui o que está em pasta
            // protegida (pagefile.sys, cache de editor…).
            let tudo = args.iter().any(|a| a == "tudo" || a == "--tudo");
            maiores(
                args.get(1).map(String::as_str).unwrap_or("C:"),
                args
                    .get(2)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(20),
                tudo,
            )
        }
        "pastas" | "espaco" => pastas(
            args.get(1).map(String::as_str).unwrap_or("C:"),
            args.get(2).and_then(|v| v.parse::<usize>().ok()).unwrap_or(20),
        ),
        "buscar" | "procurar" => buscar(
            &args.get(1..).map(|a| a.join(" ")).unwrap_or_default(),
        ),
        "abrir" | "open" => abrir(
            args.get(1).map(String::as_str).unwrap_or("C:"),
            args.get(2).and_then(|v| v.parse::<usize>().ok()).unwrap_or(1),
            args.iter().any(|a| a == "tudo" || a == "--tudo"),
        ),
        "retrato" | "snapshot" => retrato(
            args.get(1).map(String::as_str).unwrap_or("C:"),
            args.get(2).map(String::as_str),
        ),
        "diagnosticar" | "doctor" => diagnosticar(),
        "assuntos" => assuntos(),
        "ajuda" | "-h" | "--help" | "help" => {
            ajuda();
            Ok(())
        }
        outro => {
            eprintln!("Não conheço o comando \"{outro}\".\n");
            ajuda();
            return ExitCode::from(2);
        }
    };

    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", e.user_message());
            ExitCode::FAILURE
        }
    }
}

/// Texto do `ajuda`. Fica fora da função para o teste poder ler.
const AJUDA: &str = "Guilume — o guia dos seus arquivos\n\
         \n\
         Uso: guilume <comando>\n\
         \n\
         Comandos:\n\
         \x20\x20volumes               lista os discos e pendrives conectados\n\
         \x20\x20ler C:                lê o disco e guarda o inventário\n\
         \x20\x20maiores C: [n]        os n maiores arquivos do disco (20 por padrão)\n\
         \x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20\x20acrescente \"tudo\" para incluir pastas do sistema\n\
         \x20\x20pastas C: [n]         as n pastas que mais ocupam espaço\n\
         \x20\x20buscar <texto>        procura arquivos pelo nome\n\
         \x20\x20abrir C: [n]          abre no Explorer o n-ésimo de \"maiores\"\n\
         \x20\x20assuntos              lista os assuntos criados\n\
         \x20\x20retrato C: [arquivo]  salva o que há no disco para a janela abrir\n\
         \x20\x20diagnosticar          onde ficam os dados e o estado do banco\n\
         \x20\x20ajuda                 mostra esta mensagem\n\
         \n\
         A interface gráfica abre pelo atalho do Guilume no menu Iniciar.";

fn ajuda() {
    println!("{AJUDA}");
}

fn volumes() -> Result<()> {
    let lista = gl_platform::listar();

    if lista.is_empty() {
        println!("Nenhum disco encontrado.");
        return Ok(());
    }

    let mut db = abrir_banco()?;
    db.salvar_volumes(&lista)?;

    println!("Discos conectados\n");
    for v in &lista {
        println!(
            "  {}  ({})\n     {} de {} livres · {} · {}",
            v.nome_exibicao(),
            v.kind.label(),
            format_size(v.livre),
            format_size(v.total),
            v.filesystem.label(),
            format_size(v.usado()),
        );
        if !v.online {
            println!("     (não está conectado agora)");
        }
    }
    println!("\n{} disco(s).", lista.len());
    Ok(())
}

fn diagnosticar() -> Result<()> {
    println!("Guilume {}\n", env!("CARGO_PKG_VERSION"));

    println!("  Dados         {}", gl_platform::paths::pasta_dados().display());

    match gl_platform::paths::banco() {
        Ok(caminho) => {
            let existe = caminho.exists();
            println!(
                "  Banco         {} ({})",
                caminho.display(),
                if existe { "existente" } else { "será criado" }
            );
            let db = gl_store::Db::abrir_em(&caminho)?;
            println!(
                "  Versão        {} · {} em disco",
                db.versao_esquema()?,
                format_size(db.tamanho_em_disco())
            );
            println!("  Discos        {} conhecidos", db.volumes()?.len());
            println!("  Assuntos      {} criados", db.assuntos()?.len());

            // Números que explicam o tamanho do banco. Um banco grande não é
            // erro — é o preço de responder em milissegundos —, mas quem
            // apaga e relê o disco quer saber o que está ocupando.
            let total: i64 = db.contar_arquivos_total()?;
            println!("  Inventário    {} arquivos indexados", milhar(total as u64));
            if total > 0 {
                println!(
                    "  Média         {} bytes por arquivo",
                    db.tamanho_em_disco() / total.max(1) as u64
                );
            }
            // Aviso útil: se as regras mudaram desde a última leitura, as
            // listas usam classificação velha. Não reclassificamos aqui (seria
            // varredura de 315 mil linhas por diagnóstico); só dizemos o que
            // fazer.
            // Corrige na hora em vez de pedir para reler o disco: são 315 mil
            // linhas, uma coluna, alguns décimos de segundo — muito menos que
            // os 87 s de uma leitura completa.
            let corrigidos = db.atualizar_protecao_se_preciso()?;
            if corrigidos > 0 {
                println!(
                    "  Índice        {corrigidos} arquivo(s) reclassificados com as regras atuais"
                );
            }

            // Abrir o banco não prova que ele aceita gravação — e a leitura
            // do disco falha exatamente na **primeira gravação**. Antes isto
            // só era descoberto rodando `ler`, e a mensagem de erro engolia a
            // causa. Aqui a gravação é testada de propósito, com uma marca que
            // não mexe em dado nenhum.
            match db.testar_gravacao() {
                Ok(()) => println!("  Gravação      ok"),
                Err(e) => println!("  Gravação      FALHOU: {e}"),
            }

            let compactado = db.compactar()?;
            if compactado > 0 {
                println!("  Compactado    {} liberados agora", format_size(compactado));
            }
        }
        Err(e) => println!("  Banco         não foi possível preparar: {e}"),
    }

    let protegidas = gl_platform::protected::verificar(
        std::path::Path::new(r"C:\Windows\System32"),
        gl_platform::protected::pasta_do_usuario().as_deref(),
    );
    println!(
        "  Proteção      {}",
        if protegidas.e_livre() {
            "ATENÇÃO: pastas do sistema não estão protegidas"
        } else {
            "pastas do sistema protegidas"
        }
    );

    println!("\nSe algo aqui parecer errado, copie esta saída ao pedir ajuda.");
    Ok(())
}

fn assuntos() -> Result<()> {
    let db = abrir_banco()?;
    let lista = db.assuntos()?;

    if lista.is_empty() {
        println!("Nenhum assunto criado ainda. Crie o primeiro na janela do Guilume.");
        return Ok(());
    }

    let contagens = db.contagem_por_assunto()?;
    let total_de = |id: i64| -> i64 {
        contagens
            .iter()
            .find(|(assunto, _)| *assunto == id)
            .map(|(_, n)| *n)
            .unwrap_or(0)
    };

    println!("Assuntos\n");
    for a in lista {
        let total = total_de(a.id);
        println!(
            "  {} {:<28} {} · {} arquivo(s){}",
            a.cor.to_hex(),
            a.nome,
            a.icone,
            total,
            if a.padrao { " · principal" } else { "" }
        );
    }
    Ok(())
}

/// A conta que fecha o disco: quanto está usado e quanto disso o Guilume sabe
/// explicar.
///
/// Fica aqui, separada da impressão, por dois motivos: dá para testar sem
/// Windows e sem banco, e obriga a nomear o que é cada número. A versão que eu
/// escrevi à mão no meio do `ler` errou por 265 GB porque misturou "usado" com
/// "total".
struct ContaDoDisco {
    /// `total − livre`. É o que o disco tem ocupado, incluindo o que não é
    /// arquivo (MFT, metadados).
    usado: u64,
    /// Índice + o que ficou fora da leitura mas foi medido.
    explicado: u64,
}

fn conta_do_disco(total: u64, livre: u64, indexado: u64, barrado: u64) -> ContaDoDisco {
    ContaDoDisco {
        usado: total.saturating_sub(livre),
        explicado: indexado.saturating_add(barrado),
    }
}

fn ler(letra: &str) -> Result<()> {
    if letra.is_empty() {
        println!("Diga qual disco ler. Exemplo: guilume ler C:");
        return Ok(());
    }

    let mut db = abrir_banco()?;
    let inicio = std::time::Instant::now();
    let mut ultimo_aviso = std::time::Instant::now();

    // Cada aviso é uma linha própria, de 5 em 5 segundos.
    //
    // A primeira versão reescrevia a mesma linha com `\r` e preenchia até 100
    // colunas. Quando o texto passava da largura do console, o Windows
    // quebrava a linha e saía aquela sopa de números e caminhos. Uma linha por
    // aviso é mais simples e sempre legível — inclusive quando a saída vai para
    // um arquivo de log.
    println!("Lendo {letra}… (Ctrl+C interrompe sem estragar nada)");
    let resultado = gl_scanner::ler_disco(&mut db, letra, gl_scanner::Filtro::default(), |p| {
        if ultimo_aviso.elapsed() >= std::time::Duration::from_secs(5) {
            ultimo_aviso = std::time::Instant::now();
            println!("  {}", p.resumo_curto());
        }
    })?;

    // A leitura passada pode ter visto arquivos que não existem mais. Sem esta
    // limpeza eles ficam na tabela para sempre e continuam somando: apagar 5 GB
    // e reler o disco não devolvia os 5 GB ao número.
    //
    // Só chega aqui quem percorreu o disco inteiro. Uma leitura interrompida
    // com Ctrl+C sai pelo `?` acima e não apaga nada — o que faltou aparecer
    // seria contado como apagado.
    let (foram_arquivos, foram_pastas) = db.apagar_nao_vistos(resultado.volume_id, resultado.comecou_em)?;

    // A classificação de proteção é gravada arquivo por arquivo. Aproveitamos
    // que o índice acabou de ser reescrito para conferir com as regras do
    // programa atual — aqui a varredura é de graça; em consulta, não seria.
    let mudancas = db.reclassificar_protecao()?;

    println!(
        "Disco {} lido em {} segundos.",
        resultado.letra,
        inicio.elapsed().as_secs().max(1)
    );
    println!(
        "  {} arquivos · {} · {} pastas",
        milhar(resultado.gravados),
        format_size(resultado.resultado.bytes),
        milhar(resultado.resultado.pastas),
    );

    if foram_arquivos > 0 || foram_pastas > 0 {
        // Duas causas diferentes para o mesmo efeito, e a primeira versão
        // dizia só a segunda:
        //
        //   * o arquivo foi apagado do disco;
        //   * o arquivo continua lá, mas deixou de estar ao alcance da leitura
        //     (regra nova passou a barrar `AppData`, por exemplo).
        //
        // Numa releitura depois de mexer nas regras, a segunda domina — e
        // "307.644 arquivos saíram do disco" assusta sem motivo: eles estão
        // todos lá. A mensagem separa as duas.
        println!(
            "  {} arquivo(s) e {} pasta(s) saíram do índice desde a última leitura",
            milhar(foram_arquivos),
            milhar(foram_pastas)
        );
        if !resultado.resultado.puladas.is_empty() {
            println!(
                "  (inclui o que continua no disco mas passou a ficar fora do alcance\n\
                 \x20 da leitura: veja as pastas puladas abaixo)"
            );
        }
    }

    // O que ficou de fora, com tamanho. Contar pastas não respondia a
    // pergunta que a pessoa realmente faz: "os 200 GB que faltam estão onde?"
    let pulados = &resultado.resultado.bytes_pulados;
    if !pulados.is_empty() {
        println!("\n  Fora da leitura:");
        for (motivo, bytes) in pulados {
            println!("    {:>10}  {}", format_size(*bytes), motivo.descricao());
        }
        let medido: u64 = pulados.iter().map(|(_, b)| b).sum();
        println!("    {:>10}  no total", format_size(medido));

        // Pasta acima do limite não entra na soma. Dizer isso é obrigatório:
        // sem esta linha, `C:\Windows` (42 GB) desaparecia e "pastas do
        // sistema: 208 MB" parecia o total das pastas do sistema.
        let grandes = &resultado.resultado.grandes_sem_medida;
        for (motivo, quantas) in grandes {
            println!(
                "               {quantas} pasta(s) grande(s) demais para medir ({})",
                motivo.descricao()
            );
        }
        if !grandes.is_empty() {
            println!("               — e é aí que está a maior parte do espaço");
        }
    }

    // A conta que fecha o disco.
    //
    // "667,2 GB lidos" e "28 GB fora da leitura" não respondem a pergunta
    // óbvia: o disco tem quanto? No B: real eu tentei fechar a conta à mão e
    // errei por 265 GB — chamei 1 TB de 1024 GB quando o Windows reporta 1000,
    // e tratei "usado" como se o livre já estivesse descontado. O número
    // absurdo passou uma tarde inteira como "espaço sem explicação".
    //
    // A conta certa: usado = total − livre. Indexado + barrado + resto = usado.
    // Se `resto` é uma fração pequena, está tudo explicado. Se é grande, o
    // Guilume está deixando espaço sem medir — e é isso que a linha diz.
    if let Some(disco) = db.volume_por_letra(&resultado.letra)? {
        if disco.total > 0 {
            let barrado: u64 = pulados.iter().map(|(_, b)| b).sum();
            let conta = conta_do_disco(
                disco.total,
                disco.livre,
                resultado.resultado.bytes,
                barrado,
            );
            let usado = conta.usado;
            let explicado = conta.explicado;
            println!("\n  A conta do disco:");
            println!("    {:>10}  usado de {}", format_size(usado), format_size(disco.total));
            println!("    {:>10}  está no índice", format_size(resultado.resultado.bytes));
            println!("    {:>10}  ficou fora da leitura, medido", format_size(barrado));

            if usado > explicado {
                let resto = usado - explicado;
                let porcento = resto as f64 * 100.0 / usado as f64;
                println!(
                    "    {:>10}  sem explicação ({porcento:.1}% do usado)",
                    format_size(resto)
                );
                // Só vale comentar quando o buraco é grande. Abaixo de 2% são
                // clusters, MFT e arredondamento: acusar isso como defeito
                // faria o usuário caçar um problema que não existe.
                if porcento > 2.0 {
                    println!(
                        "               mais que 2%: alguma pasta ficou grande demais para medir"
                    );
                    if !resultado.resultado.grandes_sem_medida.is_empty() {
                        println!("               (é o caso: veja as pastas sem medida acima)");
                    }
                }
            } else if explicado > usado {
                // Comprime/sparse: a soma dos tamanhos lógicos passa do espaço
                // ocupado. Não é erro, mas sem esta linha o `resto` negativo
                // viraria zero silencioso.
                println!(
                    "    {:>10}  a mais que o usado (arquivos comprimidos ou esparsos)",
                    format_size(explicado - usado)
                );
            }
        }
    }

    for (motivo, quantidade) in &resultado.resultado.puladas {
        println!(
            "  {quantidade} pasta(s) não entraram ({})",
            motivo.descricao()
        );
    }
    if !resultado.resultado.puladas.is_empty() {
        println!("\n  Isso é esperado: são pastas que o Guilume não mexe.");
    }
    if mudancas > 0 {
        println!(
            "  {mudancas} arquivo(s) mudaram de situação com as regras atuais (pastas do sistema, cache de ferramenta)."
        );
    }

    println!("\nJá dá para consultar: guilume maiores {} · guilume buscar <texto>", resultado.letra);
    Ok(())
}

fn maiores(letra: &str, quantos: usize, tudo: bool) -> Result<()> {
    let db = abrir_banco()?;
    let letra = gl_scanner::normalizar_letra(letra)?;
    let Some(disco) = db.volume_por_letra(&letra)? else {
        println!("O disco {letra} ainda não foi lido. Rode: guilume ler {letra}");
        return Ok(());
    };

    // Uma vez só, quando as regras mudaram desde a leitura (ver
    // `atualizar_protecao_se_preciso`). Depois disso, de graça.
    let corrigidos = db.atualizar_protecao_se_preciso()?;
    if corrigidos > 0 {
        println!("  ({corrigidos} arquivo(s) reclassificados com as regras atuais)\n");
    }

    let lista = db.maiores(disco.id.0, None, 0, quantos, tudo)?;
    if lista.is_empty() {
        println!(
            "Nenhum arquivo guardado para {letra}. Rode: guilume ler {letra}"
        );
        return Ok(());
    }

    println!("Maiores arquivos de {letra}\n");
    if !tudo {
        println!("  (arquivos em pastas do sistema ficam de fora — use \"tudo\" para vê-los)\n");
    }
    for (i, a) in lista.iter().enumerate() {
        println!(
            "  {:>2}. {:>9}  {}",
            i + 1,
            format_size(a.tamanho),
            a.nome
        );
        println!("      {}", a.caminho.display());
    }
    Ok(())
}

/// Abre no Explorer o arquivo de número `n` da lista de `maiores`.
///
/// Este é o primeiro comando do Guilume que **faz** alguma coisa no disco em
/// vez de só ler. Ele não apaga nem move: abre a pasta com o arquivo
/// selecionado e devolve o controle. É de propósito — a passagem
/// *índice → caminho real* precisa estar provada antes de qualquer ação
/// destrutiva existir, e aqui ela se prova sem risco nenhum.
///
/// O número é o mesmo que `guilume maiores` mostra, para a pessoa poder ler a
/// lista e pedir um item sem copiar caminho à mão.
fn abrir(letra: &str, numero: usize, tudo: bool) -> Result<()> {
    let db = abrir_banco()?;
    let letra = gl_scanner::normalizar_letra(letra)?;
    let Some(disco) = db.volume_por_letra(&letra)? else {
        println!("O disco {letra} ainda não foi lido. Rode: guilume ler {letra}");
        return Ok(());
    };

    db.atualizar_protecao_se_preciso()?;

    // A mesma lista que `maiores` mostra, com o mesmo filtro: se o número não
    // batesse, a pessoa pediria o item 3 e abriria outro arquivo. Lista
    // diferente de lista é a pior forma de errar.
    // `saturating_sub(1)` aqui seria um defeito silencioso: com `n = 0` ele
    // devolve 0, e `guilume abrir C: 0` abriria o **primeiro** arquivo como se
    // a pessoa tivesse pedido. Zero não é item nenhum, então é erro de uso.
    let Some(indice) = numero.checked_sub(1) else {
        println!(
            "A posição começa em 1. \"guilume maiores {letra}\" mostra a lista numerada."
        );
        return Ok(());
    };

    let lista = db.maiores(disco.id.0, None, 0, numero, tudo)?;
    let Some(arquivo) = lista.get(indice) else {
        println!(
            "Não há {}º arquivo em {letra}. Rode \"guilume maiores {letra}\" para ver a lista.",
            numero
        );
        return Ok(());
    };

    println!("{}  {}", format_size(arquivo.tamanho), arquivo.nome);
    println!("  {}", arquivo.caminho.display());

    // O caminho vem do **banco**, e o banco pode ter dias. Quem confere se ele
    // ainda existe é o `gl-platform`, num lugar só: a mesma checagem serve
    // para qualquer ação futura (mover, mandar para a lixeira).
    gl_platform::abrir::abrir_no_explorer(&arquivo.caminho)?;
    Ok(())
}

/// Quantos níveis de recuo uma pasta merece **dentro da lista que está sendo
/// mostrada**.
///
/// A versão anterior usava `profundidade − nível_base`, ou seja, a distância
/// até a raiz do **disco**. Numa lista truncada isso mente: `B:\GAMEPASS\…`
/// saía com um nível de recuo e aparecia logo abaixo de `SteamLibrary`, como se
/// fosse filha dela. Não é — o pai `GAMEPASS` simplesmente não estava entre as
/// 15 maiores.
///
/// A conta certa é sobre a lista: conta quantos ancestrais **aparecem** nela. Se
/// o pai não aparece, a pasta é raiz da árvore mostrada e não recua. Assim o
/// recuo nunca sugere uma relação que a lista não mostra.
///
/// Recebe o conjunto dos caminhos mostrados e devolve o recuo; é função pura
/// para poder ser testada sem banco e sem disco.
fn recuo_no_mostrado(caminho: &str, mostrados: &std::collections::HashSet<String>) -> usize {
    let mut nivel = 0;
    let mut atual = caminho.to_string();
    while let Some(pai) = pasta_acima(&atual) {
        if mostrados.contains(&pai) {
            nivel += 1;
            atual = pai;
        } else {
            // Pai ausente interrompe: o que estiver acima dele também não está
            // sendo mostrado, e continuar subindo inventaria níveis.
            break;
        }
    }
    // Teto só para o texto não virar uma escada: a árvore real do Windows tem
    // caminhos de 8, 10 níveis, e a lista mostra 15 linhas.
    nivel.min(6)
}

fn pastas(letra: &str, quantas: usize) -> Result<()> {
    let db = abrir_banco()?;
    let letra = gl_scanner::normalizar_letra(letra)?;
    let Some(disco) = db.volume_por_letra(&letra)? else {
        println!("O disco {letra} ainda não foi lido. Rode: guilume ler {letra}");
        return Ok(());
    };

    // Calculado agora, dos arquivos já guardados — não depende de a leitura
    // ter preenchido a tabela `pastas` (quem leu o disco com uma versão
    // anterior não tem nada lá).
    //
    // O banco dá o que está **direto** em cada pasta. A pergunta da pessoa
    // inclui as subpastas, e é o `soma_da_arvore` abaixo que faz essa conta.
    db.atualizar_protecao_se_preciso()?;
    let arvore = db.pastas_calculadas(disco.id.0)?;
    if arvore.is_empty() {
        println!(
            "Nenhum arquivo guardado para {letra}. Rode: guilume ler {letra}"
        );
        return Ok(());
    }

    let somas = soma_da_arvore(&arvore);

    // Mostrar as 15 maiores pastas como lista solta esconde a estrutura: numa
    // árvore, `Warface` (1,2 GB) e `Warface\modelscache` (1,2 GB) são a mesma
    // coisa duas vezes, porque quase todo o conteúdo está em `modelscache`.
    //
    // A solução não é suprimir a filha: é mostrar a **hierarquia**, com o
    // tamanho da pasta inteira e quanto dela está no maior filho. Aí a leitura
    // é "isso aqui ocupa 1,2 GB, e quase tudo está ali dentro".
    let mut filhos_por_pai: std::collections::HashMap<String, Vec<(String, u64)>> =
        std::collections::HashMap::new();
    for pasta in &arvore {
        if let Some(pai) = pasta_acima(&pasta.caminho) {
            let total = somas
                .get(&pasta.caminho)
                .map(|v| v.0)
                .unwrap_or(pasta.bytes);
            filhos_por_pai
                .entry(pai)
                .or_default()
                .push((pasta.caminho.clone(), total));
        }
    }

    let mut lista: Vec<(String, u64, i64)> = arvore
        .iter()
        .map(|p| {
            let (bytes, arquivos) = somas
                .get(&p.caminho)
                .copied()
                .unwrap_or((p.bytes, p.arquivos));
            (p.caminho.clone(), bytes, arquivos)
        })
        .collect();

    lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    lista.truncate(quantas);

    // O recuo é medido contra a lista, não contra o disco — ver
    // `recuo_no_mostrado` para o motivo.
    let mostrados: std::collections::HashSet<String> =
        lista.iter().map(|(c, _, _)| c.clone()).collect();

    // O total das pastas de primeiro nível tem de bater com o índice. Se não
    // bate, a lista está incompleta — e a pessoa precisa saber disso antes de
    // decidir o que apagar com base nela.
    //
    // Mesma lição do §21: eu tinha os dois números e não os confrontava.
    // `pasta_acima(r"B:\Downloads")` devolve `None` (a barra está no índice 2,
    // e a função recusa posição ≤ 2 para não devolver `B:` como se fosse
    // pasta). Filtrar por `pasta_acima(..) == Some("B:")` daria **zero sempre**
    // — e o `if total_da_raiz > 0` abaixo esconderia o erro por completo.
    //
    // Pastas de primeiro nível são as que têm exatamente uma barra, o que é a
    // mesma definição que `montar_arvore` usa para pendurar na raiz.
    let total_da_raiz: u64 = somas
        .iter()
        .filter(|(caminho, _)| caminho.matches('\\').count() == 1)
        .map(|(_, (bytes, _))| *bytes)
        .sum();

    println!("Pastas que mais ocupam espaço em {letra}\n");
    for (i, (caminho, bytes, arquivos)) in lista.iter().enumerate() {
        let profundidade = recuo_no_mostrado(caminho, &mostrados);
        println!(
            "  {:>2}. {:>9}  {}{}",
            i + 1,
            format_size(*bytes),
            "  ".repeat(profundidade.min(6)),
            nome_da_pasta(caminho)
        );
        println!(
            "      {}{} arquivo(s)",
            caminho,
            if *arquivos > 0 {
                format!(" · {}", milhar(*arquivos as u64))
            } else {
                String::new()
            }
        );

        // Onde está o peso dentro dela: o maior filho, quando representa a
        // maior parte do total.
        if let Some(filhos) = filhos_por_pai.get(caminho) {
            if let Some((maior, tamanho)) = filhos.iter().max_by_key(|(_, t)| *t) {
                if *bytes > 0 && *tamanho * 2 >= *bytes {
                    let percentual = *tamanho as f64 * 100.0 / *bytes as f64;
                    let nome = nome_da_pasta(maior);
                    // Nome técnico (`B025592`, `WT6A_INF`) não diz nada sozinho:
                    // aí mostra o caminho completo, que ao menos situa.
                    if nome_explica(&nome) {
                        println!("      → {percentual:.0}% disso está em {nome}");
                    } else {
                        println!("      → {percentual:.0}% disso está em:");
                        println!("          {maior}");
                    }
                }
            }
        }
        println!();
    }

    if total_da_raiz > 0 {
        println!(
            "  {:>9}  é o que as pastas de {letra} somam (o disco inteiro)",
            format_size(total_da_raiz)
        );
        println!("             as {quantas} acima são as maiores; o resto está nas menores");
    }
    Ok(())
}

/// `true` quando o nome da pasta já diz o que ela é para quem lê.
///
/// `Videos`, `Documentos` e `modelscache` dizem. `B025592` e `WT6A_INF` são
/// códigos de instalador — para esses, o caminho completo informa mais.
///
/// O critério é grosseiro de propósito: um nome "explica" quando tem vogal,
/// minúscula e menos de 40% de dígitos. Um `a2v2` cai no caminho completo, o
/// que é aceitável — errar mostrando mais informação é melhor que errar
/// mostrando menos.
fn nome_explica(nome: &str) -> bool {
    let letras = nome.chars().filter(|c| c.is_alphabetic()).count();
    let digitos = nome.chars().filter(|c| c.is_ascii_digit()).count();
    let tem_vogal = nome.chars().any(|c| "aeiouAEIOU".contains(c));
    let tem_minuscula = nome.chars().any(|c| c.is_lowercase());
    let proporcao_digitos = digitos as f64 / (letras + digitos).max(1) as f64;

    tem_vogal && tem_minuscula && proporcao_digitos < 0.4
}

/// `C:\Users\Ana\Videos` → `Videos`.
fn nome_da_pasta(caminho: &str) -> &str {
    caminho.rsplit('\\').next().unwrap_or(caminho)
}

/// Soma a árvore: cada pasta recebe os bytes e a contagem dela **mais** os das
/// subpastas.
///
/// A lista chega ordenada por caminho, e ordem alfabética de caminho garante
/// que a pasta aparece **antes** das filhas. Percorrendo de
/// trás para frente, cada pasta já está com o total fechado quando chega a vez
/// de somar na pasta acima — uma passada só, sem recursão e sem consulta ao
/// banco por pasta.
fn soma_da_arvore(
    arvore: &[gl_store::PastaGrande],
) -> std::collections::HashMap<String, (u64, i64)> {
    let mut somas: std::collections::HashMap<String, (u64, i64)> = arvore
        .iter()
        .map(|p| (p.caminho.clone(), (p.bytes, p.arquivos)))
        .collect();

    // Além das pastas com arquivo direto, a soma precisa conhecer as pastas
    // que **só têm subpastas**. `pastas_calculadas` devolve apenas as que têm
    // arquivo diretamente dentro, e a versão anterior fazia
    //
    //     if let Some(entrada) = somas.get_mut(&pai) { … }
    //
    // engolindo em silêncio toda filha cujo pai não estivesse na lista. O
    // resultado: a soma de uma pasta-mãe ficava **menor que a de uma filha**,
    // e o total das pastas da raiz ficava menor que o disco.
    //
    // Encontrado no B: real — `B:\Arquivos` (17,1 GB) aparecia menor que
    // `B:\Arquivos\Videos` (29,7 GB), e a saída imprimia "173% disso está em
    // Videos". Um percentual acima de 100 é impossível e foi o único sinal
    // visível.
    //
    // Agora toda pasta ancestral entra em `somas` com zero, mesmo sem arquivo
    // direto. Pasta sem arquivo nenhum aparece com 0 GB — o que é verdade.
    for pasta in arvore {
        let mut atual = pasta.caminho.clone();
        while let Some(pai) = pasta_acima(&atual) {
            somas.entry(pai.clone()).or_insert((0, 0));
            atual = pai;
        }
    }

    // A ORDEM não é o defeito — a lista de entrada já vem ordenada por
    // tamanho, e `rev()` põe as menores primeiro, o que por acaso é a ordem
    // certa na maioria dos casos. Simulei 20.000 combinações e a ordem nunca
    // mudou o resultado.
    //
    // Ordenar por profundidade fica assim mesmo, porque é a ordem **provada**
    // certa (toda descendente já somada antes de a mãe ser processada) e não
    // depende de acidente. Custa um `sort` sobre umas dezenas de milhares de
    // pastas.
    //
    // O defeito de verdade está logo acima: pasta que só tem subpastas não
    // entrava em `somas`.
    // A iteração é sobre `somas`, não sobre `arvore`.
    //
    // Foi o primeiro teste desta correção que apontou o erro: as pastas
    // ancestrais criadas pelo bloco acima **não estavam em `arvore`**, então o
    // laço que percorria a árvore nunca as visitava, e o avô ficava em zero.
    // `B:\Projetos` recebia `B:\Projetos\Ragnarok`, mas `B:\Projetos` não
    // era visitado, porque não tem arquivo direto.
    let mut ordem: Vec<String> = somas.keys().cloned().collect();
    ordem.sort_by(|a, b| {
        profundidade(b)
            .cmp(&profundidade(a))
            .then_with(|| b.cmp(a))
    });

    for caminho in ordem {
        let Some(pai) = pasta_acima(&caminho) else {
            continue;
        };
        let Some((bytes, arquivos)) = somas.get(&caminho).copied() else {
            continue;
        };
        if let Some(entrada) = somas.get_mut(&pai) {
            entrada.0 += bytes;
            entrada.1 += arquivos;
        }
    }
    somas
}

/// Quantos `\` o caminho tem: `C:\a` → 1, `C:\a\b` → 2.
fn profundidade(caminho: &str) -> usize {
    caminho.matches('\\').count()
}

/// A pasta imediatamente acima (`C:\a\b` → `C:\a`).
///
/// `None` quando o pai seria a raiz do disco (`C:`), que não é pasta.
fn pasta_acima(caminho: &str) -> Option<String> {
    let posicao = caminho.rfind('\\')?;
    if posicao <= 2 {
        return None;
    }
    Some(caminho[..posicao].to_string())
}

fn buscar(termo: &str) -> Result<()> {
    if termo.trim().is_empty() {
        println!("O que você procura? Exemplo: guilume buscar nota fiscal");
        return Ok(());
    }

    let db = abrir_banco()?;
    let achados = db.buscar(termo, None, 50)?;

    if achados.is_empty() {
        println!("Nada encontrado com \"{termo}\".");
        println!("Se o disco ainda não foi lido: guilume ler C:");
        return Ok(());
    }

    println!("{} arquivo(s) com \"{termo}\"\n", achados.len());
    for a in &achados {
        println!("  {:>9}  {}", format_size(a.tamanho), a.nome);
        println!("            {}", a.caminho.display());
    }
    if achados.len() == 50 {
        println!("\n(mostrando os 50 maiores encontrados)");
    }
    Ok(())
}

/// `315648` → `"315.648"` (separador de milhar em português).
fn milhar(n: u64) -> String {
    let texto = n.to_string();
    let mut saida = String::with_capacity(texto.len() + texto.len() / 3);
    for (i, c) in texto.chars().enumerate() {
        if i > 0 && (texto.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

// ---------------------------------------------------------------------------
// retrato
// ---------------------------------------------------------------------------

/// Uma pasta como a janela precisa dela: os filhos já resolvidos e a soma da
/// árvore calculada.
///
/// A tela não faz conta. Se ela somasse, dois lugares calcular "o tamanho desta
/// pasta" e um deles estaria errado — e o erro apareceria como número, não como
/// falha. Aqui a soma é a mesma de `guilume pastas`, que já tem teste.
#[derive(serde::Serialize)]
struct NoDaArvore {
    nome: String,
    caminho: String,
    /// Bytes dos arquivos que estão **direto** nesta pasta.
    aqui: u64,
    /// Bytes desta pasta somando tudo abaixo dela.
    total: u64,
    /// Quantos arquivos abaixo dela (contando subpastas).
    arquivos: u64,
    /// `true` para `Windows`, `AppData`, cache e afins. A janela usa isso para
    /// separar "seus arquivos" de "arquivos de programa".
    protegida: bool,
    filhos: Vec<NoDaArvore>,
}

impl NoDaArvore {
    /// Ordena por tamanho, do maior para o menor, em todos os níveis.
    fn ordenar(&mut self) {
        self.filhos.sort_by(|a, b| b.total.cmp(&a.total));
        for filho in &mut self.filhos {
            filho.ordenar();
        }
    }
}

/// O retrato inteiro do disco em um arquivo.
#[derive(serde::Serialize)]
struct Retrato {
    /// Marca de formato. Se a janela receber um número que não conhece, ela
    /// avisa em vez de mostrar números errados.
    formato: u32,
    /// Quando o retrato foi feito, em milissegundos desde 1970 (o que o
    /// JavaScript usa). A janela avisa "isto é de ontem" a partir daqui.
    gerado_em: u64,
    disco: DiscoDoRetrato,
    /// As maiores pastas, já somando subpastas.
    maiores_pastas: Vec<PastaDoRetrato>,
    arvore: NoDaArvore,
}

#[derive(serde::Serialize)]
struct DiscoDoRetrato {
    letra: String,
    rotulo: String,
    total: u64,
    livre: u64,
    /// Quando `total` e `livre` foram medidos, em segundos desde 1970 (`0` =
    /// não sei). A janela usa isto para dizer a idade do número em vez de
    /// mostrar "3 GB livres" de duas semanas atrás como se fosse agora.
    ///
    /// O `retrato` mede o disco na hora, então normalmente é o instante em que
    /// ele rodou. Só vem do banco quando a medição ao vivo falha (disco
    /// removido no meio), e aí a data denuncia que o número é velho.
    visto_em: i64,
}

#[derive(serde::Serialize)]
struct PastaDoRetrato {
    caminho: String,
    total: u64,
    arquivos: u64,
}

/// Decide de onde vêm `total`, `livre` e a data da medição do disco.
///
/// Separada de `retrato()` para poder ser testada sem tocar em disco nem em
/// banco — foi justamente a escolha errada aqui que fez a janela mostrar um
/// número de duas semanas antes como se fosse o de agora.
///
/// A ordem é: número **medido agora**, se houver; senão o do banco, e aí a data
/// é a da última leitura, para a tela poder dizer que envelheceu.
fn espaco_do_disco(
    ao_vivo: Option<(u64, u64)>,
    do_banco: (u64, u64),
    quando_foi_lido: i64,
    agora_segundos: i64,
) -> (u64, u64, i64) {
    match ao_vivo {
        Some((total, livre)) => (total, livre, agora_segundos),
        None => (do_banco.0, do_banco.1, quando_foi_lido),
    }
}

/// Salva o que o Guilume já sabe sobre um disco, num arquivo que a janela abre.
///
/// ## Por que um arquivo, e não o banco direto
///
/// A janela do protótipo roda no navegador e o banco é SQLite local. Abrir o
/// banco pelo navegador exigiria um servidor no meio — mais uma peça para
/// quebrar, e mais uma porta aberta.
///
/// O retrato é **somente leitura**: o Guilume escreve, a janela lê. Nenhuma
/// ação da tela altera disco ou banco. Isso mantém a regra de ouro do projeto
/// (nada apaga sem plano visível e confirmação) mesmo enquanto a interface
/// ainda é um protótipo.
fn retrato(letra: &str, destino: Option<&str>) -> Result<()> {
    let letra = gl_scanner::normalizar_letra(letra)?;
    // Sem `mut`: nenhuma consulta abaixo altera o banco. `atualizar_protecao_se_preciso`
    // recebe `&self` porque grava pelo `Connection` interior, não pela `Db`.
    let db = abrir_banco()?;

    let Some(disco) = db.volume_por_letra(&letra)? else {
        println!("O disco {letra} ainda não foi lido. Rode: guilume ler {letra}");
        return Ok(());
    };

    // Regras novas mudam o que é protegido. Reclassificar aqui evita o retrato
    // mostrar como "do usuário" algo que virou cache desde a última leitura.
    let corrigidos = db.atualizar_protecao_se_preciso()?;
    if corrigidos > 0 {
        println!("  ({corrigidos} arquivo(s) reclassificados com as regras atuais)");
    }

    // A tabela `pastas` só é preenchida durante uma leitura. Quem leu o disco
    // com versão antiga tem centenas de milhares de arquivos e nenhuma pasta —
    // foi o que aconteceu na primeira execução real: "0 pastas catalogadas".
    //
    // Antes esta mensagem dizia "calculando a partir dos arquivos" e o cálculo
    // **não existia**: o código avisava para depois não fazer. Agora faz.
    let (pastas, calculadas) = {
        let guardadas = db.pastas_do_disco(disco.id.0)?;
        if guardadas.is_empty() {
            println!("  (sem pastas guardadas — derivando dos arquivos já lidos)");
            (db.arvore_dos_arquivos(disco.id.0)?, true)
        } else {
            (guardadas, false)
        }
    };

    let dicas = DicasDeArvore {
        pastas: &pastas,
        soltos_na_raiz: db.bytes_soltos_na_raiz(disco.id.0)?,
    };

    let arvore = montar_arvore(&letra, &dicas);

    // As maiores pastas saem da própria árvore, já somando subpastas: assim a
    // lista da janela e a árvore nunca discordam.
    let mut todas: Vec<&NoDaArvore> = Vec::new();
    achatar(&arvore, &mut todas);
    todas.sort_by(|a, b| b.total.cmp(&a.total));
    let maiores_pastas = todas
        .into_iter()
        .take(40)
        .map(|n| PastaDoRetrato {
            caminho: n.caminho.clone(),
            total: n.total,
            arquivos: n.arquivos,
        })
        .collect();

    // O espaço livre muda a cada arquivo gravado, então o banco quase sempre
    // está desatualizado — ele só é reescrito quando `ler` roda. Na primeira
    // versão o retrato usava os números do banco: uma imagem de 14 dias antes,
    // com 3,2 GB livres num disco que o Windows dizia ter 2,36 GB.
    //
    // Medir aqui custa uma chamada ao sistema e é o único número da tela que
    // pode ser exato. Se a medição falhar (disco removido no meio), cai no
    // banco — mas então a data diz que é velho.
    let medido_agora = gl_platform::listar()
        .into_iter()
        .find(|v| v.letra.eq_ignore_ascii_case(&letra));
    let (total_agora, livre_agora, visto_em) = espaco_do_disco(
        medido_agora.map(|v| (v.total, v.livre)),
        (disco.total, disco.livre),
        db.quando_foi_medido(&letra)?.unwrap_or(0),
        // `agora()` devolve milissegundos em `u64`; `visto_em` é segundos em
        // `i64` (o mesmo tipo da coluna, que pode ser 0 = "não sei").
        (agora() / 1000) as i64,
    );

    let retrato = Retrato {
        formato: 1,
        gerado_em: agora(),
        disco: DiscoDoRetrato {
            letra: disco.letra.clone(),
            rotulo: disco.rotulo.clone(),
            total: total_agora,
            livre: livre_agora,
            visto_em,
        },
        maiores_pastas,
        arvore,
    };

    let texto = serde_json::to_string_pretty(&retrato)
        .map_err(|e| gl_core::Error::Storage(format!("não consegui montar o retrato: {e}")))?;

    let caminho = match destino {
        Some(d) => std::path::PathBuf::from(d),
        None => {
            let nome = format!("retrato-{}.json", letra.trim_end_matches(':'));
            // Quando o comando roda de dentro do projeto, o arquivo vai para
            // `apps/prototype/public/` — é onde o `npm run dev` serve. Fora
            // dele, ao lado do banco: o projeto pode não existir na máquina.
            match raiz_do_projeto() {
                Some(projeto) => projeto.join("apps/prototype/public").join(nome),
                None => gl_platform::paths::pasta_dados().join(nome),
            }
        }
    };

    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai).map_err(|e| {
            gl_core::Error::Storage(format!("não consegui criar {}: {e}", pai.display()))
        })?;
    }

    std::fs::write(&caminho, texto).map_err(|e| {
        gl_core::Error::Storage(format!("não consegui gravar {}: {e}", caminho.display()))
    })?;

    let mut todas: Vec<&NoDaArvore> = Vec::new();
    achatar(&retrato.arvore, &mut todas);
    let maior = todas
        .iter()
        .max_by_key(|n| n.total)
        .map(|n| n.caminho.as_str())
        .unwrap_or(&letra);

    println!("\nRetrato de {letra} salvo em:\n  {}", caminho.display());
    if calculadas {
        println!("  (pastas derivadas dos arquivos: rode `guilume ler {letra}` para guardar)");
    }
    println!("\n  {} pastas catalogadas", milhar(todas.len() as u64));
    println!(
        "  {} em arquivos · maior pasta: {maior}",
        format_size(retrato.arvore.total)
    );
    if !retrato.arvore.caminho.is_empty() {
        let mut linha = format!(
            "  {} livre de {} no disco",
            format_size(retrato.disco.livre),
            format_size(retrato.disco.total)
        );
        // `dia(s)` é texto de máquina. A janela já não mostra isso.
        //
        // A data só entra quando o número é velho: medido agora, ela é ruído.
        // Quando é velho, é a informação mais importante da linha — o disco
        // pode ter enchido desde então.
        match idade_em_dias(retrato.disco.visto_em) {
            0 => linha.push_str(" (medido agora)"),
            1 => linha.push_str(" (medido há 1 dia — pode ter mudado)"),
            dias => linha.push_str(&format!(" (medido há {dias} dias — pode ter mudado)")),
        }
        println!("{linha}");

        // O número acima é o que foi *lido*, não o que o disco tem. Sem esta
        // linha, `34,9 GB` num disco de 239 GB parece um disco quase vazio —
        // e a diferença parece sumida, não intocada de propósito.
        let usado = retrato.disco.total.saturating_sub(retrato.disco.livre);
        let lido = retrato.arvore.total;
        if usado > 0 && lido < usado {
            let fora = usado.saturating_sub(lido);
            let porcento = (fora as f64 / usado as f64 * 100.0).round() as u64;
            println!(
                "  Fora da leitura: {} ({}%) — pastas que o Guilume não abre:\n\
                 \x20 Windows, Program Files, dados de programas e nuvem.",
                format_size(fora),
                porcento
            );
            // `fora` inclui pagefile, hiberfil, snapshots e tudo que a leitura
            // não alcançou — não só as pastas barradas. Sem esta frase, a
            // diferença entre "fora" e o que o `ler` mediu fica sem
            // explicação e parece erro de conta.
            if porcento >= 50 {
                println!(
                    "  Rode `guilume ler {letra}` para ver quanto desses {} está em cada tipo\n\
                     \x20 de pasta. O resto é pagefile, hibernação e área de sistema,\n\
                     \x20 que nem o Explorer mostra como arquivo.",
                    format_size(fora)
                );
            }
        }
    }
    Ok(())
}

/// Os dados de que a montagem da árvore precisa, sem tocar no banco.
///
/// Separado para poder ser testado com pastas inventadas — montar árvore é
/// onde um erro de soma passa silencioso, porque o resultado continua sendo um
/// número plausível.
pub struct DicasDeArvore<'a> {
    /// Pastas guardadas na leitura (`profundidade` já calculada).
    pub pastas: &'a [gl_store::PastaNaArvore],
    /// Bytes e quantidade de arquivos soltos na raiz do disco.
    pub soltos_na_raiz: (u64, u64),
}

/// Uma pasta durante a montagem: filhos como **índices**, não como nós.
///
/// Existe para a montagem ser linear. Construir a árvore aninhada enquanto se
/// percorre a lista obrigaria a mover subárvores inteiras; com índices, cada
/// pasta é só um número e o aninhamento acontece uma vez, no fim.
struct Plano {
    nome: String,
    caminho: String,
    aqui: u64,
    arquivos: u64,
    protegida: bool,
    filhos: Vec<usize>,
}

/// Monta a árvore do disco com a soma de cada pasta incluindo subpastas.
///
/// ## A conta
///
/// Cada pasta tem dois números:
///
/// * `aqui` — bytes dos arquivos que estão **direto** nela;
/// * `total` — `aqui` mais o `total` de cada filha.
///
/// O `total` **não** vem de `pastas_calculadas`: aquela consulta exclui arquivo
/// protegido, e a árvore mostra a pasta `Windows` com o tamanho real dela.
/// Somar de baixo para cima usa a mesma base para todo mundo.
///
/// ## Por que não buscar o pai descendo a árvore
///
/// A primeira versão, para cada pasta, procurava o pai descendo a árvore desde
/// a raiz. Funciona, e é **quadrático**: com as 44.430 pastas do disco real o
/// `retrato C:` levava **64 segundos** — medido, não estimado. O comando
/// parecia travado: a última linha impressa era "derivando dos arquivos" e
/// nada vinha depois.
///
/// A lista de pastas já vem **ordenada por caminho**, e ordem de caminho
/// garante que a mãe aparece antes das filhas. Isso permite guardar uma pilha
/// de ancestrais: a mãe de uma pasta de profundidade `p` está na posição
/// `p - 1`. Uma passada, sem busca — **0,07 s** para as mesmas 44 mil pastas.
fn montar_arvore(letra: &str, dicas: &DicasDeArvore<'_>) -> NoDaArvore {
    let raiz_nome = letra.trim_end_matches(':').to_string();

    // Índice 0 é a raiz do disco.
    let mut planos: Vec<Plano> = vec![Plano {
        nome: format!("{raiz_nome}:"),
        caminho: letra.to_string(),
        aqui: dicas.soltos_na_raiz.0,
        arquivos: dicas.soltos_na_raiz.1,
        protegida: false,
        filhos: Vec::new(),
    }];

    // `pilha[d]` é o índice do ancestral de profundidade `d` do caminho atual.
    let mut pilha: Vec<usize> = vec![0];

    // A ordem é garantida por quem chama, mas ordenar de novo custa pouco e
    // protege contra um chamador que esqueça.
    let mut ordenadas: Vec<&gl_store::PastaNaArvore> = dicas.pastas.iter().collect();
    ordenadas.sort_by(|a, b| a.caminho.cmp(&b.caminho));

    for pasta in ordenadas {
        let profundidade = pasta.caminho.matches('\\').count();
        let indice = planos.len();
        planos.push(Plano {
            nome: nome_da_pasta(&pasta.caminho).to_string(),
            caminho: pasta.caminho.clone(),
            aqui: pasta.bytes,
            arquivos: pasta.arquivos.max(0) as u64,
            protegida: pasta.protegida,
            filhos: Vec::new(),
        });

        // A mãe está no nível imediatamente acima. Cortar a pilha descarta os
        // ancestrais de outra linha, que não servem mais.
        pilha.truncate(profundidade);
        let pai = match profundidade.checked_sub(1).and_then(|p| pilha.get(p)) {
            Some(&posicao) => posicao,
            // Pasta cuja mãe não está no banco (leitura antiga): pendura na
            // raiz para não sumir do total.
            None => 0,
        };
        planos[pai].filhos.push(indice);
        pilha.push(indice);
    }

    // Montagem final, de trás para frente: toda filha tem índice maior que o
    // da mãe (a mãe já existia quando a filha foi criada). Cada nó é movido uma
    // vez só, sem clonar subárvore.
    let mut nos: Vec<Option<NoDaArvore>> = planos
        .iter()
        .map(|p| {
            Some(NoDaArvore {
                nome: p.nome.clone(),
                caminho: p.caminho.clone(),
                aqui: p.aqui,
                total: p.aqui,
                arquivos: p.arquivos,
                protegida: p.protegida,
                filhos: Vec::with_capacity(p.filhos.len()),
            })
        })
        .collect();

    for indice in (0..planos.len()).rev() {
        let filhos: Vec<NoDaArvore> = planos[indice]
            .filhos
            .iter()
            .filter_map(|&i| nos[i].take())
            .collect();
        // `take` deixa `None` no lugar e o nó sai de `nos` para ser pendurado.
        // Sem devolvê-lo, a raiz e os ancestrais seriam perdidos e a árvore
        // sairia vazia.
        let mut no = nos[indice].take().expect("cada nó é retirado uma vez");
        no.filhos = filhos;
        nos[indice] = Some(no);
    }

    let mut raiz = nos[0].take().expect("a raiz é montada");
    somar(&mut raiz);
    raiz.ordenar();
    raiz
}

/// Soma de baixo para cima: `total` de uma pasta é `aqui` mais as filhas.
fn somar(no: &mut NoDaArvore) {
    for filho in no.filhos.iter_mut() {
        somar(filho);
    }
    let das_filhas: u64 = no.filhos.iter().map(|f| f.total).sum();
    let arquivos_das_filhas: u64 = no.filhos.iter().map(|f| f.arquivos).sum();
    no.total = no.aqui + das_filhas;
    no.arquivos += arquivos_das_filhas;
}



/// Todas as pastas da árvore numa lista, sem a raiz.
fn achatar<'a>(no: &'a NoDaArvore, saida: &mut Vec<&'a NoDaArvore>) {
    for filho in &no.filhos {
        saida.push(filho);
        achatar(filho, saida);
    }
}

/// Raiz do repositório, quando o comando roda de dentro dele.
///
/// Sobe as pastas procurando `Cargo.toml` **e** `apps/prototype` juntos:
/// `Cargo.toml` sozinho existe em `crates/*`, então parar no primeiro acharia
/// a raiz errada.
fn raiz_do_projeto() -> Option<std::path::PathBuf> {
    let mut atual = std::env::current_dir().ok()?;
    loop {
        if atual.join("Cargo.toml").is_file() && atual.join("apps/prototype").is_dir() {
            return Some(atual);
        }
        if !atual.pop() {
            return None;
        }
    }
}

/// Agora, em milissegundos desde 1970 — o mesmo número que `Date.now()` do
/// JavaScript devolve, para a janela não precisar converter nada.
///
/// Sem biblioteca de data de propósito: a tela só precisa saber se o retrato é
/// de hoje, de ontem ou de semana passada, e uma subtração resolve isso sem
/// arrastar fuso horário para dentro do cálculo.
/// Quantos dias desde uma medição (em segundos desde 1970). `0` = hoje ou não sei.
fn idade_em_dias(quando: i64) -> i64 {
    if quando <= 0 {
        return 0;
    }
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    ((agora - quando).max(0)) / 86_400
}

fn agora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn abrir_banco() -> Result<gl_store::Db> {
    let caminho = gl_platform::paths::banco().map_err(|e| gl_core::Error::Storage(e.to_string()))?;
    gl_store::Db::abrir_em(&caminho)
}

#[cfg(test)]
mod testes {
    //! Só o que é conta, não o que toca o disco: a soma da árvore e o
    //! separador de milhar são testáveis sem banco, e são justamente as duas
    //! coisas em que um erro de um dígito passa despercebido.

    use super::*;

    fn pasta(caminho: &str, bytes: u64, arquivos: i64) -> gl_store::PastaGrande {
        gl_store::PastaGrande {
            caminho: caminho.into(),
            bytes,
            arquivos,
        }
    }

    #[test]
    fn arvore_soma_subpastas_de_baixo_para_cima() {
        // Ordem alfabética de caminho: a pasta sempre antes das filhas.
        let arvore = vec![
            pasta(r"C:\Users", 0, 0),
            pasta(r"C:\Users\Ana", 0, 0),
            pasta(r"C:\Users\Ana\Doc", 600, 2),
            pasta(r"C:\Users\Ana\Doc\Sub", 10, 1),
            pasta(r"C:\Users\Ana\Videos", 3000, 2),
        ];

        let somas = soma_da_arvore(&arvore);

        let doc = somas.get(r"C:\Users\Ana\Doc").unwrap();
        assert_eq!((doc.0, doc.1), (610, 3), "600 próprios + 10 da subpasta");

        let users = somas.get(r"C:\Users").unwrap();
        assert_eq!((users.0, users.1), (3610, 5), "a árvore inteira");

        let videos = somas.get(r"C:\Users\Ana\Videos").unwrap();
        assert_eq!((videos.0, videos.1), (3000, 2), "sem filhas, valor próprio");
    }

    #[test]
    fn arvore_nao_soma_na_raiz_do_disco() {
        // `C:` não é pasta: nada a somar, e nada de pânico no índice.
        let arvore = vec![pasta(r"C:\Users", 100, 1)];
        let somas = soma_da_arvore(&arvore);
        assert_eq!(somas.get(r"C:\Users").unwrap().0, 100);

        assert_eq!(pasta_acima(r"C:\Users"), None);
        assert_eq!(pasta_acima(r"C:\Users\Ana").as_deref(), Some(r"C:\Users"));
    }

    fn na_arvore(caminho: &str, bytes: u64, arquivos: i64, protegida: bool) -> gl_store::PastaNaArvore {
        gl_store::PastaNaArvore {
            caminho: caminho.into(),
            profundidade: caminho.matches('\\').count() as i64,
            bytes,
            arquivos,
            protegida,
        }
    }

    #[test]
    fn arvore_pendura_subpasta_no_lugar_certo_e_nao_na_raiz() {
        // O bug que este teste existe para impedir: `achar_mut` só descia
        // quando o alvo era mais longo que o filho, então `C:\Users\Ana`
        // (mesmo comprimento que a filha `Ana`) não era encontrada e TODA
        // pasta caía na raiz. A soma continuava batendo, o que escondia o
        // defeito — a árvore virava lista achatada e ninguém via.
        let pastas = vec![
            na_arvore(r"C:\Users", 1_000, 3, false),
            na_arvore(r"C:\Users\Ana", 500_000, 12, false),
            na_arvore(r"C:\Users\Ana\Doc", 2_000_000, 40, false),
            na_arvore(r"C:\Users\Ana\Videos", 3_000, 2, false),
            na_arvore(r"C:\Windows", 5_000_000, 900, true),
        ];
        let dicas = DicasDeArvore {
            pastas: &pastas,
            soltos_na_raiz: (7_500, 1),
        };

        let raiz = montar_arvore("C:", &dicas);

        // Na raiz só pode haver o que é filho direto do disco.
        let nomes: Vec<&str> = raiz.filhos.iter().map(|f| f.nome.as_str()).collect();
        assert_eq!(nomes, vec!["Windows", "Users"], "raiz: {nomes:?}");

        let users = raiz
            .filhos
            .iter()
            .find(|f| f.nome == "Users")
            .expect("Users na raiz");
        assert_eq!(users.filhos.len(), 1, "Users tem uma filha só (Ana)");
        let ana = &users.filhos[0];
        assert_eq!(ana.nome, "Ana");
        assert_eq!(ana.filhos.len(), 2, "Ana tem Doc e Videos");

        // E a soma continua certa: o total da raiz é tudo que existe.
        let esperado = 1_000 + 500_000 + 2_000_000 + 3_000 + 5_000_000 + 7_500;
        assert_eq!(raiz.total, esperado, "soma total");
        assert_eq!(users.total, 1_000 + 500_000 + 2_000_000 + 3_000);
        assert_eq!(raiz.arquivos, 3 + 12 + 40 + 2 + 900 + 1);
    }

    #[test]
    fn arvore_ordena_do_maior_para_o_menor_em_todo_nivel() {
        // `C:\Users\Ana` precisa estar na lista: sem ela, `Pequena` e
        // `Grande` ficam órfãs e a montagem as pendura na raiz (de propósito —
        // órfã descartada sumiria da soma). A primeira versão deste teste
        // esqueceu a mãe e passou a medir outra coisa: a ordem saía
        // `Grande, Windows, Pequena, Users` em vez de `Windows, Users`.
        let pastas = vec![
            na_arvore(r"C:\Users", 1, 1, false),
            na_arvore(r"C:\Users\Ana", 100, 1, false),
            na_arvore(r"C:\Users\Ana\Pequena", 10, 1, false),
            na_arvore(r"C:\Users\Ana\Grande", 9_000, 1, false),
            na_arvore(r"C:\Windows", 5_000, 1, true),
        ];
        let dicas = DicasDeArvore {
            pastas: &pastas,
            soltos_na_raiz: (0, 0),
        };
        let raiz = montar_arvore("C:", &dicas);

        // `Windows` tem 5.000 (sem filhas). `Users` soma 1 próprio + 100 de
        // `Ana` + 10 + 9.000 = 9.111. Então `Users` vem primeiro.
        let nomes: Vec<&str> = raiz.filhos.iter().map(|f| f.nome.as_str()).collect();
        assert_eq!(nomes, vec!["Users", "Windows"], "o maior primeiro");

        let users = &raiz.filhos[0];
        assert_eq!(users.total, 1 + 100 + 10 + 9_000);
        let ana = &users.filhos[0];
        assert_eq!(ana.nome, "Ana");
        assert_eq!(ana.total, 100 + 10 + 9_000, "100 próprios + as duas filhas");

        // E dentro de `Ana`, a ordem é pelo tamanho somado, não pelo nome.
        let dentro: Vec<&str> = ana.filhos.iter().map(|f| f.nome.as_str()).collect();
        assert_eq!(dentro, vec!["Grande", "Pequena"]);
    }

    #[test]
    fn espaco_do_disco_prefere_o_numero_medido_agora() {
        // O bug: a janela mostrava `3,2 GB livres de 239,1 GB` enquanto o
        // Windows dizia `2,36 GB livres de 222 GB`. O retrato pegava os dois
        // números do banco, que só é reescrito quando `ler` roda — no caso,
        // 14 dias antes.
        //
        // Um disco que enche em duas semanas é a regra, não a exceção: é
        // exatamente por isso que a pessoa abre esta tela.
        let banco = (239_100_000_000, 3_200_000_000);
        let ao_vivo = (222_000_000_000, 2_360_000_000);

        let (total, livre, visto) = espaco_do_disco(Some(ao_vivo), banco, 1_000, 9_999);
        assert_eq!(total, 222_000_000_000, "usou o total velho do banco");
        assert_eq!(livre, 2_360_000_000, "usou o livre velho do banco");
        assert_eq!(visto, 9_999, "a data tem de ser a de agora, não a da leitura");
    }

    #[test]
    fn espaco_do_disco_cai_no_banco_quando_o_disco_sumiu() {
        // Disco removido no meio (pendrive, HD externo): não há número ao
        // vivo. Usar o do banco é melhor que mostrar zero — desde que a data
        // revele que é velho, e é o que este teste exige.
        let banco = (239_100_000_000, 3_200_000_000);

        let (total, livre, visto) = espaco_do_disco(None, banco, 1_000, 9_999);
        assert_eq!(total, banco.0);
        assert_eq!(livre, banco.1);
        assert_eq!(visto, 1_000, "a data tem de ser a da leitura antiga");
    }

    #[test]
    fn arvore_nao_cai_toda_na_raiz_com_muitas_pastas() {
        // O `retrato C:` levava 64 segundos no disco real (44.430 pastas)
        // porque, para cada pasta, procurava o pai descendo a árvore desde a
        // raiz. O usuário via "derivando dos arquivos" e nada depois: parecia
        // travado, não lento.
        //
        // Este teste não mede tempo (seria frágil). Mede o defeito de
        // estrutura que a reescrita tinha de evitar: cada pasta pendurada no
        // lugar certo, em profundidade grande, e nenhuma sobrando na raiz.
        // A barra vem de `char::from(92)` em vez de aparecer no fonte: assim
        // este teste fala de árvore, e não de escape de string.
        let b = char::from(92).to_string();
        let separa = |a: &str, c: &str| format!("{a}{b}{c}");

        let mut pastas = Vec::new();
        // Os ancestrais precisam existir: sem eles toda pasta viraria órfã e
        // cairia na raiz pelo caminho de segurança — o teste passaria a medir
        // outra coisa.
        let users = separa("C:", "Users");
        pastas.push(na_arvore(&users, 0, 0, false));
        let ana = separa(&users, "Ana");
        pastas.push(na_arvore(&ana, 0, 0, false));
        for ramo in 0..10 {
            // 10 ramos de 200 níveis: caminhos longos, ancestrais comuns.
            let mut caminho = separa(&ana, &format!("ramo{ramo}"));
            pastas.push(na_arvore(&caminho, 10, 1, false));
            for nivel in 0..200 {
                caminho = separa(&caminho, &format!("n{nivel}"));
                pastas.push(na_arvore(&caminho, 10, 1, false));
            }
        }
        let dicas = DicasDeArvore {
            pastas: &pastas,
            soltos_na_raiz: (0, 0),
        };
        let raiz = montar_arvore("C:", &dicas);

        // A raiz do disco tem um filho direto só: `Users`.
        let nomes_raiz: Vec<&str> = raiz.filhos.iter().map(|f| f.nome.as_str()).collect();
        assert_eq!(nomes_raiz, vec!["Users"], "raiz ficou com {nomes_raiz:?}");

        // O ramo 0 tem de descer 200 níveis, não ficar raso.
        let mut no = &raiz.filhos[0];
        let mut profundidade = 0;
        while let Some(filho) = no.filhos.first() {
            no = filho;
            profundidade += 1;
            assert!(profundidade <= 400, "a árvore funda demais: provável ciclo");
        }
        assert!(
            profundidade > 190,
            "a árvore ficou rasa ({profundidade} níveis): as pastas caíram na raiz"
        );

        // A soma da raiz tem de ser o total de todas as pastas.
        assert_eq!(raiz.total, 10 * 201 * 10, "soma da raiz errada");
        assert_eq!(raiz.arquivos, 10 * 201);
    }

    #[test]
    fn pasta_de_primeiro_nivel_tem_uma_barra_so() {
        // `pasta_acima(r"B:\Downloads")` devolve `None`, porque a função recusa
        // posição ≤ 2 para não devolver `B:` como se fosse pasta. Filtrar as
        // pastas da raiz por `pasta_acima(..) == Some("B:")` daria **zero
        // sempre**, e o `if total > 0` esconderia o erro.
        assert_eq!(pasta_acima(r"B:\Downloads"), None);
        assert_eq!(pasta_acima(r"B:\SteamLibrary\steamapps").as_deref(), Some(r"B:\SteamLibrary"));

        // O critério que funciona: uma barra só.
        for raiz in [r"B:\Downloads", r"B:\Projetos", r"B:\Arquivos"] {
            assert_eq!(raiz.matches('\\').count(), 1, "{raiz} deveria ser de 1º nível");
        }
        for funda in [
            r"B:\SteamLibrary\steamapps",
            r"B:\GAMEPASS\Warhammer 40,000- Darktide",
            r"B:\SteamLibrary\steamapps\common\Warframe\Cache.Windows",
        ] {
            assert!(funda.matches('\\').count() > 1, "{funda} não é de 1º nível");
        }
    }

    #[test]
    fn recuo_nao_empurra_pasta_para_dentro_de_outra_que_nao_e_a_mae() {
        // Caso real do `pastas B: 15`. A lista não inclui `B:\GAMEPASS`,
        // porque ele não está entre as 15 maiores. A versão antiga calculava o
        // recuo pela profundidade no disco, então `Warhammer` (2 barras) saía
        // logo abaixo de `SteamLibrary`, como se fosse filha dela:
        //
        //   2.  144,0 GB  SteamLibrary
        //   4.  111,8 GB    Warhammer 40,000- Darktide     ← mentira
        //
        // Não é filha. O recuo agora conta só ancestrais que **aparecem** na
        // lista, e como `GAMEPASS` não aparece, `Warhammer` não recua.
        let mostrados: std::collections::HashSet<String> = [
            r"B:\SteamLibrary",
            r"B:\SteamLibrary\steamapps",
            r"B:\GAMEPASS\Warhammer 40,000- Darktide",
            r"B:\GAMEPASS\Warhammer 40,000- Darktide\Content",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        // `steamapps` é filha de algo que está na lista: recua 1.
        assert_eq!(recuo_no_mostrado(r"B:\SteamLibrary\steamapps", &mostrados), 1);

        // `Warhammer` não: o pai `B:\GAMEPASS` não está na lista.
        assert_eq!(
            recuo_no_mostrado(r"B:\GAMEPASS\Warhammer 40,000- Darktide", &mostrados),
            0,
            "sem o pai na lista, a pasta é raiz do que se mostra"
        );

        // E a neta recua 1, não 2: o recuo conta a partir da raiz mostrada.
        assert_eq!(
            recuo_no_mostrado(
                r"B:\GAMEPASS\Warhammer 40,000- Darktide\Content",
                &mostrados
            ),
            1
        );
    }

    #[test]
    fn recuo_para_de_subir_quando_o_pai_some() {
        // Se um nível do meio falta, continuar subindo inventaria níveis para
        // uma árvore que a lista não mostra.
        //
        //   B:\A\B\C\D  com apenas `B:\A` na lista
        //
        // `B:\A\B` não aparece, então nada acima dele conta como pai visível
        // de `C`/`D`: o recuo tem de ser 0, e não 1.
        let mostrados: std::collections::HashSet<String> =
            [r"B:\A"].iter().map(|s| s.to_string()).collect();

        assert_eq!(recuo_no_mostrado(r"B:\A\B\C\D", &mostrados), 0);
        // E o que está na lista, com o pai na lista, recua normalmente.
        assert_eq!(recuo_no_mostrado(r"B:\A", &mostrados), 0);
    }

    #[test]
    fn conta_do_disco_com_os_numeros_reais_do_b() {
        // Valores medidos no B: real: 1 TB decimal (o Windows reporta assim),
        // 295,3 GB livres, 667,2 GB indexados, 28 GB medidos fora da leitura.
        // A conta à mão que eu tinha feito dizia "265 GB sem explicação".
        let conta = conta_do_disco(
            1_000_204_886_016,
            295_300_000_000,
            667_200_000_000,
            28_000_000_000,
        );

        // 704,9 GB usados, não 960: "usado" já é `total − livre`.
        assert_eq!(conta.usado, 704_904_886_016);
        assert_eq!(conta.explicado, 695_200_000_000);

        // Sobram 9,7 GB, que é 1,4% — clusters, MFT e arredondamento. Não é
        // espaço perdido e não deve ser anunciado como tal.
        let resto = conta.usado - conta.explicado;
        assert_eq!(resto, 9_704_886_016);
        let porcento = resto as f64 * 100.0 / conta.usado as f64;
        assert!(porcento < 1.5, "1,4% esperado, veio {porcento:.1}%");
    }

    #[test]
    fn conta_do_disco_nao_estoura_quando_a_soma_passa_do_usado() {
        // Compressão do NTFS e arquivos esparsos fazem a soma dos tamanhos
        // lógicos passar do espaço ocupado. Não é erro — mas não pode virar
        // pânico nem `resto` negativo.
        let conta = conta_do_disco(100, 40, 80, 30);
        assert_eq!(conta.usado, 60);
        assert_eq!(conta.explicado, 110);
        assert!(
            conta.explicado > conta.usado,
            "o caso comprimido precisa ser representável"
        );
    }

    #[test]
    fn conta_do_disco_com_disco_vazio_nao_divide_por_zero() {
        // `total == 0` acontece quando o volume não foi medido. A divisão do
        // percentual é feita no `ler`, e lá existe guarda — aqui só garanto que
        // a conta não estoura.
        let conta = conta_do_disco(0, 0, 0, 0);
        assert_eq!(conta.usado, 0);
        assert_eq!(conta.explicado, 0);

        // E o caso bizarro: `livre > total` (pode acontecer com cota de disco).
        // Não pode dar pânico por subtração negativa.
        let cota = conta_do_disco(100, 150, 10, 0);
        assert_eq!(cota.usado, 0, "saturating_sub protege");
    }

    #[test]
    fn soma_atravessa_pasta_que_so_tem_subpasta() {
        // O defeito que apareceu no B: real, como "173% disso está em Videos".
        //
        // `pastas_calculadas` só devolve pastas com arquivo **direto** nelas.
        // Uma pasta que só tem subpastas não entrava, e o
        // `if let Some(entrada) = somas.get_mut(&pai)` engolia a filha em
        // silêncio: a soma da mãe ficava menor que a da filha.
        //
        // Aqui `Arquivos` tem 1 GB direto e uma subpasta de 10 GB, e `Videos`
        // tem uma subpasta de 5 GB. A conta à mão:
        //   Videos   = 10 + 5      = 15
        //   Arquivos = 1 + 15      = 16
        let arvore = vec![
            pasta(r"B:\Arquivos", 1_000_000_000, 100),
            pasta(r"B:\Arquivos\Videos", 10_000_000_000, 55),
            pasta(r"B:\Arquivos\Videos\Captures", 5_000_000_000, 9),
        ];

        let somas = soma_da_arvore(&arvore);

        assert_eq!(somas[r"B:\Arquivos\Videos"].0, 15_000_000_000);
        assert_eq!(
            somas[r"B:\Arquivos"].0,
            16_000_000_000,
            "a mãe tem de incluir a filha inteira"
        );

        // E o percentual que a tela mostra nunca pode passar de 100.
        let mae = somas[r"B:\Arquivos"].0;
        let filha = somas[r"B:\Arquivos\Videos"].0;
        assert!(filha <= mae, "{filha} > {mae}: filha maior que a mãe");
    }

    #[test]
    fn soma_cria_a_pasta_que_nao_tem_arquivo_direto() {
        // `pastas_calculadas` não devolve `B:\Projetos` quando todos os
        // arquivos dela estão em subpastas. Antes, ela simplesmente não
        // aparecia — e o total das pastas da raiz ficava menor que o disco.
        let arvore = vec![pasta(r"B:\Projetos\Ragnarok\Rob", 4_000_000_000, 3)];

        let somas = soma_da_arvore(&arvore);

        assert_eq!(somas[r"B:\Projetos"].0, 4_000_000_000);
        assert_eq!(somas[r"B:\Projetos\Ragnarok"].0, 4_000_000_000);
        assert_eq!(somas[r"B:\Projetos\Ragnarok\Rob"].0, 4_000_000_000);
    }

    #[test]
    fn arvore_nao_perde_pasta_orfa() {
        // Leitura antiga pode ter filha sem a mãe no banco. Se a órfã for
        // descartada, o total da árvore fica menor que o disco — erro que
        // ninguém nota, porque o número continua plausível.
        let pastas = vec![na_arvore(r"C:\Sumiu\Filha", 4_000, 2, false)];
        let dicas = DicasDeArvore {
            pastas: &pastas,
            soltos_na_raiz: (1_000, 1),
        };
        let raiz = montar_arvore("C:", &dicas);
        assert_eq!(raiz.total, 5_000, "órfã pendurada na raiz, não descartada");
    }

    #[test]
    fn ajuda_lista_todos_os_comandos() {
        // O texto do ajuda é literal: é fácil acrescentar um comando e
        // esquecer de listar. Este teste confere os dois lados.
        for comando in [
            "volumes",
            "ler",
            "maiores",
            "pastas",
            "buscar",
            "abrir",
            "assuntos",
            "retrato",
            "diagnosticar",
            "ajuda",
        ] {
            assert!(
                AJUDA.contains(comando),
                "o comando {comando:?} não aparece no ajuda"
            );
        }
    }

    #[test]
    fn ajuda_alinha_as_descricoes_na_mesma_coluna() {
        // Cada linha de comando é "  <comando><espaços><descrição>". Todas as
        // descrições começam na **mesma coluna** — um espaço a menos desalinha
        // a lista na tela do usuário, e isso passa despercebido em revisão.
        //
        // A coluna é 24 porque o comando mais longo (`retrato C: [arquivo]`,
        // 20 caracteres) mais o recuo de 2 pede 22, e o separador de 2 espaços
        // leva a 24. O valor era 23 e `retrato` ficava um espaço à direita —
        // este teste pegou exatamente isso.
        // A linha de continuação ("acrescente \"tudo\"…") não é comando:
        // é continuação da descrição anterior.
        let comandos: Vec<&str> = AJUDA
            .lines()
            .filter(|l| l.starts_with("  ") && l.trim_start().starts_with(|c: char| c.is_alphabetic()))
            .filter(|l| !l.contains("acrescente"))
            .collect();

        assert_eq!(comandos.len(), 10, "esperava exatamente 10 comandos");

        let colunas: std::collections::BTreeSet<usize> = comandos
            .iter()
            .filter_map(|l| l.rfind("  ").map(|p| p + 2))
            .collect();
        assert_eq!(
            colunas,
            std::collections::BTreeSet::from([24_usize]),
            "descrições desalinhadas em:\n{}",
            comandos.join("\n")
        );
    }

    #[test]
    fn abrir_numera_a_partir_de_um() {
        // O número que a pessoa digita é o que `maiores` mostra na tela, e
        // essa lista começa em 1. Um `saturating_sub(1)` errado aqui abriria o
        // arquivo errado em silêncio — o pior defeito possível num comando que
        // mexe no disco.
        let lista = ["grande.mkv", "medio.pdf", "pequeno.txt"];

        for (digitado, esperado) in [(1usize, "grande.mkv"), (2, "medio.pdf"), (3, "pequeno.txt")] {
            let achado = lista.get(digitado - 1);
            assert_eq!(achado, Some(&esperado), "o nº {digitado} abriu {achado:?}");
        }

        // Zero não é item nenhum. `saturating_sub(1)` transformaria 0 em 0 e
        // abriria o primeiro arquivo em silêncio: a pessoa pediu nada e o
        // programa entregou um arquivo. `checked_sub` devolve `None`, que é o
        // que o comando usa.
        assert_eq!(0usize.checked_sub(1), None, "0 não é item");
        assert_eq!(4usize.checked_sub(1), Some(3), "4 é o índice 3");
        assert_eq!(lista.get(3), None, "mas não existe quarto arquivo");
    }

    #[test]
    fn abrir_nao_troca_a_lista_que_maiores_mostra() {
        // `abrir` e `maiores` precisam pedir a MESMA lista, com o mesmo
        // filtro: se `abrir` incluísse os protegidos e `maiores` não, a pessoa
        // leria "3. filme.mkv" e abriria outro arquivo.
        //
        // Este teste guarda a chamada, não a intenção: os dois usam
        // `db.maiores(disco.id.0, None, 0, n, tudo)`.
        let fonte = include_str!("main.rs");
        let em_maiores = fonte
            .split("fn maiores(")
            .nth(1)
            .and_then(|t| t.split("fn ").next())
            .expect("corpo de maiores");
        let em_abrir = fonte
            .split("fn abrir(")
            .nth(1)
            .and_then(|t| t.split("fn ").next())
            .expect("corpo de abrir");

        for (nome, corpo) in [("maiores", em_maiores), ("abrir", em_abrir)] {
            assert!(
                corpo.contains("db.maiores(disco.id.0, None, 0,"),
                "{nome} não chama db.maiores com os mesmos argumentos"
            );
        }
    }

    #[test]
    fn milhar_usa_ponto_e_nao_virgula() {
        assert_eq!(milhar(0), "0");
        assert_eq!(milhar(999), "999");
        assert_eq!(milhar(1_000), "1.000");
        assert_eq!(milhar(315_648), "315.648");
        assert_eq!(milhar(47_631), "47.631");
    }
}
