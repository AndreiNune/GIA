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
        "maiores" | "grandes" => maiores(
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

fn ajuda() {
    println!(
        "Guilume — o guia dos seus arquivos\n\
         \n\
         Uso: guilume <comando>\n\
         \n\
         Comandos:\n\
         \x20 volumes              lista os discos e pendrives conectados\n\
         \x20 ler C:               lê o disco e guarda o inventário\n\
         \x20 maiores C: [n]       os n maiores arquivos do disco (20 por padrão)\n\
         \x20 buscar <texto>       procura arquivos pelo nome\n\
         \x20 assuntos             lista os assuntos criados\n\
         \x20 diagnosticar         onde ficam os dados e o estado do banco\n\
         \x20 ajuda                mostra esta mensagem\n\
         \n\
         A interface gráfica abre pelo atalho do Guilume no menu Iniciar."
    );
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

    println!("\nJá dá para consultar: guilume maiores {} · guilume buscar <texto>", resultado.letra);
    Ok(())
}

fn maiores(letra: &str, quantos: usize) -> Result<()> {
    let db = abrir_banco()?;
    let letra = gl_scanner::normalizar_letra(letra)?;
    let Some(disco) = db.volume_por_letra(&letra)? else {
        println!("O disco {letra} ainda não foi lido. Rode: guilume ler {letra}");
        return Ok(());
    };

    let lista = db.maiores(disco.id.0, None, 0, quantos)?;
    if lista.is_empty() {
        println!(
            "Nenhum arquivo guardado para {letra}. Rode: guilume ler {letra}"
        );
        return Ok(());
    }

    println!("Maiores arquivos de {letra}\n");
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
