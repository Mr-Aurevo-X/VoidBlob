import { useEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Blob } from "./Blob.tsx";
import { HUMEURS } from "./apparence.ts";
import type { Humeur } from "./apparence.ts";
import { estUnGlisser } from "./drag.ts";
import { etatActuel, surHumeur, surVisibilite } from "./pont.ts";

export function App() {
  const [humeur, setHumeur] = useState<Humeur>("content");
  const [sursaut, setSursaut] = useState(0);
  const [visible, setVisible] = useState(true);
  const appui = useRef<{ x: number; y: number } | null>(null);

  // Humeur réelle : lue au démarrage, puis à chaque changement signalé par Rust.
  useEffect(() => {
    let fini = false;
    let arreter: (() => void) | undefined;
    let arreterVisibilite: (() => void) | undefined;
    // S'abonner d'abord, lire ensuite : aucun changement ne peut passer entre les deux.
    void surVisibilite(setVisible).then((f) => (fini ? f() : (arreterVisibilite = f)));
    void surHumeur(setHumeur)
      .then((f) => {
        if (fini) f();
        else arreter = f;
        return etatActuel();
      })
      .then((e) => !fini && setHumeur(e.humeur));
    return () => {
      fini = true;
      arreter?.();
      arreterVisibilite?.();
    };
  }, []);

  // En développement, les touches 1 à 7 forcent une humeur pour régler les apparences.
  useEffect(() => {
    if (!import.meta.env.DEV) return;
    const surTouche = (e: KeyboardEvent) => {
      const i = Number(e.key) - 1;
      if (i >= 0 && i < HUMEURS.length) setHumeur(HUMEURS[i]);
    };
    window.addEventListener("keydown", surTouche);
    return () => window.removeEventListener("keydown", surTouche);
  }, []);

  const surAppui = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    appui.current = { x: e.clientX, y: e.clientY };
  };

  const surMouvement = (e: PointerEvent<HTMLDivElement>) => {
    const debut = appui.current;
    if (!debut || !estUnGlisser(debut.x, debut.y, e.clientX, e.clientY)) return;
    appui.current = null;
    void getCurrentWindow().startDragging();
  };

  const surRelache = () => {
    if (appui.current) setSursaut((n) => n + 1);
    appui.current = null;
  };

  return (
    <div
      className="scene"
      onPointerDown={surAppui}
      onPointerMove={surMouvement}
      onPointerUp={surRelache}
      onPointerCancel={() => (appui.current = null)}
    >
      <Blob humeur={humeur} enPause={!visible} sursaut={sursaut} />
    </div>
  );
}
