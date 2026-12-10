import { useRef } from "react";
import type { PointerEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { estUnGlisser } from "./drag.ts";

export function App() {
  const appui = useRef<{ x: number; y: number } | null>(null);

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
    appui.current = null;
  };

  return (
    <div
      className="blob"
      onPointerDown={surAppui}
      onPointerMove={surMouvement}
      onPointerUp={surRelache}
      onPointerCancel={surRelache}
    />
  );
}
