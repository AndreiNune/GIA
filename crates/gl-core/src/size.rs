//! Tamanhos em bytes e formatação em português do Brasil.
//!
//! Duas decisões que parecem detalhe e não são:
//!
//! * **base 1000**, não 1024. É o que o Explorador do Windows mostra desde o
//!   Windows 10 e o que o usuário espera ao comparar com o Guilume.
//! * **vírgula decimal**: "6,8 GB", nunca "6.8 GB".
//!
//! ```
//! use gl_core::size::format_size;
//!
//! assert_eq!(format_size(6_800_000_000), "6,8 GB");
//! assert_eq!(format_size(512), "512 B");
//! assert_eq!(format_size(0), "0 B");
//! ```

/// Unidades na ordem em que crescem.
const UNIDADES: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

/// Formata um tamanho em bytes para leitura humana.
///
/// Até 999 bytes mostra o número inteiro; daí em diante uma casa decimal,
/// que é o suficiente para o usuário decidir e evita ruído ("6,83 GB").
pub fn format_size(bytes: u64) -> String {
    if bytes < 1000 {
        return format!("{bytes} B");
    }

    let mut valor = bytes as f64;
    let mut unidade = 0usize;
    while valor >= 1000.0 && unidade + 1 < UNIDADES.len() {
        valor /= 1000.0;
        unidade += 1;
    }

    // 6.80 -> "6,8" | 6.00 -> "6" | 6.95 -> "7" quando arredonda para cima
    let texto = format!("{valor:.1}");
    let texto = texto.replace('.', ",");
    let texto = texto.strip_suffix(",0").unwrap_or(&texto).to_string();
    format!("{texto} {}", UNIDADES[unidade])
}

/// Interpreta o que a pessoa digitou num filtro ("maior que 500 MB").
///
/// Aceita `500`, `500 b`, `500kb`, `1,5 GB`, `1.5gb` e devolve bytes.
/// Devolve [`None`] quando não dá para entender — a interface mostra
/// "não entendi o tamanho" em vez de fingir que entendeu.
pub fn parse_size(texto: &str) -> Option<u64> {
    let limpo = texto.trim().to_lowercase().replace(' ', "");
    if limpo.is_empty() {
        return None;
    }

    let (numero, sufixo) = split_numero_sufixo(&limpo);
    let valor: f64 = numero.replace(',', ".").parse().ok()?;
    if valor < 0.0 {
        return None;
    }

    let multiplicador = match sufixo {
        "" | "b" => 1.0,
        "k" | "kb" => 1e3,
        "m" | "mb" => 1e6,
        "g" | "gb" => 1e9,
        "t" | "tb" => 1e12,
        _ => return None,
    };

    Some((valor * multiplicador).round() as u64)
}

fn split_numero_sufixo(texto: &str) -> (&str, &str) {
    let corte = texto
        .find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
        .unwrap_or(texto.len());
    (&texto[..corte], &texto[corte..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formata_com_virgula_decimal() {
        assert_eq!(format_size(6_832_000_000), "6,8 GB");
        assert_eq!(format_size(1_500_000), "1,5 MB");
    }

    #[test]
    fn formata_sem_casa_decimal_quando_e_redondo() {
        assert_eq!(format_size(2_000_000_000), "2 GB");
        assert_eq!(format_size(1_000), "1 KB");
    }

    #[test]
    fn bytes_pequenos_ficam_inteiros() {
        assert_eq!(format_size(999), "999 B");
        assert_eq!(format_size(1000), "1 KB");
    }

    #[test]
    fn le_o_que_a_pessoa_digitou() {
        assert_eq!(parse_size("500"), Some(500));
        assert_eq!(parse_size("500 MB"), Some(500_000_000));
        assert_eq!(parse_size("1,5 GB"), Some(1_500_000_000));
        assert_eq!(parse_size("1.5gb"), Some(1_500_000_000));
        assert_eq!(parse_size("2 TB"), Some(2_000_000_000_000));
    }

    #[test]
    fn recusa_o_que_nao_entende() {
        assert_eq!(parse_size(""), None);
        assert_eq!(parse_size("grande"), None);
        assert_eq!(parse_size("500 xyz"), None);
    }
}
