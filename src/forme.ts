/** Géométrie du corps : un cercle déformé par deux sinus, lissé en courbes de Bézier. */

export interface Point {
  x: number;
  y: number;
}

/** Facteur de déformation (entre -1 et 1) du rayon à l'angle `angle` et au temps `t` (s). */
export function deformation(angle: number, t: number): number {
  return 0.6 * Math.sin(2 * angle + 1.3 * t) + 0.4 * Math.sin(3 * angle - 0.9 * t + 1.7);
}

/** Points du contour : `n` points autour de (cx, cy), rayon r ± r·ondulation. */
export function contour(cx: number, cy: number, r: number, t: number, ondulation: number, n = 8): Point[] {
  const points: Point[] = [];
  for (let i = 0; i < n; i++) {
    const a = (2 * Math.PI * i) / n;
    const ri = r * (1 + ondulation * deformation(a, t));
    points.push({ x: cx + ri * Math.cos(a), y: cy + ri * Math.sin(a) });
  }
  return points;
}

const f = (v: number) => (Math.round(v * 100) / 100).toString();

/** Chemin SVG fermé passant par tous les points (Catmull-Rom converti en Bézier cubiques). */
export function cheminFerme(p: readonly Point[]): string {
  const n = p.length;
  let d = `M${f(p[0].x)} ${f(p[0].y)}`;
  for (let i = 0; i < n; i++) {
    const p0 = p[(i - 1 + n) % n];
    const p1 = p[i];
    const p2 = p[(i + 1) % n];
    const p3 = p[(i + 2) % n];
    const c1 = { x: p1.x + (p2.x - p0.x) / 6, y: p1.y + (p2.y - p0.y) / 6 };
    const c2 = { x: p2.x - (p3.x - p1.x) / 6, y: p2.y - (p3.y - p1.y) / 6 };
    d += `C${f(c1.x)} ${f(c1.y)} ${f(c2.x)} ${f(c2.y)} ${f(p2.x)} ${f(p2.y)}`;
  }
  return `${d}Z`;
}

export function cheminBlob(cx: number, cy: number, r: number, t: number, ondulation: number): string {
  return cheminFerme(contour(cx, cy, r, t, ondulation));
}
