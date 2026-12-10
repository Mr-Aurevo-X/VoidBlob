import { useEffect, useRef } from "react";
import { APPARENCES, IPS, ecart, rapprocher } from "./apparence.ts";
import type { Apparence, Humeur } from "./apparence.ts";
import { NUIT, ROUGE } from "./couleur.ts";
import { calculerScene, fermetureClignement } from "./scene.ts";
import type { Scene } from "./scene.ts";

interface Props {
  humeur: Humeur;
  /** Vrai quand la fenêtre est cachée : plus aucune image n'est calculée. */
  enPause: boolean;
  /** Incrémenté à chaque clic : déclenche un petit sursaut. */
  sursaut: number;
}

/** Constante de temps des transitions : 95 % du chemin en ~550 ms. */
const TAU = 0.18;
const DUREE_SURSAUT = 0.45;

type Refs = Record<
  | "groupe" | "halo" | "corps" | "corpsG" | "sourcils" | "bouche" | "jg" | "jd" | "og" | "od" | "rg" | "rd"
  | "s0" | "s1" | "s2" | "h0" | "h1" | "z0" | "z1" | "z2",
  SVGElement | null
>;

function poser(el: SVGElement | null, attrs: Record<string, string | number>) {
  if (!el) return;
  for (const k in attrs) el.setAttribute(k, String(attrs[k]));
}

function dessiner(r: Refs, s: Scene) {
  const n = (v: number) => (Math.round(v * 100) / 100).toString();
  poser(r.groupe, { transform: `translate(${n(s.decalage.x)} ${n(s.decalage.y)})` });
  poser(r.halo, { r: n(s.halo.r), opacity: n(s.halo.opacite) });
  poser(r.h0, { "stop-color": s.couleur });
  poser(r.h1, { "stop-color": s.couleur });
  poser(r.s0, { "stop-color": s.couleurClaire });
  poser(r.s1, { "stop-color": s.couleur });
  poser(r.s2, { "stop-color": s.couleurSombre });
  poser(r.corpsG, { opacity: n(s.opacite) });
  poser(r.corps, { d: s.corps });
  poser(r.sourcils, { d: s.sourcils.d, opacity: n(s.sourcils.opacite) });
  poser(r.bouche, { d: s.bouche });
  const [g, d] = s.yeux;
  poser(r.og, { cx: n(g.cx), cy: n(g.cy), rx: n(g.rx), ry: n(g.ry) });
  poser(r.od, { cx: n(d.cx), cy: n(d.cy), rx: n(d.rx), ry: n(d.ry) });
  const reflet = (o: typeof g) => ({ cx: n(o.cx - o.rx * 0.3), cy: n(o.cy - o.ry * 0.4), r: n(o.rx * 0.38), opacity: n(s.reflets) });
  poser(r.rg, reflet(g));
  poser(r.rd, reflet(d));
  const j = s.joues;
  poser(r.jg, { cx: n(50 - j.dx), cy: n(j.cy), r: n(j.r), opacity: n(j.opacite) });
  poser(r.jd, { cx: n(50 + j.dx), cy: n(j.cy), r: n(j.r), opacity: n(j.opacite) });
  [r.z0, r.z1, r.z2].forEach((el, i) => {
    const z = s.zzz[i];
    poser(el, { x: n(z.x), y: n(z.y), "font-size": n(z.taille), opacity: n(z.opacite), fill: s.couleurClaire });
  });
}

export function Blob({ humeur, enPause, sursaut }: Props) {
  const refs = useRef<Refs>({} as Refs);
  const lier = (k: keyof Refs) => (el: SVGElement | null) => {
    refs.current[k] = el;
  };
  const actuelle = useRef<Apparence>(APPARENCES[humeur]);
  const humeurRef = useRef(humeur);
  const sursautDebut = useRef(-10);
  const relancer = useRef<() => void>(() => {});

  // Nouvelle humeur ou nouveau clic : on relance la boucle si elle s'était arrêtée.
  useEffect(() => {
    humeurRef.current = humeur;
    relancer.current();
  }, [humeur]);

  useEffect(() => {
    if (sursaut > 0) {
      sursautDebut.current = performance.now() / 1000;
      relancer.current();
    }
  }, [sursaut]);

  useEffect(() => {
    if (enPause) return;
    let minuterie: number | undefined;
    let dernier = performance.now();
    let prochainClignement = dernier / 1000 + 1.5;
    let debutClignement = -10;

    const image = () => {
      minuterie = undefined;
      if (document.hidden) return;
      const maintenant = performance.now();
      const t = maintenant / 1000;
      const dt = Math.min(0.25, (maintenant - dernier) / 1000);
      dernier = maintenant;
      const cible = APPARENCES[humeurRef.current];
      actuelle.current = rapprocher(actuelle.current, cible, dt, TAU);
      const a = actuelle.current;

      if (a.cligne > 0.5 && t >= prochainClignement) {
        debutClignement = t;
        // Parfois un double clignement, sinon une pause de 2,5 à 6,5 s.
        prochainClignement = t + (Math.random() < 0.15 ? 0.3 : 2.5 + Math.random() * 4);
      }
      const ecoule = t - sursautDebut.current;
      const sursautNiveau = ecoule >= 0 && ecoule < DUREE_SURSAUT ? 1 - ecoule / DUREE_SURSAUT : 0;
      dessiner(refs.current, calculerScene(a, t, fermetureClignement(t, debutClignement), sursautNiveau));

      const ips = IPS[humeurRef.current];
      // Humeur immobile (veille de jeu) : on s'arrête une fois la transition terminée.
      if (ips === 0 && sursautNiveau === 0 && ecart(a, cible) < 0.005) return;
      minuterie = window.setTimeout(image, 1000 / (ips || 30));
    };

    const demarrer = () => {
      if (minuterie !== undefined || document.hidden) return;
      dernier = performance.now();
      image();
    };
    relancer.current = demarrer;
    const surVisibilite = () => {
      if (document.hidden) {
        window.clearTimeout(minuterie);
        minuterie = undefined;
      } else demarrer();
    };
    document.addEventListener("visibilitychange", surVisibilite);
    demarrer();
    return () => {
      document.removeEventListener("visibilitychange", surVisibilite);
      window.clearTimeout(minuterie);
      minuterie = undefined;
      relancer.current = () => {};
    };
  }, [enPause]);

  return (
    <svg className="blob-svg" viewBox="0 0 100 100" aria-label={`Blob, humeur : ${humeur}`}>
      <defs>
        <radialGradient id="degrade-halo">
          <stop ref={lier("h0")} offset="0" stopOpacity="0.55" />
          <stop ref={lier("h1")} offset="1" stopOpacity="0" />
        </radialGradient>
        <radialGradient id="degrade-corps" cx="0.4" cy="0.36" r="0.72">
          <stop ref={lier("s0")} offset="0" />
          <stop ref={lier("s1")} offset="0.62" />
          <stop ref={lier("s2")} offset="1" />
        </radialGradient>
      </defs>
      <g ref={lier("groupe")}>
        <circle ref={lier("halo")} cx="50" cy="54" fill="url(#degrade-halo)" />
        <g ref={lier("corpsG")}>
          <path ref={lier("corps")} className="corps" fill="url(#degrade-corps)" />
          <circle ref={lier("jg")} fill={ROUGE} />
          <circle ref={lier("jd")} fill={ROUGE} />
          <path ref={lier("sourcils")} fill="none" stroke={NUIT} strokeWidth="1.3" strokeLinecap="round" />
          <ellipse ref={lier("og")} fill={NUIT} />
          <ellipse ref={lier("od")} fill={NUIT} />
          <circle ref={lier("rg")} fill="#ffffff" />
          <circle ref={lier("rd")} fill="#ffffff" />
          <path ref={lier("bouche")} fill={NUIT} stroke={NUIT} strokeWidth="1.3" strokeLinejoin="round" strokeLinecap="round" />
        </g>
        {(["z0", "z1", "z2"] as const).map((k) => (
          <text key={k} ref={lier(k)} className="zzz" textAnchor="middle">
            z
          </text>
        ))}
      </g>
    </svg>
  );
}
