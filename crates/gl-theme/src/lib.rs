//! # gl-theme — tema da GUI do Guilume
//!
//! Tradução fiel do sistema de design usado no protótipo web
//! (`apps/prototype/src/theme/tokens.css`). A ideia é simples: **um** conjunto
//! de nomes semânticos ([`tokens::Tokens`]) e duas paletas ([`palette`]).
//!
//! ```no_run
//! use gl_theme::{Theme, ThemeMode};
//!
//! let mut theme = Theme::new(ThemeMode::Escuro);
//! // dentro do update():
//! let ctx = egui::Context::default();
//! theme.apply(&ctx);
//! ```
//!
//! Regras que valem nas duas versões:
//! * nenhum widget conhece cor literal — só token semântico;
//! * na versão escura o dourado nunca vira fundo grande;
//! * foco sempre visível (anel de 3 px);
//! * selos de confiança têm cor fixa: verde = verificado, âmbar = estimado.

pub mod custom;
pub mod palette;
pub mod tokens;
pub mod widgets;

pub use custom::{tokens_from_accent, Accent, CategoryColor, Look};
pub use palette::rgb;
pub use tokens::{RadiusRole, Tokens, Trust};

use egui::{Context, Rounding, Stroke, Visuals};

/// Qual das duas versões está ativa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// Branco + azul-céu.
    Claro,
    /// Preto + amarelo/dourado.
    #[default]
    Escuro,
}

impl ThemeMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::Claro => Self::Escuro,
            Self::Escuro => Self::Claro,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Claro => "Clara",
            Self::Escuro => "Escura",
        }
    }
}

/// Tokens resolvidos para o modo atual + aplicação no `egui::Context`.
///
/// Duas formas de usar:
/// * [`Theme::new`] — paleta da casa (azul-céu no claro, dourado no escuro);
/// * [`Theme::with_accent`] — a cor escolhida pelo usuário, com a paleta
///   derivada automaticamente e legível em qualquer matiz.
#[derive(Clone, Debug)]
pub struct Theme {
    mode: ThemeMode,
    tokens: Tokens,
    /// cor escolhida pelo usuário para o modo atual
    accent: Option<Accent>,
    /// ajustes finos da tela de Aparência
    look: Look,
    /// Escala de fonte da interface (acessibilidade).
    pub font_scale: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(ThemeMode::default())
    }
}

impl Theme {
    pub fn new(mode: ThemeMode) -> Self {
        Self {
            mode,
            tokens: Tokens::from_mode(mode),
            accent: None,
            look: Look::default(),
            font_scale: 1.0,
        }
    }

    /// Tema com a cor escolhida pelo usuário (tela Aparência).
    pub fn with_accent(mode: ThemeMode, accent: Accent, look: Look) -> Self {
        Self {
            tokens: tokens_from_accent(mode == ThemeMode::Escuro, accent, look),
            mode,
            accent: Some(accent),
            look,
            font_scale: look.text_scale / 100.0,
        }
    }

    pub fn accent(&self) -> Option<Accent> {
        self.accent
    }

    pub fn look(&self) -> Look {
        self.look
    }

    /// Define a cor do usuário e reconstrói a paleta.
    pub fn set_accent(&mut self, accent: Accent) {
        self.accent = Some(accent);
        self.tokens = tokens_from_accent(self.mode == ThemeMode::Escuro, accent, self.look);
    }

    /// Volta à paleta da casa.
    pub fn clear_accent(&mut self) {
        self.accent = None;
        self.tokens = Tokens::from_mode(self.mode);
    }

    pub fn set_look(&mut self, look: Look) {
        self.look = look;
        self.font_scale = look.text_scale / 100.0;
        if let Some(a) = self.accent {
            self.tokens = tokens_from_accent(self.mode == ThemeMode::Escuro, a, look);
        }
    }

    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    pub fn tokens(&self) -> &Tokens {
        &self.tokens
    }

    pub fn set_mode(&mut self, mode: ThemeMode) {
        self.mode = mode;
        self.tokens = match self.accent {
            Some(a) => tokens_from_accent(mode == ThemeMode::Escuro, a, self.look),
            None => Tokens::from_mode(mode),
        };
    }

    pub fn toggle(&mut self) {
        self.set_mode(self.mode.toggled());
    }

    /// Aplica cores, espaçamento e tipografia no contexto.
    pub fn apply(&self, ctx: &Context) {
        let t = &self.tokens;
        let mut visuals = match self.mode {
            ThemeMode::Claro => Visuals::light(),
            ThemeMode::Escuro => Visuals::dark(),
        };

        // --- janela e painéis ------------------------------------------------
        visuals.panel_fill = t.bg;
        visuals.window_fill = t.surface;
        visuals.extreme_bg_color = t.surface_2;
        visuals.faint_bg_color = t.surface_3;
        visuals.code_bg_color = t.surface_3;
        visuals.window_stroke = Stroke::new(1.0_f32, t.border);
        visuals.window_rounding = Rounding::same(14.0);
        visuals.menu_rounding = Rounding::same(8.0);

        // --- widgets ---------------------------------------------------------
        let w = &mut visuals.widgets;

        w.noninteractive.bg_fill = t.surface;
        w.noninteractive.weak_bg_fill = t.surface_2;
        w.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.divider);
        w.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.text_muted);
        w.noninteractive.rounding = Rounding::same(8.0);

        w.inactive.bg_fill = t.surface;
        w.inactive.weak_bg_fill = t.surface_2;
        w.inactive.bg_stroke = Stroke::new(1.0_f32, t.border_strong);
        w.inactive.fg_stroke = Stroke::new(1.0_f32, t.text_soft);
        w.inactive.rounding = Rounding::same(7.0);

        w.hovered.bg_fill = t.hover_bg;
        w.hovered.weak_bg_fill = t.hover_bg;
        w.hovered.bg_stroke = Stroke::new(1.0_f32, t.text_faint);
        w.hovered.fg_stroke = Stroke::new(1.0_f32, t.text);
        w.hovered.rounding = Rounding::same(7.0);

        w.active.bg_fill = t.active_bg;
        w.active.weak_bg_fill = t.active_bg;
        w.active.bg_stroke = Stroke::new(1.0_f32, t.primary);
        w.active.fg_stroke = Stroke::new(1.0_f32, t.text);
        w.active.rounding = Rounding::same(7.0);

        w.open.bg_fill = t.select_bg;
        w.open.weak_bg_fill = t.select_bg;
        w.open.bg_stroke = Stroke::new(1.0_f32, t.primary_border);
        w.open.fg_stroke = Stroke::new(1.0_f32, t.text);

        // --- seleção e links -------------------------------------------------
        visuals.selection.bg_fill = t.select_bg;
        visuals.selection.stroke = Stroke::new(1.0_f32, t.text);
        visuals.hyperlink_color = t.primary;
        visuals.warn_fg_color = t.warn;
        visuals.error_fg_color = t.danger;

        // --- foco sempre visível ---------------------------------------------
        // egui não tem anel de foco separado: usamos a cor de seleção e a
        // borda de `active` para manter o foco evidente.
        visuals.window_shadow = egui::epaint::Shadow {
            offset: egui::vec2(0.0, 8.0),
            blur: 24.0,
            spread: 0.0,
            color: if self.mode == ThemeMode::Claro {
                egui::Color32::from_black_alpha(28)
            } else {
                egui::Color32::from_black_alpha(120)
            },
        };
        visuals.popup_shadow = visuals.window_shadow;

        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.window_margin = egui::Margin::same(16.0);
        style.spacing.interact_size.y = 32.0;
        ctx.set_style(style);
    }
}

/// Chave usada para guardar a preferência de tema.
pub const THEME_STORAGE_KEY: &str = "guilume.theme";
