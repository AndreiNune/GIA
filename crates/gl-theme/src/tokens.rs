//! Nomes semânticos dos tokens. É isto que os widgets usam.
//!
//! Um widget nunca deve importar `palette::claro::*` diretamente: ele recebe
//! um [`Tokens`] e lê `t.surface`, `t.text_muted`, `t.primary` etc. Assim,
//! acrescentar uma terceira paleta no futuro não exige tocar em widget nenhum.

use egui::{Color32, Rounding};

use crate::palette::{claro, escuro};
use crate::ThemeMode;

/// Espaçamento, raios e tipografia: iguais nas duas versões.
pub mod metrics {
    /// Escala base de espaçamento (4 px).
    pub const SP_1: f32 = 4.0;
    pub const SP_2: f32 = 8.0;
    pub const SP_3: f32 = 12.0;
    pub const SP_4: f32 = 16.0;
    pub const SP_5: f32 = 20.0;
    pub const SP_6: f32 = 24.0;
    pub const SP_7: f32 = 32.0;
    pub const SP_8: f32 = 40.0;
    pub const SP_9: f32 = 56.0;

    pub const R_XS: f32 = 5.0;
    pub const R_SM: f32 = 7.0;
    pub const R_MD: f32 = 10.0;
    pub const R_LG: f32 = 14.0;
    pub const R_XL: f32 = 20.0;

    /// Larguras fixas do shell de navegação.
    pub const RAIL_W: f32 = 68.0;
    pub const SIDEBAR_W: f32 = 248.0;
    pub const TOPBAR_H: f32 = 56.0;
    pub const STATUSBAR_H: f32 = 30.0;

    /// Tamanhos de fonte da interface, em pontos lógicos.
    pub const FS_2XS: f32 = 10.5;
    pub const FS_XS: f32 = 11.5;
    pub const FS_SM: f32 = 12.5;
    pub const FS_MD: f32 = 13.5;
    pub const FS_LG: f32 = 15.0;
    pub const FS_XL: f32 = 19.0;
    pub const FS_2XL: f32 = 26.0;
    pub const FS_3XL: f32 = 34.0;

    /// Anel de foco: espessura do contorno.
    pub const FOCUS_RING: f32 = 3.0;
}

/// Conjunto completo de tokens resolvidos.
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    // superfícies
    pub bg: Color32,
    pub bg_deep: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_3: Color32,

    // tinta
    pub text: Color32,
    pub text_soft: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub on_primary: Color32,

    // linhas
    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,

    // marca e ação
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_active: Color32,
    pub primary_soft: Color32,
    pub primary_border: Color32,

    // estados
    pub ok: Color32,
    pub ok_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub info: Color32,

    // interação
    pub hover_bg: Color32,
    pub active_bg: Color32,
    pub select_bg: Color32,
    pub focus: Color32,
    pub gauge_track: Color32,
}

impl Tokens {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Claro => Self::claro(),
            ThemeMode::Escuro => Self::escuro(),
        }
    }

    pub fn claro() -> Self {
        Self {
            bg: claro::BG,
            bg_deep: claro::BG_DEEP,
            surface: claro::SURFACE,
            surface_2: claro::SURFACE_2,
            surface_3: claro::SURFACE_3,
            text: claro::TEXT,
            text_soft: claro::TEXT_SOFT,
            text_muted: claro::TEXT_MUTED,
            text_faint: claro::TEXT_FAINT,
            on_primary: claro::ON_PRIMARY,
            border: claro::BORDER,
            border_strong: claro::BORDER_STRONG,
            divider: claro::DIVIDER,
            primary: claro::PRIMARY,
            primary_hover: claro::PRIMARY_HOVER,
            primary_active: claro::PRIMARY_ACTIVE,
            primary_soft: claro::PRIMARY_SOFT,
            primary_border: claro::PRIMARY_BORDER,
            ok: claro::OK,
            ok_soft: claro::OK_SOFT,
            warn: claro::WARN,
            warn_soft: claro::WARN_SOFT,
            danger: claro::DANGER,
            danger_soft: claro::DANGER_SOFT,
            info: claro::INFO,
            hover_bg: claro::HOVER_BG,
            active_bg: claro::ACTIVE_BG,
            select_bg: claro::SELECT_BG,
            focus: claro::FOCUS,
            gauge_track: claro::GAUGE_TRACK,
        }
    }

    pub fn escuro() -> Self {
        Self {
            bg: escuro::BG,
            bg_deep: escuro::BG_DEEP,
            surface: escuro::SURFACE,
            surface_2: escuro::SURFACE_2,
            surface_3: escuro::SURFACE_3,
            text: escuro::TEXT,
            text_soft: escuro::TEXT_SOFT,
            text_muted: escuro::TEXT_MUTED,
            text_faint: escuro::TEXT_FAINT,
            on_primary: escuro::ON_PRIMARY,
            border: escuro::BORDER,
            border_strong: escuro::BORDER_STRONG,
            divider: escuro::DIVIDER,
            primary: escuro::PRIMARY,
            primary_hover: escuro::PRIMARY_HOVER,
            primary_active: escuro::PRIMARY_ACTIVE,
            primary_soft: escuro::PRIMARY_SOFT,
            primary_border: escuro::PRIMARY_BORDER,
            ok: escuro::OK,
            ok_soft: escuro::OK_SOFT,
            warn: escuro::WARN,
            warn_soft: escuro::WARN_SOFT,
            danger: escuro::DANGER,
            danger_soft: escuro::DANGER_SOFT,
            info: escuro::INFO,
            hover_bg: escuro::HOVER_BG,
            active_bg: escuro::ACTIVE_BG,
            select_bg: escuro::SELECT_BG,
            focus: escuro::FOCUS,
            gauge_track: escuro::GAUGE_TRACK,
        }
    }

    /// Raio de canto por papel de componente.
    pub fn radius(&self, role: RadiusRole) -> Rounding {
        Rounding::same(match role {
            RadiusRole::Control => metrics::R_SM,
            RadiusRole::Card => metrics::R_LG,
            RadiusRole::Panel => metrics::R_XL,
            RadiusRole::Chip => metrics::R_XL,
        })
    }

    /// Contorno padrão de um card.
    pub fn card_stroke(&self) -> egui::Stroke {
        egui::Stroke::new(1.0_f32, self.border)
    }

    /// Anel de foco (mesma espessura nas duas versões).
    pub fn focus_stroke(&self) -> egui::Stroke {
        egui::Stroke::new(metrics::FOCUS_RING, self.focus)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadiusRole {
    Control,
    Card,
    Panel,
    Chip,
}

/// Selo de confiança exibido em todo número que depende de admin.
///
/// Verde = verificado (MFT, hash), âmbar = estimado, dourado/azul = admin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    Verificado,
    Estimado,
    Admin,
}

impl Trust {
    pub fn colors(&self, t: &Tokens) -> (Color32, Color32) {
        match self {
            Trust::Verificado => (t.ok_soft, t.ok),
            Trust::Estimado => (t.warn_soft, t.warn),
            Trust::Admin => (t.primary_soft, t.primary),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Trust::Verificado => "Verificado",
            Trust::Estimado => "Estimado",
            Trust::Admin => "Admin nesta sessão",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_tem_os_dois_modos() {
        let c = Tokens::claro();
        let e = Tokens::escuro();
        assert_ne!(c.bg, e.bg);
        assert_ne!(c.primary, e.primary);
        // o texto principal nunca coincide com o fundo
        assert_ne!(c.text, c.bg);
        assert_ne!(e.text, e.bg);
    }

    #[test]
    fn raio_por_papel_usa_a_escala() {
        let t = Tokens::claro();
        // papéis diferentes não podem usar o mesmo raio
        assert_ne!(t.radius(RadiusRole::Control), t.radius(RadiusRole::Card));
        assert_ne!(t.radius(RadiusRole::Card), t.radius(RadiusRole::Panel));
        // e as métricas são as mesmas nas duas versões
        let e = Tokens::escuro();
        assert_eq!(t.radius(RadiusRole::Card), e.radius(RadiusRole::Card));
    }

    #[test]
    fn selos_de_confianca_sao_distintos() {
        let t = Tokens::escuro();
        let (v_bg, v_fg) = Trust::Verificado.colors(&t);
        let (e_bg, e_fg) = Trust::Estimado.colors(&t);
        assert_ne!(v_bg, e_bg);
        assert_ne!(v_fg, e_fg);
    }
}
