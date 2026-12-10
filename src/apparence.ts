/** Apparence du blob : un jeu de paramètres numériques, interpolés en douceur d'une humeur à l'autre. */

export const HUMEURS = ["content", "gonfle", "essouffle", "affame", "ennuye", "endormi", "veille_jeu"] as const;
export type Humeur = (typeof HUMEURS)[number];

export interface Apparence {
  /** 0 = cyan calme, 1 = rouge. */
  stress: number;
  /** Taille du corps (1 = normale). */
  echelle: number;
  /** Respiration : fréquence (Hz) et amplitude relative du rayon. */
  respVitesse: number;
  respAmplitude: number;
  /** Déformation organique du contour. */
  ondulation: number;
  /** Intensité de la lueur autour du corps. */
  eclat: number;
  /** Opacité du corps. */
  opacite: number;
  /** Ouverture des yeux (0 = fermés). */
  yeux: number;
  /** Sourcils tristes (0 à 1). */
  tristesse: number;
  /** Direction du regard (-1 gauche, 1 droite). */
  regard: number;
  /** Courbure de la bouche (-1 triste, 1 sourire). */
  sourire: number;
  /** Ouverture de la bouche (0 à 1). */
  bouche: number;
  /** Joues tendues (0 à 1). */
  joues: number;
  /** Tremblement (0 à 1). */
  tremblement: number;
  /** Halètement : la bouche s'ouvre et se ferme vite (0 à 1). */
  halete: number;
  /** Bâillements réguliers (0 à 1). */
  baille: number;
  /** « z z z » qui montent (0 à 1). */
  zzz: number;
  /** Clignements des yeux (0 = jamais). */
  cligne: number;
}

export type Cle = keyof Apparence;

const BASE: Apparence = {
  stress: 0,
  echelle: 1,
  respVitesse: 0.22,
  respAmplitude: 0.03,
  ondulation: 0.04,
  eclat: 0.6,
  opacite: 1,
  yeux: 1,
  tristesse: 0,
  regard: 0,
  sourire: 0.6,
  bouche: 0,
  joues: 0,
  tremblement: 0,
  halete: 0,
  baille: 0,
  zzz: 0,
  cligne: 1,
};

export const APPARENCES: Record<Humeur, Apparence> = {
  content: BASE,
  gonfle: { ...BASE, stress: 0.3, echelle: 1.2, respVitesse: 0.3, ondulation: 0.015, sourire: -0.1, joues: 1, eclat: 0.7 },
  essouffle: {
    ...BASE,
    stress: 1,
    respVitesse: 1.1,
    respAmplitude: 0.05,
    ondulation: 0.07,
    eclat: 0.85,
    sourire: -0.2,
    bouche: 0.35,
    halete: 1,
    tremblement: 1,
    tristesse: 0.4,
  },
  affame: { ...BASE, stress: 0.2, echelle: 0.84, respVitesse: 0.18, eclat: 0.45, yeux: 0.85, tristesse: 1, sourire: -0.5, bouche: 0.55 },
  ennuye: { ...BASE, respVitesse: 0.15, eclat: 0.45, yeux: 0.55, regard: 0.8, sourire: 0, baille: 1 },
  endormi: {
    ...BASE,
    respVitesse: 0.12,
    respAmplitude: 0.045,
    ondulation: 0.025,
    eclat: 0.22,
    opacite: 0.75,
    yeux: 0,
    sourire: 0.1,
    bouche: 0.12,
    zzz: 1,
    cligne: 0,
  },
  veille_jeu: {
    ...BASE,
    respAmplitude: 0,
    ondulation: 0.02,
    eclat: 0.08,
    opacite: 0.3,
    yeux: 0,
    sourire: 0.1,
    bouche: 0,
    zzz: 0,
    cligne: 0,
  },
};

/** Images par seconde selon l'humeur : jamais plus de 30, moins quand le blob est calme, 0 en veille de jeu. */
export const IPS: Record<Humeur, number> = {
  content: 20,
  gonfle: 20,
  essouffle: 30,
  affame: 20,
  ennuye: 20,
  endormi: 12,
  veille_jeu: 0,
};

/**
 * Rapproche `actuel` de `cible` après `dt` secondes, avec une constante de temps `tau` :
 * au bout de 3·tau, il reste moins de 5 % de l'écart.
 */
export function rapprocher(actuel: Apparence, cible: Apparence, dt: number, tau: number): Apparence {
  const k = tau <= 0 ? 1 : 1 - Math.exp(-dt / tau);
  const res = { ...actuel };
  for (const c of Object.keys(cible) as Cle[]) res[c] = actuel[c] + (cible[c] - actuel[c]) * k;
  return res;
}

/** Plus grand écart entre deux apparences : sert à savoir si une transition est finie. */
export function ecart(a: Apparence, b: Apparence): number {
  let m = 0;
  for (const c of Object.keys(a) as Cle[]) m = Math.max(m, Math.abs(a[c] - b[c]));
  return m;
}
