import { test } from "node:test";
import assert from "node:assert/strict";
import { CYAN, ROUGE, couleurStress, hexVersRvb, melanger, rvbVersHex } from "../src/couleur.ts";

test("lecture et écriture d'une couleur hexadécimale", () => {
  assert.deepEqual(hexVersRvb("#6a9bb8"), [106, 155, 184]);
  assert.equal(rvbVersHex([224, 53, 69]), "#e03545");
  assert.throws(() => hexVersRvb("bleu"));
});

test("les extrémités de l'interpolation sont les couleurs Void Glow", () => {
  assert.equal(couleurStress(0), CYAN);
  assert.equal(couleurStress(1), ROUGE);
});

test("le milieu est la moyenne arrondie des deux couleurs", () => {
  // (106+224)/2=165, (155+53)/2=104, (184+69)/2=126,5 → 127
  assert.equal(melanger(CYAN, ROUGE, 0.5), "#a5687f");
});

test("le stress est borné entre 0 et 1", () => {
  assert.equal(couleurStress(-3), CYAN);
  assert.equal(couleurStress(7), ROUGE);
});

test("l'interpolation est monotone sur le canal rouge", () => {
  let precedent = -1;
  for (let i = 0; i <= 10; i++) {
    const r = hexVersRvb(couleurStress(i / 10))[0];
    assert.ok(r >= precedent);
    precedent = r;
  }
});
