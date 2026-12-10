/** Distance (en pixels) au-delà de laquelle un appui devient un glisser. */
export const SEUIL_GLISSER = 4;

/** Vrai si le pointeur s'est assez éloigné du point d'appui pour lancer un glisser. */
export function estUnGlisser(x0: number, y0: number, x: number, y: number): boolean {
  return Math.hypot(x - x0, y - y0) >= SEUIL_GLISSER;
}
