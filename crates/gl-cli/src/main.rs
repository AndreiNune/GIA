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
         \x20 volumes              lista os discos e pendrives conectados\n\
         \x20 ler C:               lê o disco e guarda o inventário\n\
         \x20 maiores C: [n]       os n maiores arquivos do disco (20 por padrão)\n\
         \x20                       acrescente \"tudo\" para incluir pastas do sistema\n\
         \x20 pastas C: [n]        as n pastas que mais ocupam espaço\n\
         \x20 buscar <texto>       procura arquivos pelo nome\n\
         \x20 assuntos             lista os assuntos criados\n\
         \x20 diagnosticar         onde ficam os dados e o estado do banco\n\
         \x20 ajuda                mostra esta mensagem\n\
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

    // Nível da pasta menos funda entre as mostradas: é a régua da indentação.
    let nivel_base = lista
        .iter()
        .map(|(c, _, _)| c.matches('\\').count())
        .min()
        .unwrap_or(0);

    println!("Pastas que mais ocupam espaço em {letra}\n");
    for (i, (caminho, bytes, arquivos)) in lista.iter().enumerate() {
        // Indentação **relativa ao primeiro da lista**, não ao disco: caminhos
        // como `C:\\Users\\dre in\\Saved Games\\My Games\\Warface` são fundos por
        // natureza e, contados do disco, empurrariam tudo para a direita.
        let profundidade = caminho.matches('\\').count().saturating_sub(nivel_base);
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

    for pasta in arvore.iter().rev() {
        let Some(pai) = pasta_acima(&pasta.caminho) else {
            continue;
        };
        let Some((bytes, arquivos)) = somas.get(&pasta.caminho).copied() else {
            continue;
        };
        if let Some(entrada) = somas.get_mut(&pai) {
            entrada.0 += bytes;
            entrada.1 += arquivos;
        }
    }
    somas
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

    #[test]
    fn ajuda_lista_todos_os_comandos() {
        // O texto do ajuda é literal: é fácil acrescentar um comando e
        // esquecer de listar. Este teste confere os dois lados.
        for comando in [
            "volumes", "ler", "maiores", "pastas", "buscar", "assuntos", "diagnosticar", "ajuda",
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
        // descrições começam na coluna 23 — um espaço a menos desalinha a
        // lista na tela do usuário, e isso passa despercebido em revisão.
        // A linha de continuação ("acrescente \"tudo\"…") não é comando:
        // é continuação da descrição anterior.
        let comandos: Vec<&str> = AJUDA
            .lines()
            .filter(|l| l.starts_with("  ") && l.trim_start().starts_with(|c: char| c.is_alphabetic()))
            .filter(|l| !l.contains("acrescente"))
            .collect();

        assert!(comandos.len() >= 8, "esperava ao menos 8 comandos");

        let colunas: std::collections::BTreeSet<usize> = comandos
            .iter()
            .filter_map(|l| l.rfind("  ").map(|p| p + 2))
            .collect();
        assert_eq!(
            colunas,
            std::collections::BTreeSet::from([23_usize]),
            "descrições desalinhadas em:\n{}",
            comandos.join("\n")
        );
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
