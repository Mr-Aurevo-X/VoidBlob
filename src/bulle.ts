/** Ce que dit le blob quand on clique dessus : une phrase, avec le vrai chiffre. */
import type { Humeur } from "./apparence.ts";
import type { Instantane } from "./pont.ts";

/** Pourcentage arrondi, avec l'espace insécable française. */
export function pct(v: number | null): string {
  return v === null || !Number.isFinite(v) ? "?\u00a0%" : `${Math.round(v)}\u00a0%`;
}

/** Durée lisible : « 7 min », « 1 h 05 ». */
export function duree(secondes: number | null): string {
  if (secondes === null || !Number.isFinite(secondes)) return "un moment";
  const min = Math.floor(secondes / 60);
  if (min < 1) return "quelques secondes";
  if (min < 60) return `${min}\u00a0min`;
  return `${Math.floor(min / 60)}\u00a0h\u00a0${String(min % 60).padStart(2, "0")}`;
}

type Phrase = (e: Instantane, heure: number) => string;

const PHRASES: Record<Humeur, Phrase[]> = {
  content: [
    (e) => `Tout roule ! CPU à ${pct(e.cpu)}, RAM à ${pct(e.ram)}.`,
    (e) => `Je me sens léger comme une bulle : RAM à ${pct(e.ram)}.`,
    (e) => `Rien à signaler, chef. Le CPU se promène à ${pct(e.cpu)}.`,
  ],
  gonfle: [
    (e) => `J'ai trop mangé : RAM à ${pct(e.ram)}.`,
    (e) => `Je vais éclater… la RAM est à ${pct(e.ram)}.`,
    (e) => `Un onglet de moins, peut-être ? RAM à ${pct(e.ram)}.`,
  ],
  essouffle: [
    (e) => `Pfiou… CPU à ${pct(e.cpu)}, je cours un marathon.`,
    (e) => `Ça chauffe là-dedans : CPU à ${pct(e.cpu)}.`,
    (e) => `Laisse-moi souffler, le CPU est à ${pct(e.cpu)}.`,
  ],
  affame: [
    (e) => `J'ai faim de place : disque à ${pct(e.disque)}.`,
    (e) => `Plus une miette d'espace, disque plein à ${pct(e.disque)}.`,
    (e) => `Un petit ménage ? Le disque est à ${pct(e.disque)}.`,
  ],
  ennuye: [
    (e) => `Ça fait ${duree(e.inactif_s)} que tu ne bouges plus… je compte les pixels.`,
    (e) => `${duree(e.inactif_s)} sans toi. Je regarde le mur.`,
    (e) => `Bâiller, c'est un sport ? ${duree(e.inactif_s)} d'entraînement.`,
  ],
  endormi: [
    (e, h) =>
      h >= 0 && h < 6
        ? `Zzz… il est ${h}\u00a0h, même les processeurs dorment.`
        : `Zzz… ${duree(e.inactif_s)} de calme, je fais la sieste.`,
    (e, h) =>
      h >= 0 && h < 6 ? `Mmh ? ${h}\u00a0h du matin… on se couche ?` : `Hein ? Je rêvais de RAM vide. ${duree(e.inactif_s)} de sieste.`,
  ],
  veille_jeu: [() => `Chut, je dors pendant ton jeu.`],
};

/**
 * @param alea nombre entre 0 et 1 pour choisir la variante (Math.random par défaut)
 * @param heure heure locale, pour l'humeur endormie
 */
export function texteBulle(e: Instantane, heure: number, alea: number = Math.random()): string {
  const choix = PHRASES[e.humeur];
  const i = Math.min(choix.length - 1, Math.floor(Math.max(0, alea) * choix.length));
  return choix[i](e, heure);
}

export const NOMBRE_PHRASES = (h: Humeur) => PHRASES[h].length;
