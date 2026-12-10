import { test } from "node:test";
import assert from "node:assert/strict";
import { estUnGlisser, SEUIL_GLISSER } from "../src/drag.ts";

test("un petit tremblement n'est pas un glisser", () => {
  assert.equal(estUnGlisser(10, 10, 11, 12), false);
});

test("au-delà du seuil, c'est un glisser", () => {
  assert.equal(estUnGlisser(10, 10, 10 + SEUIL_GLISSER, 10), true);
});
