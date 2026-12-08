//! Cores personalizadas pelo usuário.
//!
//! Espelha `apps/prototype/src/lib/appearance.tsx` (`buildPalette`): a partir de
//! **uma** cor escolhida pelo usuário, deriva a paleta inteira do modo atual,
//! garantindo legibilidade. É o que faz "qualquer cor funcionar".
//!
//! Regras (as mesmas do protótipo):
//! * fundos, textos e linhas saem do matiz da cor escolhida;
//! * a cor de ação só anda na luminosidade até ficar legível sobre a superfície;
//! * o texto em cima da ação é branco ou escuro, o que der mais contraste.

use egui::Color32;

use crate::tokens::{metrics, RadiusRole, Tokens};

/// Cor escolhida pelo usuário, por modo (claro e escuro guardam cores próprias).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accent {
    pub rgb: [u8; 3],
}

impl Accent {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { rgb: [r, g, b] }
    }

    pub fn from_hex(hex: u32) -> Self {
        Self::new(
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
        )
    }

    pub fn color(&self) -> Color32 {
        Color32::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2])
    }

    pub fn to_hsl(self) -> Hsl {
        let [r, g, b] = self.rgb.map(|v| v as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let mut h = if d == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
        let l = (max + min) / 2.0;
        let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
        Hsl { h, s: s * 100.0, l: l * 100.0 }
    }
}

impl Default for Accent {
    /// Azul-céu padrão do Guilume.
    fn default() -> Self {
        Self::from_hex(0x14_79_C9)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsl {
    pub h: f32,
    pub s: f32,
    pub l: f32,
}

impl Hsl {
    pub fn to_color(self) -> Color32 {
        let h = self.h.rem_euclid(360.0) / 360.0;
        let s = (self.s / 100.0).clamp(0.0, 1.0);
        let l = (self.l / 100.0).clamp(0.0, 1.0);
        if s == 0.0 {
            let v = (l * 255.0).round() as u8;
            return Color32::from_rgb(v, v, v);
        }
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        let f = |t: f32| {
            let t = t.rem_euclid(1.0);
            let v = if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            };
            (v * 255.0).round().clamp(0.0, 255.0) as u8
        };
        Color32::from_rgb(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
    }

    pub fn with_l(self, l: f32) -> Self {
        Self { l: l.clamp(0.0, 100.0), ..self }
    }

    pub fn shifted(self, dl: f32) -> Self {
        self.with_l(self.l + dl)
    }
}

fn luminance(c: Color32) -> f32 {
    let f = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
}

/// Contraste relativo (aproximação WCAG) entre duas cores.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Move a luminosidade até atingir o contraste mínimo pedido.
pub fn ensure_contrast(color: Color32, bg: Color32, min: f32) -> Color32 {
    if contrast(color, bg) >= min {
        return color;
    }
    let hsl = Accent::new(color.r(), color.g(), color.b()).to_hsl();
    let escurecer = luminance(bg) > 0.4;
    for passo in 1..=50 {
        let dl = passo as f32 * 1.6;
        let l = if escurecer { hsl.l - dl } else { hsl.l + dl };
        let candidato = hsl.with_l(l).to_color();
        if contrast(candidato, bg) >= min {
            return candidato;
        }
        if (escurecer && l <= 0.0) || (!escurecer && l >= 100.0) {
            break;
        }
    }
    if escurecer { Color32::from_rgb(0x0b, 0x0b, 0x0d) } else { Color32::WHITE }
}

/// Texto legível em cima de uma cor.
pub fn readable_on(bg: Color32) -> Color32 {
    let branco = Color32::WHITE;
    let tinta = Color32::from_rgb(0x12, 0x10, 0x0b);
    if contrast(branco, bg) >= contrast(tinta, bg) { branco } else { tinta }
}

/// Ajustes finos que o usuário pode fazer na tela de Aparência.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// 0 = fundo mais suave, 50 = padrão, 100 = mais denso
    pub surface: f32,
    /// 0 = cantos retos, 100 = bem arredondados
    pub radius: f32,
    /// 0 = contornos discretos, 100 = marcados
    pub borders: f32,
    /// 90..115 (%)
    pub text_scale: f32,
    pub motion: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self { surface: 50.0, radius: 50.0, borders: 50.0, text_scale: 100.0, motion: true }
    }
}

impl Look {
    /// Raio de canto efetivo, em pontos lógicos (4..16).
    pub fn radius_px(&self) -> f32 {
        4.0 + (self.radius / 100.0) * 12.0
    }

    pub fn font_px(&self, base: f32) -> f32 {
        base * (self.text_scale / 100.0)
    }
}

/// Deriva a paleta completa a partir da cor escolhida.
pub fn tokens_from_accent(is_dark: bool, accent: Accent, look: Look) -> Tokens {
    let a = accent.to_hsl();
    let t = look.surface / 100.0;

    let bg_l = if is_dark { 3.5 + t * 4.5 } else { 98.2 - t * 5.4 };
    let bg = Hsl { h: a.h, s: a.s.min(if is_dark { 14.0 } else { 26.0 }), l: bg_l }.to_color();
    let surface = Hsl {
        h: a.h,
        s: if is_dark { 8.0 } else { 40.0 },
        l: bg_l + if is_dark { 4.0 } else { 3.6 },
    }
    .to_color();

    let text = Hsl {
        h: a.h,
        s: if is_dark { 9.0 } else { 32.0 },
        l: if is_dark { 95.0 - t * 3.0 } else { 9.0 + t * 4.0 },
    }
    .to_color();

    let primario_bruto = if is_dark {
        if a.l < 55.0 { a.shifted(18.0) } else { a }
    } else if a.l > 55.0 {
        a.shifted(-16.0)
    } else {
        a
    };
    let primary = ensure_contrast(primario_bruto.to_color(), surface, 4.6);

    Tokens {
        bg,
        bg_deep: Hsl { h: a.h, s: a.s.min(30.0), l: bg_l + if is_dark { -1.5 } else { -2.2 } }.to_color(),
        surface,
        surface_2: Hsl { h: a.h, s: if is_dark { 8.0 } else { 44.0 }, l: bg_l + if is_dark { 6.5 } else { 5.4 } }.to_color(),
        surface_3: Hsl { h: a.h, s: if is_dark { 9.0 } else { 46.0 }, l: bg_l + if is_dark { 9.5 } else { 7.6 } }.to_color(),
        text,
        text_soft: Hsl { h: a.h, s: if is_dark { 8.0 } else { 26.0 }, l: if is_dark { 86.0 - t * 4.0 } else { 20.0 + t * 4.0 } }.to_color(),
        text_muted: Hsl { h: a.h, s: if is_dark { 8.0 } else { 20.0 }, l: if is_dark { 66.0 - t * 4.0 } else { 44.0 + t * 4.0 } }.to_color(),
        text_faint: Hsl { h: a.h, s: if is_dark { 8.0 } else { 16.0 }, l: if is_dark { 48.0 - t * 3.0 } else { 62.0 + t * 3.0 } }.to_color(),
        on_primary: readable_on(primary),
        border: Hsl { h: a.h, s: 10.0, l: bg_l + 13.0 * (0.25 + look.borders / 100.0 * 1.5) }.to_color(),
        border_strong: Hsl { h: a.h, s: 11.0, l: bg_l + 19.0 * (0.25 + look.borders / 100.0 * 1.5) }.to_color(),
        divider: Hsl { h: a.h, s: 10.0, l: bg_l + 9.0 * (0.25 + look.borders / 100.0 * 1.5) }.to_color(),
        primary,
        primary_hover: if is_dark { a.shifted(6.0).to_color() } else { a.shifted(-6.0).to_color() },
        primary_active: if is_dark { a.shifted(-7.0).to_color() } else { a.shifted(-12.0).to_color() },
        primary_soft: Hsl { h: a.h, s: if is_dark { 34.0 } else { 78.0 }, l: if is_dark { 15.0 } else { 95.5 } }.to_color(),
        primary_border: Hsl { h: a.h, s: if is_dark { 40.0 } else { 62.0 }, l: if is_dark { 30.0 } else { 82.0 } }.to_color(),
        ok: if is_dark { Color32::from_rgb(0x52, 0xc9, 0x9a) } else { ensure_contrast(Color32::from_rgb(0x12, 0x80, 0x5c), surface, 4.6) },
        ok_soft: Hsl { h: 160.0, s: if is_dark { 26.0 } else { 58.0 }, l: if is_dark { 14.0 } else { 93.5 } }.to_color(),
        warn: if is_dark { Color32::from_rgb(0xf0, 0xc0, 0x4b) } else { ensure_contrast(Color32::from_rgb(0x9a, 0x62, 0x06), surface, 4.6) },
        warn_soft: Hsl { h: 42.0, s: if is_dark { 30.0 } else { 76.0 }, l: if is_dark { 14.0 } else { 94.0 } }.to_color(),
        danger: if is_dark { Color32::from_rgb(0xf0, 0x83, 0x7a) } else { ensure_contrast(Color32::from_rgb(0xc3, 0x3a, 0x3a), surface, 4.6) },
        danger_soft: Hsl { h: 4.0, s: if is_dark { 30.0 } else { 70.0 }, l: if is_dark { 15.0 } else { 95.0 } }.to_color(),
        info: primary,
        hover_bg: Hsl { h: a.h, s: if is_dark { 12.0 } else { 38.0 }, l: bg_l + if is_dark { 5.0 } else { 2.0 } }.to_color(),
        active_bg: Hsl { h: a.h, s: if is_dark { 16.0 } else { 44.0 }, l: bg_l + if is_dark { 8.0 } else { 0.5 } }.to_color(),
        select_bg: Hsl { h: a.h, s: if is_dark { 22.0 } else { 50.0 }, l: bg_l + if is_dark { 11.0 } else { -1.5 } }.to_color(),
        focus: primary,
        gauge_track: Hsl { h: a.h, s: 10.0, l: bg_l + if is_dark { 11.0 } else { -8.0 } }.to_color(),
    }
}

/// Cor de cada assunto, escolhida pelo usuário.
#[derive(Clone, Debug, PartialEq)]
pub struct CategoryColor {
    pub id: String,
    pub color: Color32,
    pub icon: String,
}

/// Aplica a cor do assunto nos componentes de lista.
///
/// A cor é usada como acento: fundo tonal + texto legível. Quando o usuário
/// escolhe um tom muito claro, o texto é escurecido na hora.
pub fn category_pair(tokens: &Tokens, color: Color32) -> (Color32, Color32) {
    let fundo = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    let texto = ensure_contrast(color, tokens.surface, 4.5);
    (fundo, texto)
}

impl Tokens {
    /// Atalho para o raio de canto efetivo do `Look` do usuário.
    pub fn radius_with(&self, look: Look, _role: RadiusRole) -> egui::Rounding {
        egui::Rounding::same(look.radius_px())
    }

    /// Escala de texto padrão, respeitando o tamanho escolhido.
    pub fn font_with(&self, look: Look) -> f32 {
        look.font_px(metrics::FS_MD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORES: [u32; 6] = [0x14_79_C9, 0xE8_B9_3F, 0x17_A2_A2, 0xD9_57_8A, 0x6B_72_80, 0xF2_F2_F2];

    #[test]
    fn qualquer_cor_resulta_em_acao_legivel_nos_dois_modos() {
        for hex in CORES {
            let accent = Accent::from_hex(hex);
            for escuro in [true, false] {
                let t = tokens_from_accent(escuro, accent, Look::default());
                let c = contrast(t.primary, t.surface);
                assert!(c >= 4.5, "hex {hex:#08x} escuro={escuro} contraste={c}");
            }
        }
    }

    #[test]
    fn texto_em_cima_da_acao_fica_legivel() {
        for hex in CORES {
            let accent = Accent::from_hex(hex);
            for escuro in [true, false] {
                let t = tokens_from_accent(escuro, accent, Look::default());
                assert!(contrast(t.on_primary, t.primary) >= 4.5);
            }
        }
    }

    #[test]
    fn fundo_escuro_fica_escuro_e_fundo_claro_fica_claro() {
        let accent = Accent::from_hex(0xE8_B9_3F);
        assert!(luminance(tokens_from_accent(true, accent, Look::default()).bg) < 0.05);
        assert!(luminance(tokens_from_accent(false, accent, Look::default()).bg) > 0.8);
    }

    #[test]
    fn texto_principal_sempre_contrasta_com_o_fundo() {
        for hex in CORES {
            let accent = Accent::from_hex(hex);
            for escuro in [true, false] {
                let t = tokens_from_accent(escuro, accent, Look::default());
                assert!(contrast(t.text, t.bg) >= 7.0, "hex {hex:#08x} escuro={escuro}");
            }
        }
    }

    #[test]
    fn look_calcula_raio_e_fonte() {
        let look = Look { radius: 100.0, text_scale: 115.0, ..Look::default() };
        assert_eq!(look.radius_px(), 16.0);
        assert!((look.font_px(13.5) - 15.525).abs() < 0.01);
    }

    #[test]
    fn cores_dos_assuntos_aceitam_tons_claros() {
        let t = tokens_from_accent(false, Accent::from_hex(0x14_79_C9), Look::default());
        // Amarelo bem claro: se o par de cores não ajustasse o texto, sumiria.
        let amarelo_claro = Accent::from_hex(0xF7_F9_7E).color();
        let (_, texto) = category_pair(&t, amarelo_claro);
        assert!(contrast(texto, t.surface) >= 4.5);
    }
}
