"use client";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { BRANDS, type BrandId, type Copy } from "./content";
import type { Face, LiveDeck } from "../deck3d/live";

const PAGE2 = ["code", "terminal", "folder", "browser", "clipboard", "hotkey", "macro", "cpu", "gpu", "spotify", "steam", "twitch", "gamepad", "webcam", "notify", "audio-mixer", "home", "weather"];
const ALL = Array.from({ length: 14 }, (_, i) => i);
const MORE = PAGE2.map((_, i) => i + 15);
/** Ce que porte chaque touche : 0 à 13, les touches à état ; 14, la page ; 15 et plus, les raccourcis de PAGE2. */
const slots = (id: BrandId, page: number) => id === "xl" ? [...ALL, ...MORE] : id === "n3" ? [0, 1, 4, 2, 3, 7] : page === 2 ? [...MORE.slice(0, 14), 14] : [...ALL, 14];
const TURN = 4500;

/** Deck de l'accueil : 4 vrais modèles en 3D qui se relaient, avec de vrais boutons pour le clavier et les lecteurs d'écran. */
export default function HeroDeck({ t, onNight }: { t: Copy; onNight: (on: boolean) => void }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const deck = useRef<LiveDeck | null>(null);
  const [live, setLive] = useState(false);
  const [flat, setFlat] = useState(false);
  const [s, setS] = useState({ mic: true, play: false, vol: 50, lamp: true, onair: false, head: false, ios: true, page: 1 });
  const [last, setLast] = useState<number | null>(null);
  const [id, setId] = useState<BrandId>("d6");
  const [auto, setAuto] = useState(true);
  const box = useRef<HTMLDivElement>(null);
  const map = useMemo(() => slots(id, s.page), [id, s.page]);
  const k = t.keys;

  const faces = useMemo<Face[]>(() => {
    const base: Face[] = [
      { icon: s.mic ? "mic" : "mic-off" }, { icon: s.play ? "pause" : "play" }, { icon: "volume-down", gauge: s.vol }, { icon: "volume-up", gauge: s.vol }, { icon: s.lamp ? "lightbulb-on" : "lightbulb-off" },
      { icon: "obs" }, { icon: "live" }, { icon: s.head ? "headphones" : "speaker" }, { icon: "screenshot" }, { icon: "discord" },
      { icon: "timer" }, { icon: "lock" }, { icon: "launch-app" }, { icon: "settings" }, { icon: s.page === 1 ? "page-next" : "page-prev" },
      ...PAGE2.map((icon) => ({ icon })),
    ];
    return map.map((n) => base[n]);
  }, [s, map]);

  const press = useCallback((i: number) => {
    setLast(i);
    setS((p) => {
      if (i === 14) return { ...p, page: p.page === 1 ? 2 : 1 };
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

  const names = [k.mic[s.mic ? 0 : 1], k.play[s.play ? 0 : 1], k.volDown, k.volUp, k.light2, k.obs, k.live[s.onair ? 0 : 1], k.audio[s.head ? 1 : 0], k.shot, k.discord, k.timer, k.lock, k.app, k.styleName, s.page === 1 ? k.next : k.prev, ...k.page2];
  const said = last === null ? t.deckHint
    : last === 14 ? (s.page === 2 ? k.next : k.prev)
    : (last === 2 || last === 3) ? k.volume(s.vol)
    : last === 4 ? k.light[s.lamp ? 1 : 0]
    : last === 13 ? k.style[s.ios ? 0 : 1]
    : names[last];

  const pressRef = useRef(press); pressRef.current = (i) => { setAuto(false); press(map[i]); };
  const idRef = useRef(id); idRef.current = id;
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
        deck.current.show(idRef.current, facesRef.current);
      } catch { setFlat(true); /* pas de WebGL : image fixe et boutons visibles */ }
    });
    return () => { dead = true; deck.current?.dispose(); deck.current = null; };
  }, []);
  useEffect(() => { deck.current?.show(id, faces); }, [id, faces]);
  // Le relais attend si la souris est sur une touche ou si le deck n'est pas visible ; il s'arrête dès qu'on touche ou qu'on choisit.
  useEffect(() => {
    if (!live || !auto || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const timer = setInterval(() => {
      const r = box.current!.getBoundingClientRect();
      if (document.hidden || r.bottom < 200 || r.top > innerHeight - 100 || canvas.current!.style.cursor === "pointer" || box.current!.contains(document.activeElement)) return;
      setId((p) => BRANDS[(BRANDS.findIndex((b) => b.id === p) + 1) % BRANDS.length].id);
    }, TURN);
    return () => clearInterval(timer);
  }, [live, auto]);
  useEffect(() => { deck.current?.setNight(!s.lamp); onNight(!s.lamp); }, [s.lamp, onNight]);

  return (
    <div className="hero-deck" ref={box} data-live={live} data-flat={flat}>
      <img src={`assets/decks/${flat ? id : "d6"}.webp`} width={1600} height={1000} alt={flat ? t.brandAlt(BRANDS.find((b) => b.id === id)!.name, t.brands[id].models) : t.deckAlt} fetchPriority="high" />
      <canvas ref={canvas} aria-hidden="true" />
      <div className="deck-keys" role="group" aria-label={t.deckGroup}>
        {map.map((n, i) => (
          <button key={i} type="button" onFocus={() => deck.current?.hover(i)} onBlur={() => deck.current?.hover(-1)} onClick={() => { deck.current?.press(i); setAuto(false); press(n); }}>{names[n]}</button>
        ))}
      </div>
      <div className="deck-foot">
        <div className="deck-brands" role="group" aria-label={t.deckPick}>
          {BRANDS.map((b) => <button key={b.id} type="button" aria-pressed={b.id === id} data-auto={auto && live} onClick={() => { setAuto(false); setId(b.id); }}>{b.name}</button>)}
        </div>
        <p className="deck-says"><strong role="status" key={last === null ? "hint" : said}>{said}</strong><span>{t.deckNote}</span></p>
      </div>
    </div>
  );
}
