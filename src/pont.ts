/** Échanges avec la partie Rust. */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { UnlistenFn } from "@tauri-apps/api/event";
import type { Humeur } from "./apparence.ts";

export interface Instantane {
  humeur: Humeur;
  cpu: number | null;
  ram: number | null;
  disque: number | null;
  inactif_s: number | null;
}

export const etatActuel = () => invoke<Instantane>("etat_actuel");

/** Appelé seulement quand l'humeur change (la partie Rust n'envoie rien sinon). */
export const surHumeur = (f: (h: Humeur) => void): Promise<UnlistenFn> => listen<Humeur>("humeur", (e) => f(e.payload));

/** La fenêtre est cachée (icône de notification ou veille de jeu) : l'animation doit s'arrêter. */
export const surVisibilite = (f: (visible: boolean) => void): Promise<UnlistenFn> =>
  listen<boolean>("visible", (e) => f(e.payload));

/** Position du blob dans la fenêtre agrandie, en pixels logiques. */
export interface DispositionBulle {
  dx: number;
  dy: number;
  cote: number;
  en_bas: boolean;
}

export const ouvrirBulle = () => invoke<DispositionBulle>("ouvrir_bulle");
export const fermerBulle = () => invoke<void>("fermer_bulle");

/** La partie Rust a refermé la bulle d'elle-même (changement de taille). */
export const surBulleFermee = (f: () => void): Promise<UnlistenFn> => listen("bulle_fermee", () => f());
