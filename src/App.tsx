import { useCallback, useEffect, useRef, useState } from "react";
import type { CSSProperties, PointerEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Blob } from "./Blob.tsx";
import { HUMEURS } from "./apparence.ts";
import type { Humeur } from "./apparence.ts";
import { texteBulle } from "./bulle.ts";
import { estUnGlisser } from "./drag.ts";
import { etatActuel, fermerBulle, ouvrirBulle, surBulleFermee, surHumeur, surVisibilite } from "./pont.ts";
import type { DispositionBulle } from "./pont.ts";

const DUREE_BULLE_MS = 6000;

interface Bulle extends DispositionBulle {
  texte: string;
}

const coteFenetre = () => Math.min(window.innerWidth, window.innerHeight);

/** Abonnements aux événements Rust, désabonnés proprement au démontage. */
function useEvenements(abonner: () => Promise<() => void>[]) {
  useEffect(() => {
    let fini = false;
    const arrets: (() => void)[] = [];
    for (const p of abonner()) void p.then((f) => (fini ? f() : arrets.push(f)));
    return () => {
      fini = true;
      arrets.forEach((f) => f());
    };
  }, []);
}

export function App() {
  const [humeur, setHumeur] = useState<Humeur>("content");
  const [sursaut, setSursaut] = useState(0);
  const [visible, setVisible] = useState(true);
  const [cote, setCote] = useState(coteFenetre);
  const [bulle, setBulle] = useState<Bulle | null>(null);
  const bulleActive = useRef(false);
  const minuterie = useRef<number | undefined>(undefined);
  const appui = useRef<{ x: number; y: number } | null>(null);
  const humeurRef = useRef(humeur);
  humeurRef.current = humeur;

  const oublierBulle = useCallback(() => {
    window.clearTimeout(minuterie.current);
    bulleActive.current = false;
    setBulle(null);
  }, []);

  const fermer = useCallback(async () => {
    if (!bulleActive.current) return;
    oublierBulle();
    await fermerBulle();
  }, [oublierBulle]);

  const ouvrir = useCallback(async () => {
    bulleActive.current = true;
    const etat = await etatActuel();
    const texte = texteBulle({ ...etat, humeur: humeurRef.current }, new Date().getHours());
    const disposition = await ouvrirBulle();
    if (!bulleActive.current) return void fermerBulle();
    setBulle({ ...disposition, texte });
    minuterie.current = window.setTimeout(() => void fermer(), DUREE_BULLE_MS);
  }, [fermer]);

  // Humeur réelle et visibilité : s'abonner d'abord, lire l'état ensuite,
  // pour qu'aucun changement ne passe entre les deux.
  useEvenements(() => {
    const humeurs = surHumeur(setHumeur);
    void humeurs.then(etatActuel).then((e) => setHumeur(e.humeur));
    return [
      humeurs,
      surVisibilite((v) => {
        setVisible(v);
        if (!v) oublierBulle();
      }),
      surBulleFermee(() => {
        oublierBulle();
        window.setTimeout(() => setCote(coteFenetre()), 50);
      }),
    ];
  });

  // La taille du blob suit celle de la fenêtre, sauf quand elle est agrandie pour la bulle.
  useEffect(() => {
    const surRedimension = () => {
      if (!bulleActive.current) setCote(coteFenetre());
    };
    window.addEventListener("resize", surRedimension);
    return () => window.removeEventListener("resize", surRedimension);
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

  const surMouvement = async (e: PointerEvent<HTMLDivElement>) => {
    const debut = appui.current;
    if (!debut || !estUnGlisser(debut.x, debut.y, e.clientX, e.clientY)) return;
    appui.current = null;
    await fermer();
    await getCurrentWindow().startDragging();
  };

  const surRelache = () => {
    if (!appui.current) return;
    appui.current = null;
    setSursaut((n) => n + 1);
    void (bulleActive.current ? fermer() : ouvrir());
  };

  const styleBlob: CSSProperties = bulle
    ? { left: bulle.dx, top: bulle.dy, width: bulle.cote, height: bulle.cote, bottom: "auto", transform: "none" }
    : { width: cote, height: cote };

  return (
    <div
      className="scene"
      onPointerDown={surAppui}
      onPointerMove={(e) => void surMouvement(e)}
      onPointerUp={surRelache}
      onPointerCancel={() => (appui.current = null)}
    >
      {bulle && (
        <div
          className={`zone-bulle ${bulle.en_bas ? "en-bas" : "en-haut"}`}
          style={
            {
              ...(bulle.en_bas ? { top: bulle.dy + bulle.cote * 0.9 } : { height: bulle.dy + bulle.cote * 0.12 }),
              "--queue-x": `${bulle.dx + bulle.cote / 2}px`,
            } as unknown as CSSProperties
          }
        >
          <p className="bulle" role="status">
            {bulle.texte}
          </p>
        </div>
      )}
      <div className="porte-blob" style={styleBlob}>
        <Blob humeur={humeur} enPause={!visible} sursaut={sursaut} />
      </div>
    </div>
  );
}
