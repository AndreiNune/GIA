//! Mostrar um arquivo no Explorer do Windows.
//!
//! ## Por que isso não é "gerenciar" — ainda
//!
//! Este módulo **não apaga, não move, não renomeia**. Ele abre a pasta em que o
//! arquivo está, com o arquivo selecionado, e devolve o controle para a pessoa.
//!
//! É de propósito. O Guilume tem 2,3 GB livres num disco de 222 GB na máquina
//! de quem usa. Um bug de exclusão ali não apaga um arquivo: apaga a margem de
//! erro do Windows. Antes de qualquer ação destrutiva existir, a passagem
//! *índice → caminho real* precisa estar provada — e é exatamente isso que
//! abrir o Explorer exercita, sem risco nenhum.
//!
//! ## A decisão que dá para testar
//!
//! Toda a parte interessante é decidir **o que** abrir: o arquivo, a pasta que
//! contém, ou nada (porque o arquivo sumiu). Só a última linha chama o sistema.
//! [`alvo_para_abrir`] é pura e tem teste; [`abrir_no_explorer`] é a casca.
//!
//! Isso é a mesma divisão do resto do crate: `protected::verificar` decide em
//! qualquer máquina, `win.rs` fala com a API.

use gl_core::{Error, Result};
use std::path::{Path, PathBuf};

/// O que deve ser aberto no Explorer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alvo {
    /// Existe e é um arquivo: abrir a pasta com ele selecionado.
    SelecionarArquivo(PathBuf),
    /// Existe e é uma pasta: abrir a pasta.
    AbrirPasta(PathBuf),
}

/// Decide o que abrir a partir do caminho guardado no índice.
///
/// O caminho vem do **banco**, não da tela: entre a leitura do disco e o clique
/// podem ter passado dias. Por isso ele é conferido no disco antes de qualquer
/// coisa — é a diferença entre "abrir o arquivo" e "abrir o que o índice achava
/// que era o arquivo há três dias".
///
/// Devolve [`Error::NotFound`] quando o caminho não existe mais, com o caminho
/// na mensagem: é o mesmo erro que o resto do projeto usa para "estava no
/// índice e não está no disco", e a mensagem dele já fala isso em português.
pub fn alvo_para_abrir(caminho: &Path) -> Result<Alvo> {
    // O caminho vazio é conferido **antes** de ir ao disco. `Path::new("")`
    // não é um caminho inválido para muita API do Windows: ele resolve para o
    // diretório atual, e o efeito seria abrir "a pasta onde o Guilume está"
    // quando a pessoa pediu um arquivo. Falha em silêncio é o pior tipo.
    if caminho.as_os_str().is_empty() {
        return Err(Error::NotFound(String::from("(caminho vazio)")));
    }

    let meta = std::fs::symlink_metadata(caminho).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound(caminho.display().to_string()),
        std::io::ErrorKind::PermissionDenied => {
            Error::NoPermission(caminho.display().to_string())
        }
        _ => Error::Other(format!(
            "não foi possível conferir {}: {e}",
            caminho.display()
        )),
    })?;

    if meta.is_dir() {
        Ok(Alvo::AbrirPasta(caminho.to_path_buf()))
    } else {
        Ok(Alvo::SelecionarArquivo(caminho.to_path_buf()))
    }
}

/// Abre o Explorer com o arquivo selecionado (ou na própria pasta).
///
/// No Windows usa `explorer.exe /select,"caminho"`. Em outro sistema devolve
/// [`Error::Other`] em vez de fingir que funcionou — teste silencioso é pior
/// que teste ausente.
///
/// O caminho é conferido antes: se o arquivo sumiu entre a listagem e o clique,
/// a pessoa recebe "este item não está mais em …" em vez de um Explorer aberto
/// em lugar nenhum.
pub fn abrir_no_explorer(caminho: &Path) -> Result<()> {
    let alvo = alvo_para_abrir(caminho)?;
    abrir_alvo(&alvo)
}

/// A linha de parâmetros que o Explorer recebe, **crua**.
///
/// Pura de propósito. O defeito que ela evita (`/select,` dentro das aspas) não
/// acontecia por causa do Windows, e sim por causa de como o Rust montava a
/// linha — então a montagem precisa ser testável em qualquer máquina,
/// inclusive na que não tem Explorer.
pub fn parametros_do_explorer(alvo: &Alvo) -> String {
    match alvo {
        // A barra final diz "abra esta pasta". Sem ela, o Explorer seleciona a
        // pasta dentro da pasta-mãe.
        Alvo::AbrirPasta(pasta) => {
            let mut texto = pasta.display().to_string();
            if !texto.ends_with('\\') {
                texto.push('\\');
            }
            texto
        }
        // Aspas **só no caminho**, nunca em volta do `/select,`.
        //
        // Esta é a regra que faltava: `/select,` tem de começar a linha. Uma
        // aspa antes dele faz o Explorer ignorar a chave e abrir Documentos.
        Alvo::SelecionarArquivo(arquivo) => {
            format!("/select,\"{}\"", arquivo.display())
        }
    }
}

#[cfg(windows)]
fn abrir_alvo(alvo: &Alvo) -> Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    // ## Por que `raw_arg` e não `arg`
    //
    // O Explorer **não** segue as regras de `CommandLineToArgvW`: ele lê a
    // linha crua e procura `/select,` no começo. Já `Command::arg` aplica
    // aquelas regras — argumento com espaço vai inteiro entre aspas:
    //
    //     queríamos:  /select,"C:\Users\Ana\Meu Drive\x.zip"
    //     arg passou:  "/select,C:\Users\Ana\Meu Drive\x.zip"
    //
    // Com a aspa na posição 0 o Explorer não reconhece a chave, e o que ele
    // faz com argumento que não entende é abrir a pasta padrão (Documentos).
    // Foi exatamente o que aconteceu na primeira execução de verdade.
    //
    // `raw_arg` anexa o texto **sem cotação nem escape** — é o par correto
    // para um programa que lê a linha crua. Estável desde o Rust 1.62.
    //
    // A alternativa era `ShellExecuteW` por FFI: mais uma feature do
    // `windows-sys`, mais `unsafe`, e mais um nome de constante que muda entre
    // versões — para fazer o que a biblioteca padrão já faz desde 1.62.
    let mut cmd = Command::new("explorer.exe");
    cmd.raw_arg(parametros_do_explorer(alvo));

    // `explorer.exe` é programa de interface: devolve código de saída 1 mesmo
    // quando abre normalmente. Por isso não há `wait` nem conferência de
    // código — ela daria erro em toda abertura que deu certo.
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| Error::Other(format!("não foi possível abrir o Explorer: {e}")))
}

#[cfg(not(windows))]
fn abrir_alvo(_alvo: &Alvo) -> Result<()> {
    Err(Error::Other(String::from(
        "abrir no Explorer só funciona no Windows",
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pasta temporária só deste teste, apagada no fim.
    struct Temp {
        raiz: PathBuf,
    }

    impl Temp {
        fn novo(nome: &str) -> Self {
            let raiz = std::env::temp_dir().join(format!(
                "guilume-abrir-{}-{nome}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&raiz);
            std::fs::create_dir_all(&raiz).unwrap();
            Self { raiz }
        }

        fn caminho(&self, resto: &str) -> PathBuf {
            self.raiz.join(resto)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.raiz);
        }
    }

    #[test]
    fn arquivo_existente_pede_selecao() {
        let t = Temp::novo("arquivo");
        let arquivo = t.caminho("filme.mkv");
        std::fs::write(&arquivo, b"x").unwrap();

        assert_eq!(
            alvo_para_abrir(&arquivo).unwrap(),
            Alvo::SelecionarArquivo(arquivo)
        );
    }

    #[test]
    fn pasta_existente_pede_abertura_da_pasta() {
        let t = Temp::novo("pasta");
        let pasta = t.caminho("Videos");
        std::fs::create_dir_all(&pasta).unwrap();

        assert_eq!(
            alvo_para_abrir(&pasta).unwrap(),
            Alvo::AbrirPasta(pasta)
        );
    }

    #[test]
    fn caminho_que_sumiu_do_disco_da_erro_com_o_caminho_na_mensagem() {
        // O caso real: o índice tem o arquivo, mas ele foi apagado entre a
        // leitura e o clique. O erro precisa dizer **qual** arquivo, senão a
        // pessoa não sabe o que fazer.
        let t = Temp::novo("sumiu");
        let fantasma = t.caminho("nao-existe.mp4");

        match alvo_para_abrir(&fantasma) {
            Err(Error::NotFound(texto)) => {
                assert!(
                    texto.contains("nao-existe.mp4"),
                    "a mensagem precisa citar o arquivo, veio: {texto}"
                );
            }
            outro => panic!("esperava NotFound, veio {outro:?}"),
        }
    }

    #[test]
    fn erro_de_arquivo_sumido_fala_de_uso_e_nao_de_codigo() {
        // Contrato com a tela: a pessoa lê `user_message`, não o `Debug`.
        let t = Temp::novo("contrato");
        let fantasma = t.caminho("sumido.bin");
        let erro = alvo_para_abrir(&fantasma).unwrap_err();
        let texto = erro.user_message();

        assert!(texto.contains("não está mais"), "veio: {texto}");
        assert!(
            !texto.to_lowercase().contains("os error") && !texto.contains("code:"),
            "a mensagem não pode vazar código do sistema: {texto}"
        );
    }

    #[test]
    fn selecionar_poe_aspas_so_no_caminho_e_nunca_no_select() {
        // O defeito real, em produção: o Explorer abriu **Documentos**.
        //
        // `Command::arg("/select,C:\Users\Ana\Meu Drive\x.zip")` requota o
        // token inteiro porque ele tem espaço, e o Explorer recebia
        //   "/select,C:\Users\Ana\Meu Drive\x.zip"
        // — aspa na posição 0, `/select` não reconhecido, pasta padrão.
        let caminho = PathBuf::from(r"C:\Users\Ana\Meu Drive (a@gmail.com)\Spawn\x.zip");
        let linha = parametros_do_explorer(&Alvo::SelecionarArquivo(caminho.clone()));

        assert!(
            linha.starts_with("/select,\""),
            "a linha tem de começar com /select,\" — veio: {linha}"
        );
        assert!(linha.ends_with('"'), "o caminho tem de fechar entre aspas");
        assert!(
            !linha.starts_with('"'),
            "aspa antes do /select é exatamente o defeito que abriu Documentos"
        );
        assert_eq!(linha, format!("/select,\"{}\"", caminho.display()));
    }

    #[test]
    fn selecionar_sem_espaco_no_caminho_usa_o_mesmo_formato() {
        // Um formato só, sempre. Se o caminho sem espaço usasse o ramo sem
        // aspas, um caminho com espaço cairia no outro ramo sem ninguém notar.
        assert_eq!(
            parametros_do_explorer(&Alvo::SelecionarArquivo(PathBuf::from(
                r"C:\Windows\notepad.exe"
            ))),
            r#"/select,"C:\Windows\notepad.exe""#
        );
    }

    #[test]
    fn abrir_pasta_pede_barra_final_para_nao_selecionar_a_pasta() {
        assert_eq!(
            parametros_do_explorer(&Alvo::AbrirPasta(PathBuf::from(r"C:\Users\Ana\Videos"))),
            r"C:\Users\Ana\Videos\"
        );
        // Já com barra: não duplica.
        assert_eq!(
            parametros_do_explorer(&Alvo::AbrirPasta(PathBuf::from(r"C:\Users\Ana\Videos\"))),
            r"C:\Users\Ana\Videos\"
        );
        // Raiz de disco: duplicar daria `C:\\`, que o Explorer não entende.
        assert_eq!(
            parametros_do_explorer(&Alvo::AbrirPasta(PathBuf::from(r"C:\"))),
            r"C:\"
        );
    }

    #[test]
    fn abrir_usa_raw_arg_e_nunca_arg() {
        // O `arg` requota o argumento com espaço e foi o que embrulhou o
        // `/select,` — o Explorer recebeu `"/select,..."` e abriu Documentos.
        //
        // `raw_arg` anexa o texto sem cotação. Se alguém voltar a usar `arg`,
        // o defeito volta inteiro e o teste de formato (`parametros_do_explorer`)
        // **não** pega: ele estaria certo, e a entrega é que erra.
        let fonte = include_str!("abrir.rs");
        let corpo = fonte
            .split("fn abrir_alvo")
            .nth(1)
            .and_then(|t| t.split("#[cfg(not(windows))]").next())
            .expect("corpo de abrir_alvo");

        assert!(
            corpo.contains("raw_arg"),
            "abrir_alvo precisa entregar a linha com raw_arg"
        );
        assert!(
            !corpo.contains(".arg("),
            "abrir_alvo voltou a usar .arg(), que requota o argumento"
        );
    }

    #[test]
    fn caminho_vazio_nao_abre_a_pasta_do_programa() {
        // `Path::new("")` no Windows é aceito por muita API e resolve para o
        // diretório atual. Abrir "a pasta onde o Guilume está" quando a pessoa
        // pediu um arquivo seria confuso e silencioso.
        let erro = alvo_para_abrir(Path::new("")).unwrap_err();
        assert!(matches!(erro, Error::NotFound(_)), "veio {erro:?}");
    }
}
