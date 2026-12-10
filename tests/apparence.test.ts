import { test } from "node:test";
import assert from "node:assert/strict";
import { APPARENCES, HUMEURS, IPS, ecart, rapprocher } from "../src/apparence.ts";
import { calculerScene, fermetureClignement } from "../src/scene.ts";

test("chaque humeur a une apparence et une cadence d'au plus 30 images/s", () => {
  for (const h of HUMEURS) {
    assert.ok(APPARENCES[h]);
    assert.ok(IPS[h] >= 0 && IPS[h] <= 30);
  }
  assert.equal(IPS.veille_jeu, 0);
});

test("la transition converge en douceur vers la cible", () => {
  const de = APPARENCES.content;
  const vers = APPARENCES.essouffle;
  const apres100ms = rapprocher(de, vers, 0.1, 0.18);
  assert.ok(ecart(apres100ms, vers) > 0.3, "pas de saut brutal");
  let a = de;
  for (let i = 0; i < 20; i++) a = rapprocher(a, vers, 0.05, 0.18); // 1 s
  assert.ok(ecart(a, vers) < 0.01);
});

test("le clignement ferme puis rouvre les yeux", () => {
  assert.equal(fermetureClignement(0, 1), 0);
  assert.ok(Math.abs(fermetureClignement(1.08, 1) - 1) < 1e-9);
  assert.equal(fermetureClignement(1.2, 1), 0);
});

test("en veille de jeu, la scène est figée et presque invisible", () => {
  const a = APPARENCES.veille_jeu;
  assert.equal(calculerScene(a, 1).corps, calculerScene(a, 1).corps);
  assert.ok(calculerScene(a, 0).opacite <= 0.3);
  assert.ok(calculerScene(a, 0).halo.opacite <= 0.1);
});

test("la couleur passe au rouge quand le blob est essoufflé", () => {
  assert.equal(calculerScene(APPARENCES.content, 0).couleur, "#6a9bb8");
  assert.equal(calculerScene(APPARENCES.essouffle, 0).couleur, "#e03545");
});
