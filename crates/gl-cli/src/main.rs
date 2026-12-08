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
//! guilume volumes          # lista os discos
//! guilume diagnosticar     # onde ficam os dados, versão do banco, espaço
//! guilume assuntos         # lista os assuntos criados
//! ```
//!
//! Toda saída é em português e pensada para ser lida por uma pessoa — não é
//! um formato de máquina. Quem precisar de máquina usa a API do daemon (Etapa 2).

#![forbid(unsafe_code)]

use gl_core::{format_size, Result};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("ajuda");

    let resultado = match comando {
        "volumes" | "discos" => volumes(),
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
         \x20 volumes        lista os discos e pendrives conectados\n\
         \x20 assuntos       lista os assuntos criados\n\
         \x20 diagnosticar   mostra onde ficam os dados e o estado do banco\n\
         \x20 ajuda          mostra esta mensagem\n\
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
                db.versao_esquema(),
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

fn abrir_banco() -> Result<gl_store::Db> {
    let caminho = gl_platform::paths::banco().map_err(|e| gl_core::Error::Storage(e.to_string()))?;
    gl_store::Db::abrir_em(&caminho)
}
