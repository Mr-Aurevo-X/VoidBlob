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
