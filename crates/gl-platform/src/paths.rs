//! Onde o Guilume guarda os seus dados.
//!
//! Um único lugar: `%LOCALAPPDATA%\Guilume\`.
//!
//! | Arquivo | Para quê |
//! | --- | --- |
//! | `guilume.db` | inventário do disco (SQLite) |
//! | `guilume.log` | registro de execução, para diagnóstico |
//! | `aparencia.json` | cores e preferências escolhidas pela pessoa |
//!
//! O banco fica em `LOCALAPPDATA` de propósito: ele guarda **nomes de caminhos
//! pessoais** e não deve seguir o perfil para outro computador por roaming.

use std::path::PathBuf;

/// Pasta de dados do Guilume, criada se ainda não existir.
pub fn pasta_dados() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("/tmp"))
    };

    base.join("Guilume")
}

/// Caminho do banco, criando a pasta se preciso.
pub fn banco() -> std::io::Result<PathBuf> {
    let pasta = pasta_dados();
    std::fs::create_dir_all(&pasta)?;
    Ok(pasta.join("guilume.db"))
}

/// Caminho do arquivo de aparência.
pub fn aparencia() -> std::io::Result<PathBuf> {
    let pasta = pasta_dados();
    std::fs::create_dir_all(&pasta)?;
    Ok(pasta.join("aparencia.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fica_dentro_de_uma_pasta_com_o_nome_do_programa() {
        let pasta = pasta_dados();
        assert_eq!(pasta.file_name().unwrap(), "Guilume");
    }

    #[test]
    fn banco_tem_nome_estavel() {
        let caminho = banco().unwrap();
        assert_eq!(caminho.file_name().unwrap(), "guilume.db");
    }
}
