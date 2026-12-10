/** Calcul pur de tout ce qu'il faut dessiner, dans un repère 100 × 100. */
import type { Apparence } from "./apparence.ts";
import { BLANC, NUIT, couleurStress, melanger } from "./couleur.ts";
import { cheminBlob } from "./forme.ts";

export const RAYON = 28;
const CX = 50;
const CY = 54;

export interface Oeil {
  cx: number;
  cy: number;
  rx: number;
  ry: number;
}

export interface Scene {
  corps: string;
  couleur: string;
  couleurClaire: string;
  couleurSombre: string;
  opacite: number;
  halo: { r: number; opacite: number };
  decalage: { x: number; y: number };
  yeux: [Oeil, Oeil];
  reflets: number;
  sourcils: { d: string; opacite: number };
  bouche: string;
  joues: { opacite: number; dx: number; cy: number; r: number };
  zzz: { x: number; y: number; taille: number; opacite: number }[];
}

const f = (v: number) => (Math.round(v * 100) / 100).toString();

/** Fermeture des paupières pendant un clignement (0 ouvert → 1 fermé → 0), durée en secondes. */
export function fermetureClignement(t: number, debut: number, duree = 0.16): number {
  const p = (t - debut) / duree;
  if (p <= 0 || p >= 1) return 0;
  return 1 - Math.abs(2 * p - 1);
}

/** Intensité du bâillement (0 à 1), un bâillement d'environ 2 s toutes les 11 s. */
export function bailler(t: number): number {
  const phase = (t % 11) / 11;
  return phase < 0.82 ? 0 : Math.sin((Math.PI * (phase - 0.82)) / 0.18);
}

/**
 * @param a apparence courante (déjà interpolée)
 * @param t temps en secondes
 * @param clignement fermeture due au clignement (0 à 1)
 * @param sursaut réaction au clic (0 à 1, décroît)
 */
export function calculerScene(a: Apparence, t: number, clignement = 0, sursaut = 0): Scene {
  const souffle = 1 + a.respAmplitude * Math.sin(2 * Math.PI * a.respVitesse * t);
  const bond = Math.sin(Math.PI * sursaut);
  const r = RAYON * a.echelle * souffle * (1 + 0.06 * bond);

  const tremble = a.tremblement * 0.7;
  const decalage = {
    x: tremble * (Math.sin(t * 47) + 0.5 * Math.sin(t * 83)),
    y: tremble * 0.5 * Math.sin(t * 61) - 6 * bond,
  };

  const baille = a.baille * bailler(t);
  const halete = a.halete * 0.35 * (0.5 + 0.5 * Math.sin(2 * Math.PI * 2.2 * t));
  const ouvertureBouche = Math.min(1, a.bouche + halete + baille * 0.8 + 0.3 * bond);

  // Les yeux se plissent quand il bâille, se ferment quand il cligne, s'écarquillent au sursaut.
  const ouvertureYeux = Math.max(0.06, Math.min(1.25, a.yeux * (1 - clignement) * (1 - 0.7 * baille) + 0.25 * bond));
  const regard = a.regard * r * 0.14;
  const ex = r * 0.32;
  const ey = CY - r * 0.12;
  const rx = r * 0.085;
  const ry = r * 0.13 * ouvertureYeux;
  const yeux: [Oeil, Oeil] = [
    { cx: CX - ex + regard, cy: ey, rx, ry },
    { cx: CX + ex + regard, cy: ey, rx, ry },
  ];

  // Sourcils tristes : l'extrémité intérieure remonte.
  const sy = ey - r * 0.26;
  const sw = r * 0.13;
  const pente = r * 0.07 * a.tristesse;
  const sourcils = {
    d:
      `M${f(CX - ex - sw + regard)} ${f(sy + pente)}L${f(CX - ex + sw + regard)} ${f(sy - pente)}` +
      `M${f(CX + ex - sw + regard)} ${f(sy - pente)}L${f(CX + ex + sw + regard)} ${f(sy + pente)}`,
    opacite: a.tristesse,
  };

  // Bouche : deux courbes ; confondues quand elle est fermée, écartées quand elle s'ouvre.
  const mx = CX + regard * 0.6;
  const my = CY + r * 0.28;
  const mw = r * 0.17 * (1 - 0.35 * ouvertureBouche);
  const courbe = a.sourire * r * 0.12;
  const h = ouvertureBouche * r * 0.2;
  const bouche =
    `M${f(mx - mw)} ${f(my)}Q${f(mx)} ${f(my + courbe - h)} ${f(mx + mw)} ${f(my)}` +
    `Q${f(mx)} ${f(my + courbe + h)} ${f(mx - mw)} ${f(my)}Z`;

  const zzz = [0, 1, 2].map((k) => {
    const p = (t * 0.22 + k / 3) % 1;
    return {
      x: CX + r * 0.75 + p * 10,
      y: CY - r * 0.9 - p * 16,
      taille: 5 + p * 4,
      opacite: a.zzz * Math.sin(Math.PI * p),
    };
  });

  const couleur = couleurStress(a.stress);
  return {
    corps: cheminBlob(CX, CY, r, t, a.ondulation),
    couleur,
    couleurClaire: melanger(couleur, BLANC, 0.45),
    couleurSombre: melanger(couleur, NUIT, 0.35),
    opacite: a.opacite,
    halo: { r: r * 1.6, opacite: a.eclat },
    decalage,
    yeux,
    reflets: Math.max(0, Math.min(1, (ouvertureYeux - 0.3) / 0.5)),
    sourcils,
    bouche,
    joues: { opacite: a.joues * 0.55, dx: r * 0.58, cy: CY + r * 0.12, r: r * 0.14 },
    zzz,
  };
}
