import { test } from "node:test";
import assert from "node:assert/strict";
import { cheminBlob, contour } from "../src/forme.ts";

test("le contour reste entre r·(1 − ondulation) et r·(1 + ondulation)", () => {
  for (const t of [0, 0.7, 3.3, 12.9]) {
    for (const p of contour(50, 50, 30, t, 0.05)) {
      const d = Math.hypot(p.x - 50, p.y - 50);
      assert.ok(d >= 30 * 0.95 - 1e-9 && d <= 30 * 1.05 + 1e-9, `rayon ${d} hors limites`);
    }
  }
});

test("sans ondulation, le contour est un cercle", () => {
  for (const p of contour(0, 0, 10, 5, 0)) assert.ok(Math.abs(Math.hypot(p.x, p.y) - 10) < 1e-9);
});

test("le chemin est fermé et fait de 8 courbes", () => {
  const d = cheminBlob(50, 50, 30, 1, 0.04);
  assert.match(d, /^M[\d. -]+/);
  assert.ok(d.endsWith("Z"));
  assert.equal(d.split("C").length - 1, 8);
});

test("la forme bouge avec le temps", () => {
  assert.notEqual(cheminBlob(50, 50, 30, 0, 0.04), cheminBlob(50, 50, 30, 1, 0.04));
});
