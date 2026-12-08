/**
 * Utilidades de cor usadas pelo módulo de aparência.
 *
 * Nada aqui é apresentado ao usuário como "tecnologia": o módulo só precisa
 * produzir uma paleta legível a partir da cor que ele escolher.
 */

export interface HSL {
  h: number; // 0..360
  s: number; // 0..100
  l: number; // 0..100
}

const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

export function normalizeHex(input: string): string {
  let hex = input.trim().replace("#", "");
  if (hex.length === 3) hex = hex.split("").map((c) => c + c).join("");
  if (!/^[0-9a-fA-F]{6}$/.test(hex)) return "#1e90e3";
  return `#${hex.toLowerCase()}`;
}

export function hexToRgb(hex: string): [number, number, number] {
  const h = normalizeHex(hex).slice(1);
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16),
  ];
}

export function rgbToHex(r: number, g: number, b: number): string {
  const to = (v: number) => clamp(Math.round(v), 0, 255).toString(16).padStart(2, "0");
  return `#${to(r)}${to(g)}${to(b)}`;
}

export function hexToHsl(hex: string): HSL {
  const [r0, g0, b0] = hexToRgb(hex);
  const r = r0 / 255;
  const g = g0 / 255;
  const b = b0 / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const d = max - min;
  let h = 0;
  if (d !== 0) {
    if (max === r) h = ((g - b) / d) % 6;
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
  }
  const l = (max + min) / 2;
  const s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
  return { h, s: s * 100, l: l * 100 };
}

export function hslToHex({ h, s, l }: HSL): string {
  const hh = ((h % 360) + 360) % 360;
  const ss = clamp(s, 0, 100) / 100;
  const ll = clamp(l, 0, 100) / 100;
  const c = (1 - Math.abs(2 * ll - 1)) * ss;
  const x = c * (1 - Math.abs(((hh / 60) % 2) - 1));
  const m = ll - c / 2;
  let rgb: [number, number, number];
  if (hh < 60) rgb = [c, x, 0];
  else if (hh < 120) rgb = [x, c, 0];
  else if (hh < 180) rgb = [0, c, x];
  else if (hh < 240) rgb = [0, x, c];
  else if (hh < 300) rgb = [x, 0, c];
  else rgb = [c, 0, x];
  return rgbToHex((rgb[0] + m) * 255, (rgb[1] + m) * 255, (rgb[2] + m) * 255);
}

/** hsl() pronto para CSS, com alfa opcional. */
export function css(hsl: HSL, alpha?: number): string {
  const h = Math.round(((hsl.h % 360) + 360) % 360);
  const s = Math.round(clamp(hsl.s, 0, 100));
  const l = Math.round(clamp(hsl.l, 0, 100) * 10) / 10;
  if (alpha === undefined) return `hsl(${h} ${s}% ${l}%)`;
  return `hsl(${h} ${s}% ${l}% / ${Math.round(alpha * 1000) / 1000})`;
}

export function luminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  const [hi, lo] = la > lb ? [la, lb] : [lb, la];
  return (hi + 0.05) / (lo + 0.05);
}

export function mix(a: string, b: string, t: number): string {
  const [r1, g1, b1] = hexToRgb(a);
  const [r2, g2, b2] = hexToRgb(b);
  return rgbToHex(r1 + (r2 - r1) * t, g1 + (g2 - g1) * t, b1 + (b2 - b1) * t);
}

/** Clareia (dl > 0) ou escurece (dl < 0) preservando matiz e saturação. */
export function shift(hex: string, dl: number): string {
  const c = hexToHsl(hex);
  return hslToHex({ ...c, l: clamp(c.l + dl, 0, 100) });
}

/**
 * Garante contraste mínimo de `hex` sobre `bg`, movendo só a luminosidade.
 * É o que impede o usuário de escolher um amarelo claríssimo e ficar com
 * texto ilegível no fundo branco — sem precisar entender nada de cor.
 */
export function ensureContrast(hex: string, bg: string, min: number): string {
  if (contrast(hex, bg) >= min) return hex;
  const c = hexToHsl(hex);
  const goDark = luminance(bg) > 0.4;
  for (let step = 1; step <= 50; step++) {
    const l = clamp(c.l + (goDark ? -step * 1.6 : step * 1.6), 0, 100);
    const candidate = hslToHex({ ...c, l });
    if (contrast(candidate, bg) >= min) return candidate;
    if (goDark && l <= 0) break;
    if (!goDark && l >= 100) break;
  }
  return goDark ? "#0b0b0d" : "#ffffff";
}

/** Texto legível em cima de uma cor de fundo (botão primário, chip etc.). */
export function readableOn(bg: string): string {
  const white = "#ffffff";
  const ink = "#12100b";
  return contrast(white, bg) >= contrast(ink, bg) ? white : ink;
}

export function isLight(hex: string): boolean {
  return luminance(hex) > 0.42;
}
