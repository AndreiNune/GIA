//! Gravação da leitura no banco, em lotes.
//!
//! ## Por que em lotes
//!
//! Uma transação por arquivo, num disco com 1 milhão de arquivos, significa
//! 1 milhão de `fsync`: horas. Em lotes de 2.000, são 500 transações:
//! segundos. A memória do lote é pequena (2.000 × ~200 bytes ≈ 400 KB).
//!
//! ## O que acontece com registro antigo
//!
//! A leitura **não apaga** o que existia. Ela atualiza o que ainda está lá e
//! marca `visto_em`. O que sumiu do disco continua no banco até a próxima
//! compactação (Etapa 3), o que permite responder "este arquivo existia ontem
//! e não existe mais" e desfazer uma organização.

use gl_core::Result;
use gl_store::{ArquivoNovo, Db};
use std::path::Path;

/// Quantos arquivos por transação.
pub const TAMANHO_DO_LOTE: usize = 2_000;

/// Caminho da raiz de um disco a partir da letra (`"C:"` → `C:\`).
pub fn raiz_do_disco(letra: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(format!("{}\\", letra.trim_end_matches('\\')))
}

/// `true` quando o caminho parece ser uma raiz de disco (`C:\`).
pub fn e_raiz_de_disco(caminho: &Path) -> bool {
    let texto = caminho.to_string_lossy();
    let bytes = texto.as_bytes();
    bytes.len() == 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Marca no banco que a pasta acabou de ser lida.
pub fn marcar_lida(db: &mut Db, volume_id: i64, caminho: &Path) -> Result<()> {
    db.marcar_pasta_lida(volume_id, &caminho.to_string_lossy())
}

/// Grava uma lista de itens já em memória (usado pela CLI e pelos testes).
pub fn gravar_itens(db: &mut Db, volume_id: i64, itens: &[ArquivoNovo]) -> Result<u64> {
    let mut total = 0;
    for lote in itens.chunks(TAMANHO_DO_LOTE) {
        db.gravar_itens(volume_id, lote)?;
        total += lote.len() as u64;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconhece_raiz_de_disco() {
        assert!(e_raiz_de_disco(Path::new(r"C:\")));
        assert!(!e_raiz_de_disco(Path::new(r"C:\Users")));
    }

    #[test]
    fn raiz_do_disco_termina_com_barra() {
        assert_eq!(raiz_do_disco("E:"), std::path::PathBuf::from(r"E:\"));
        assert_eq!(raiz_do_disco(r"E:\"), std::path::PathBuf::from(r"E:\"));
    }

    #[test]
    fn lote_tem_tamanho_util() {
        assert!(TAMANHO_DO_LOTE >= 500 && TAMANHO_DO_LOTE <= 10_000);
    }
}
