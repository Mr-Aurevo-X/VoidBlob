import { test } from "node:test";
import assert from "node:assert/strict";
import { HUMEURS } from "../src/apparence.ts";
import { NOMBRE_PHRASES, duree, pct, texteBulle } from "../src/bulle.ts";
import type { Instantane } from "../src/pont.ts";

const etat = (humeur: Instantane["humeur"], autre: Partial<Instantane> = {}): Instantane => ({
  humeur,
  cpu: 12.4,
  ram: 91.2,
  disque: 93.6,
  inactif_s: 7 * 60 + 20,
  ...autre,
});

/** Toutes les variantes d'une humeur. */
const toutes = (e: Instantane, heure = 14) =>
  Array.from({ length: NOMBRE_PHRASES(e.humeur) }, (_, i) => texteBulle(e, heure, (i + 0.5) / NOMBRE_PHRASES(e.humeur)));

test("format des pourcentages et des durées", () => {
  assert.equal(pct(91.2), "91\u00a0%");
  assert.equal(pct(null), "?\u00a0%");
  assert.equal(duree(20), "quelques secondes");
  assert.equal(duree(440), "7\u00a0min");
  assert.equal(duree(3900), "1\u00a0h\u00a005");
  assert.equal(duree(null), "un moment");
});

test("gonflé : chaque phrase donne la vraie RAM", () => {
  for (const t of toutes(etat("gonfle"))) assert.match(t, /91\u00a0%/);
});

test("essoufflé : chaque phrase donne le vrai CPU", () => {
  for (const t of toutes(etat("essouffle", { cpu: 97.6 }))) assert.match(t, /98\u00a0%/);
});

test("affamé : chaque phrase donne le remplissage du disque", () => {
  for (const t of toutes(etat("affame"))) assert.match(t, /94\u00a0%/);
});

test("ennuyé : chaque phrase donne la durée d'inactivité", () => {
  for (const t of toutes(etat("ennuye"))) assert.match(t, /7\u00a0min/);
});

test("endormi : l'heure la nuit, la durée de sieste le jour", () => {
  for (const t of toutes(etat("endormi"), 2)) assert.match(t, /2\u00a0h/);
  for (const t of toutes(etat("endormi", { inactif_s: 1500 }), 15)) assert.match(t, /25\u00a0min/);
});

test("content : au moins un chiffre réel dans chaque phrase", () => {
  for (const t of toutes(etat("content"))) assert.match(t, /(12|91)\u00a0%/);
});

test("une phrase courte pour chaque humeur, même avec des chiffres manquants", () => {
  for (const h of HUMEURS) {
    const vide = etat(h, { cpu: null, ram: null, disque: null, inactif_s: null });
    for (const t of [...toutes(etat(h)), ...toutes(vide)]) {
      assert.ok(t.length > 10 && t.length <= 80, `trop long ou vide : « ${t} »`);
      assert.doesNotMatch(t, /undefined|NaN|null/);
    }
  }
});

test("le choix de variante reste dans les bornes", () => {
  assert.ok(texteBulle(etat("content"), 14, 1));
  assert.ok(texteBulle(etat("content"), 14, -1));
});
