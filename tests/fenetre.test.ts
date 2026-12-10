import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const fenetre = conf.app.windows[0];

test("la fenêtre est transparente, sans bordure et toujours au-dessus", () => {
  assert.equal(fenetre.transparent, true);
  assert.equal(fenetre.decorations, false);
  assert.equal(fenetre.alwaysOnTop, true);
  assert.equal(fenetre.shadow, false);
});

test("aucune connexion réseau n'est autorisée par la CSP", () => {
  const csp: string = conf.app.security.csp;
  assert.match(csp, /default-src 'self'/);
  assert.doesNotMatch(csp, /https?:\/\/(?!ipc\.localhost)/);
});
