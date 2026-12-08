//! Peças de interface compartilhadas, traduzidas do protótipo web.
//!
//! Cada função aqui corresponde a um componente de
//! `apps/prototype/src/components`: os mesmos nomes, os mesmos tokens.
//! O objetivo é que a GUI do egui não precise reinventar vocabulário visual.

use egui::{
    Align2, Color32, FontId, Frame, Margin, Response, RichText, Rounding, Sense, Stroke, Ui, Vec2,
};

use crate::tokens::{metrics, RadiusRole, Trust};
use crate::Theme;

/// Selo de confiança: pílula com ponto colorido e rótulo.
pub fn trust_pill(ui: &mut Ui, theme: &Theme, trust: Trust) -> Response {
    let t = theme.tokens();
    let (bg, fg) = trust.colors(t);
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.35)))
        .rounding(Rounding::same(999.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("●").size(metrics::FS_XS).color(fg));
                ui.label(RichText::new(trust.label()).size(metrics::FS_XS).color(fg));
            });
        })
        .response
}

/// Rótulo de seção em caixa alta, como no protótipo (`nav-group__label`).
pub fn section_label(ui: &mut Ui, theme: &Theme, text: &str) {
    let t = theme.tokens();
    ui.add_space(metrics::SP_2);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(metrics::FS_2XS)
            .strong()
            .color(t.text_faint),
    );
    ui.add_space(metrics::SP_1);
}

/// Item de navegação da sidebar. Devolve `true` se foi clicado.
///
/// Reproduz `nav-item`: fundo de seleção + barra de acento à esquerda.
pub fn nav_item(ui: &mut Ui, theme: &Theme, icon: &str, label: &str, selected: bool) -> bool {
    let t = theme.tokens();
    let full = Vec2::new(ui.available_width(), 32.0);
    let (rect, response) = ui.allocate_exact_size(full, Sense::click());

    let bg = if selected {
        t.active_bg
    } else if response.hovered() {
        t.hover_bg
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(metrics::R_SM), bg);

    if selected {
        let bar = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.center().y - 9.0),
            Vec2::new(3.0, 18.0),
        );
        ui.painter().rect_filled(bar, Rounding::same(2.0), t.primary);
    }

    let fg = if selected { t.text } else { t.text_soft };
    let icon_fg = if selected { t.primary } else { t.text_muted };
    ui.painter().text(
        egui::pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        icon,
        FontId::proportional(14.0),
        icon_fg,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(metrics::FS_MD),
        fg,
    );

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// Badge/pílula genérica.
pub fn badge(ui: &mut Ui, theme: &Theme, text: &str, fg: Color32, bg: Color32) -> Response {
    let t = theme.tokens();
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, t.border))
        .rounding(Rounding::same(999.0))
        .inner_margin(Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(metrics::FS_2XS).strong().color(fg));
        })
        .response
}

/// Barra de progresso/ocupação. `value` em 0..=1.
pub fn bar(ui: &mut Ui, theme: &Theme, value: f32, color: Option<Color32>, big: bool) {
    let t = theme.tokens();
    let h = if big { 12.0 } else { 8.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(999.0), t.gauge_track);
    let v = value.clamp(0.0, 1.0);
    if v > 0.0 {
        let fill = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * v, h));
        ui.painter()
            .rect_filled(fill, Rounding::same(999.0), color.unwrap_or(t.primary));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Ok,
    Warn,
    Danger,
}

/// Alerta com fundo tonal, equivalente a `alert` no protótipo.
pub fn alert(ui: &mut Ui, theme: &Theme, tone: Tone, title: &str, body: &str) {
    let t = theme.tokens();
    let (bg, fg) = match tone {
        Tone::Info => (t.primary_soft, t.primary),
        Tone::Ok => (t.ok_soft, t.ok),
        Tone::Warn => (t.warn_soft, t.warn),
        Tone::Danger => (t.danger_soft, t.danger),
    };
    Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.35)))
        .rounding(Rounding::same(metrics::R_MD))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong().color(t.text));
                ui.label(RichText::new(body).size(metrics::FS_XS).color(t.text_muted));
            });
        });
}

/// Cartão com cabeçalho, como `card` + `card__head`.
pub fn card<R>(
    ui: &mut Ui,
    theme: &Theme,
    title: &str,
    subtitle: Option<&str>,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let t = theme.tokens();
    Frame::none()
        .fill(t.surface)
        .stroke(t.card_stroke())
        .rounding(t.radius(RadiusRole::Card))
        .inner_margin(Margin::same(0.0))
        .show(ui, |ui| {
            Frame::none()
                .inner_margin(Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).strong().size(metrics::FS_SM).color(t.text));
                        if let Some(s) = subtitle {
                            ui.label(RichText::new(s).size(metrics::FS_XS).color(t.text_muted));
                        }
                    });
                });
            Frame::none()
                .inner_margin(Margin::symmetric(16.0, 0.0))
                .show(ui, |ui| {
                    ui.separator();
                });
            Frame::none()
                .inner_margin(Margin::same(14.0))
                .show(ui, body)
                .inner
        })
        .inner
}

/// Layout de três colunas do shell: rail | sidebar | conteúdo.
///
/// Devolve `(rail, sidebar, main)` para o chamador desenhar cada área. É a
/// mesma grade do protótipo (68 px | 248 px | resto).
pub fn shell_columns(ui: &mut Ui, theme: &Theme) -> (egui::Rect, egui::Rect, egui::Rect) {
    let t = theme.tokens();
    let full = ui.max_rect();
    let rail = egui::Rect::from_min_size(full.min, Vec2::new(metrics::RAIL_W, full.height()));
    let sidebar = egui::Rect::from_min_size(
        egui::pos2(full.min.x + metrics::RAIL_W, full.min.y),
        Vec2::new(metrics::SIDEBAR_W, full.height()),
    );
    let main = egui::Rect::from_min_max(
        egui::pos2(full.min.x + metrics::RAIL_W + metrics::SIDEBAR_W, full.min.y),
        full.max,
    );

    ui.painter().rect_filled(rail, Rounding::ZERO, t.surface_3);
    ui.painter()
        .rect_filled(sidebar, Rounding::ZERO, t.surface);
    ui.painter().rect_filled(main, Rounding::ZERO, t.bg);
    ui.painter()
        .vline(rail.max.x, rail.y_range(), Stroke::new(1.0_f32, t.border));
    ui.painter()
        .vline(sidebar.max.x, sidebar.y_range(), Stroke::new(1.0_f32, t.border));

    (rail, sidebar, main)
}
