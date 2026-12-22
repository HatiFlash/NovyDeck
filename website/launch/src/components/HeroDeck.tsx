"use client";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Copy } from "./content";
import type { Face, LiveDeck } from "../deck3d/live";

const PAGE2 = ["code", "terminal", "folder", "browser", "clipboard", "hotkey", "macro", "cpu", "gpu", "spotify", "steam", "twitch", "gamepad", "webcam", "page-prev"];

/** Deck de l'accueil : D6 en 3D, avec quinze vrais boutons pour le clavier et les lecteurs d'écran. */
export default function HeroDeck({ t, onNight }: { t: Copy; onNight: (on: boolean) => void }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const deck = useRef<LiveDeck | null>(null);
  const [live, setLive] = useState(false);
  const [flat, setFlat] = useState(false);
  const [s, setS] = useState({ mic: true, play: false, vol: 50, lamp: true, onair: false, head: false, ios: true, page: 1 });
  const [last, setLast] = useState<number | null>(null);
  const k = t.keys;

  const faces = useMemo<Face[]>(() => {
    if (s.page === 2) return PAGE2.map((icon) => ({ icon }));
    return [
      { icon: s.mic ? "mic" : "mic-off" }, { icon: s.play ? "pause" : "play" }, { icon: "volume-down", gauge: s.vol }, { icon: "volume-up", gauge: s.vol }, { icon: s.lamp ? "lightbulb-on" : "lightbulb-off" },
      { icon: "obs" }, { icon: "live" }, { icon: s.head ? "headphones" : "speaker" }, { icon: "screenshot" }, { icon: "discord" },
      { icon: "timer" }, { icon: "lock" }, { icon: "launch-app" }, { icon: "settings" }, { icon: "page-next" },
    ];
  }, [s]);

  const press = useCallback((i: number) => {
    setLast(i);
    setS((p) => {
      if (i === 14) return { ...p, page: p.page === 1 ? 2 : 1 };
      if (p.page === 2) return p;
      switch (i) {
        case 0: return { ...p, mic: !p.mic };
        case 1: return { ...p, play: !p.play };
        case 2: return { ...p, vol: Math.max(0, p.vol - 10) };
        case 3: return { ...p, vol: Math.min(100, p.vol + 10) };
        case 4: return { ...p, lamp: !p.lamp };
        case 6: return { ...p, onair: !p.onair };
        case 7: return { ...p, head: !p.head };
        case 13: return { ...p, ios: !p.ios };
        default: return p;
      }
    });
  }, []);

  const names = s.page === 2
    ? [...k.page2, k.prev]
    : [k.mic[s.mic ? 0 : 1], k.play[s.play ? 0 : 1], k.volDown, k.volUp, k.light2, k.obs, k.live[s.onair ? 0 : 1], k.audio[s.head ? 1 : 0], k.shot, k.discord, k.timer, k.lock, k.app, k.styleName, k.next];
  const said = last === null ? t.deckHint
    : last === 14 ? (s.page === 2 ? k.next : k.prev)
    : s.page === 1 && (last === 2 || last === 3) ? k.volume(s.vol)
    : s.page === 1 && last === 4 ? k.light[s.lamp ? 1 : 0]
    : s.page === 1 && last === 13 ? k.style[s.ios ? 0 : 1]
    : names[last];

  const pressRef = useRef(press); pressRef.current = press;
  const iosRef = useRef(s.ios); iosRef.current = s.ios;
  const facesRef = useRef(faces); facesRef.current = faces;
  useEffect(() => {
    let dead = false;
    const node = canvas.current;
    if (!node) return;
    import("../deck3d/live").then(({ createLiveDeck }) => {
      if (dead) return;
      try {
        deck.current = createLiveDeck(node, {
          base: (icon) => `assets/icons/${iosRef.current ? "ios" : "mono"}/${icon}.webp`,
          onPress: (i) => pressRef.current(i),
          onReady: () => setLive(true),
          reduced: matchMedia("(prefers-reduced-motion: reduce)").matches,
        });
        deck.current.setFaces(facesRef.current);
      } catch { setFlat(true); /* pas de WebGL : image fixe et boutons visibles */ }
    });
    return () => { dead = true; deck.current?.dispose(); deck.current = null; };
  }, []);
  useEffect(() => { deck.current?.setFaces(faces); }, [faces]);
  useEffect(() => { deck.current?.setNight(!s.lamp); onNight(!s.lamp); }, [s.lamp, onNight]);

  return (
    <div className="hero-deck" data-live={live} data-flat={flat}>
      <img src="assets/decks/d6.webp" width={1600} height={1000} alt={t.deckAlt} fetchPriority="high" />
      <canvas ref={canvas} aria-hidden="true" />
      <div className="deck-keys" role="group" aria-label={t.deckGroup}>
        {names.map((n, i) => (
          <button key={i} type="button" onFocus={() => deck.current?.hover(i)} onBlur={() => deck.current?.hover(-1)} onClick={() => { deck.current?.press(i); press(i); }}>{n}</button>
        ))}
      </div>
      <p className="deck-says"><strong role="status" key={last === null ? "hint" : said}>{said}</strong><span>{t.deckNote}</span></p>
    </div>
  );
}
