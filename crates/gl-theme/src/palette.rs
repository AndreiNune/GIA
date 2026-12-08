//! Paletas literais das duas versões da interface.
//!
//! Regra: nenhum widget usa estas constantes diretamente. Widgets leem
//! `Theme::tokens()` — os nomes semânticos de [`crate::tokens`]. Trocar uma
//! cor aqui muda as duas versões de uma vez só, exatamente como
//! `apps/prototype/src/theme/tokens.css` faz no protótipo.

use egui::Color32;

/// Constrói uma cor opaca a partir de um literal hexadecimal `0xRRGGBB`.
pub const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

/// Versão clara: branco + azul-céu, com transições de tonalidade.
pub mod claro {
    use super::rgb;
    use egui::Color32;

    // escala de marca (azul-céu)
    pub const BRAND_50: Color32 = rgb(0xF0F8FF);
    pub const BRAND_100: Color32 = rgb(0xDCEFFF);
    pub const BRAND_200: Color32 = rgb(0xB9E0FE);
    pub const BRAND_300: Color32 = rgb(0x86CBFB);
    pub const BRAND_400: Color32 = rgb(0x4AAEF4);
    pub const BRAND_500: Color32 = rgb(0x1E90E3);
    pub const BRAND_600: Color32 = rgb(0x0D72BE);
    pub const BRAND_700: Color32 = rgb(0x0A5795);
    pub const BRAND_800: Color32 = rgb(0x0B4173);
    pub const BRAND_900: Color32 = rgb(0x0D2F52);

    // superfícies
    pub const BG: Color32 = rgb(0xEEF5FC);
    pub const BG_DEEP: Color32 = rgb(0xE2EEFB);
    pub const SURFACE: Color32 = rgb(0xFFFFFF);
    pub const SURFACE_2: Color32 = rgb(0xF6FAFE);
    pub const SURFACE_3: Color32 = rgb(0xEAF3FC);

    // tinta
    pub const TEXT: Color32 = rgb(0x0C2238);
    pub const TEXT_SOFT: Color32 = rgb(0x24405C);
    pub const TEXT_MUTED: Color32 = rgb(0x5B7793);
    pub const TEXT_FAINT: Color32 = rgb(0x8BA4BC);

    // ação
    pub const PRIMARY: Color32 = rgb(0x1479C9);
    pub const PRIMARY_HOVER: Color32 = rgb(0x0F66AE);
    pub const PRIMARY_ACTIVE: Color32 = rgb(0x0B5591);
    pub const PRIMARY_SOFT: Color32 = rgb(0xE2F1FE);
    pub const PRIMARY_BORDER: Color32 = rgb(0xB6DCFA);
    pub const ON_PRIMARY: Color32 = rgb(0xFFFFFF);

    // linhas
    pub const BORDER: Color32 = rgb(0xD8E7F5);
    pub const BORDER_STRONG: Color32 = rgb(0xBCD5EC);
    pub const DIVIDER: Color32 = rgb(0xE6F0FA);

    // estados
    pub const OK: Color32 = rgb(0x12805C);
    pub const OK_SOFT: Color32 = rgb(0xE2F7EF);
    pub const WARN: Color32 = rgb(0x9A6206);
    pub const WARN_SOFT: Color32 = rgb(0xFDF3DF);
    pub const DANGER: Color32 = rgb(0xC33A3A);
    pub const DANGER_SOFT: Color32 = rgb(0xFDECEB);
    pub const INFO: Color32 = rgb(0x1479C9);

    // interação
    pub const HOVER_BG: Color32 = rgb(0xE9F3FD);
    pub const ACTIVE_BG: Color32 = rgb(0xDCECFC);
    pub const SELECT_BG: Color32 = rgb(0xD9ECFD);
    pub const FOCUS: Color32 = rgb(0x2B9AF0);
    pub const GAUGE_TRACK: Color32 = rgb(0xE3EEFA);
}

/// Versão escura: preto + amarelo/dourado.
///
/// O dourado é reservado a marca, ação primária, foco e dados em destaque.
/// Nunca é usado como fundo grande.
pub mod escuro {
    use super::rgb;
    use egui::Color32;

    pub const BRAND_50: Color32 = rgb(0x1E1A10);
    pub const BRAND_100: Color32 = rgb(0x2A2313);
    pub const BRAND_200: Color32 = rgb(0x3B3118);
    pub const BRAND_300: Color32 = rgb(0x5D4A1C);
    pub const BRAND_400: Color32 = rgb(0x8F7021);
    pub const BRAND_500: Color32 = rgb(0xC2992C);
    pub const BRAND_600: Color32 = rgb(0xDFB43C);
    pub const BRAND_700: Color32 = rgb(0xEFC554);
    pub const BRAND_800: Color32 = rgb(0xF7D97E);
    pub const BRAND_900: Color32 = rgb(0xFDEFC2);

    pub const BG: Color32 = rgb(0x08080A);
    pub const BG_DEEP: Color32 = rgb(0x050506);
    pub const SURFACE: Color32 = rgb(0x111114);
    pub const SURFACE_2: Color32 = rgb(0x16161A);
    pub const SURFACE_3: Color32 = rgb(0x1C1C21);

    pub const TEXT: Color32 = rgb(0xF4F1E9);
    pub const TEXT_SOFT: Color32 = rgb(0xDED9CD);
    pub const TEXT_MUTED: Color32 = rgb(0xA49D8D);
    pub const TEXT_FAINT: Color32 = rgb(0x726C60);

    pub const PRIMARY: Color32 = rgb(0xE8B93F);
    pub const PRIMARY_HOVER: Color32 = rgb(0xF2C957);
    pub const PRIMARY_ACTIVE: Color32 = rgb(0xD3A52C);
    pub const PRIMARY_SOFT: Color32 = rgb(0x2A2313);
    pub const PRIMARY_BORDER: Color32 = rgb(0x6A5423);
    pub const ON_PRIMARY: Color32 = rgb(0x17130A);

    pub const BORDER: Color32 = rgb(0x26262D);
    pub const BORDER_STRONG: Color32 = rgb(0x34343D);
    pub const DIVIDER: Color32 = rgb(0x1E1E24);

    pub const OK: Color32 = rgb(0x52C99A);
    pub const OK_SOFT: Color32 = rgb(0x15251F);
    pub const WARN: Color32 = rgb(0xF0C04B);
    pub const WARN_SOFT: Color32 = rgb(0x241F13);
    pub const DANGER: Color32 = rgb(0xF0837A);
    pub const DANGER_SOFT: Color32 = rgb(0x2A1918);
    pub const INFO: Color32 = rgb(0x7DBBF0);

    pub const HOVER_BG: Color32 = rgb(0x1B1B21);
    pub const ACTIVE_BG: Color32 = rgb(0x23232A);
    pub const SELECT_BG: Color32 = rgb(0x332B15);
    pub const FOCUS: Color32 = rgb(0xF0C04B);
    pub const GAUGE_TRACK: Color32 = rgb(0x23232A);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_compila_componentes_na_ordem_certa() {
        assert_eq!(rgb(0x1E90E3), egui::Color32::from_rgb(0x1E, 0x90, 0xE3));
    }

    /// As duas versões precisam manter contraste legível entre texto e fundo.
    /// Usa luminância relativa simples (aproximação de WCAG).
    fn luminance(c: egui::Color32) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
        let (l1, l2) = (luminance(a), luminance(b));
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn texto_principal_tem_contraste_alto_nas_duas_versoes() {
        assert!(contrast(claro::TEXT, claro::BG) >= 7.0, "claro: texto sobre fundo");
        assert!(contrast(escuro::TEXT, escuro::BG) >= 7.0, "escuro: texto sobre fundo");
    }

    #[test]
    fn texto_sobre_acao_primaria_e_legivel() {
        assert!(contrast(claro::ON_PRIMARY, claro::PRIMARY) >= 4.5);
        assert!(contrast(escuro::ON_PRIMARY, escuro::PRIMARY) >= 7.0);
    }

    #[test]
    fn metadados_continuam_legiveis() {
        assert!(contrast(claro::TEXT_MUTED, claro::SURFACE) >= 4.5);
        assert!(contrast(escuro::TEXT_MUTED, escuro::SURFACE) >= 4.5);
    }
}
