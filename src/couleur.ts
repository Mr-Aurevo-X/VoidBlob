/** Couleurs Void Glow. */
export const CYAN = "#6a9bb8";
export const ROUGE = "#e03545";
export const BLANC = "#ffffff";
export const NUIT = "#0e161e";

export type Rvb = readonly [number, number, number];

const borner = (v: number, min = 0, max = 1) => Math.min(max, Math.max(min, v));

export function hexVersRvb(hex: string): Rvb {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) throw new Error(`couleur invalide : ${hex}`);
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function rvbVersHex([r, v, b]: Rvb): string {
  const canal = (c: number) => Math.round(borner(c, 0, 255)).toString(16).padStart(2, "0");
  return `#${canal(r)}${canal(v)}${canal(b)}`;
}

/** Interpolation linéaire entre deux couleurs ; t est borné entre 0 et 1. */
export function melanger(a: string, b: string, t: number): string {
  const k = borner(t);
  const ca = hexVersRvb(a);
  const cb = hexVersRvb(b);
  return rvbVersHex([0, 1, 2].map((i) => ca[i] + (cb[i] - ca[i]) * k) as unknown as Rvb);
}

/** Couleur du blob selon son niveau de stress : 0 = cyan calme, 1 = rouge. */
export function couleurStress(stress: number): string {
  return melanger(CYAN, ROUGE, stress);
}
