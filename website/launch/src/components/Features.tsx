"use client";
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { Copy } from "./content";

/** Une petite scène par fonction, dans l’ordre de `t.all`. Les classes `m-*` bougent quand la touche est active. */
const cells = (x: number) => [0, 1, 2, 3].map((n) => <rect key={n} x={x + (n % 2) * 27} y={22 + (n > 1 ? 27 : 0)} width="21" height="21" rx="5" />);
const SCENES: ReactNode[] = [
  <><rect x="16" y="32" width="68" height="36" rx="18" className="soft" /><rect x="16" y="32" width="68" height="36" rx="18" className="m-lit" /><circle cx="34" cy="50" r="12" className="m-knob" /></>,
  <><g className="m-front"><rect x="34" y="18" width="50" height="36" rx="6" className="line" /><path d="M34 29h50" className="line" /></g><g className="m-back"><rect x="16" y="42" width="50" height="38" rx="6" className="line fillk" /><path d="M16 54h50" className="line" /></g></>,
  <><g className="m-page">{cells(26)}<g opacity=".999">{cells(106)}</g></g><circle cx="42" cy="84" r="4" /><circle cx="58" cy="84" r="4" opacity=".4" /></>,
  <><path d="M24 70l17-22 12 14 8-8 15 16z" /><circle cx="62" cy="36" r="7" className="m-sun" /><path d="M14 30V14h16M70 14h16v16M86 70v16H70M30 86H14V70" className="line m-crop" /></>,
  <>{[26, 50, 74].map((x, n) => <g key={x}><path d={`M${x} 18v64`} className="line" opacity=".35" /><circle cx={x} cy={[62, 34, 50][n]} r="10" className={`m-fader f${n}`} /></g>)}</>,
  <>{[30, 58, 40, 68, 34].map((h, n) => <rect key={n} x={14 + n * 15} y={50 - h / 2} width="10" height={h} rx="5" className={`m-bar b${n}`} />)}</>,
  <><path d="M50 14v40M34 40l16 16 16-16" className="line m-drop" /><path d="M18 58v18a6 6 0 0 0 6 6h52a6 6 0 0 0 6-6V58" className="line" /></>,
  <><path d="M22 38h56l-5 44H27z" className="line" /><path d="M36 38v-6a14 14 0 0 1 28 0v6" className="line" /><path d="M39 59l8 8 14-15" className="line m-draw" pathLength={1} /></>,
  <><g className="m-left"><path d="M8 50h14" className="line" /><path d="M22 34h12a14 14 0 0 1 14 14v4a14 14 0 0 1-14 14H22z" /><path d="M46 42h10M46 58h10" className="line" /></g><g className="m-right"><path d="M92 50H80M80 32H70a10 10 0 0 0-10 10v16a10 10 0 0 0 10 10h10z" className="line" /></g></>,
  <><path d="M24 20h52a8 8 0 0 1 8 8v30a8 8 0 0 1-8 8H48L32 82V66h-8a8 8 0 0 1-8-8V28a8 8 0 0 1 8-8z" className="line" />{[34, 50, 66].map((x, n) => <circle key={x} cx={x} cy="43" r="5" className={`m-dot b${n}`} />)}</>,
  <><path d="M26 30l5 14 14 5-14 5-5 14-5-14-14-5 14-5z" className="m-spark" /><path d="M46 49h14" className="line m-flow" /><rect x="62" y="33" width="32" height="32" rx="8" className="line" /><path d="M71 49l5 5 9-10" className="line m-draw" pathLength={1} /></>,
  <><circle cx="50" cy="50" r="34" className="line dash m-turn" /><path d="M42 34v32l24-16z" /></>,
  <>{[0, 1, 2, 3, 4].map((n) => <rect key={n} x={20 + n * 2} y={72 - n * 14} width={60 - n * 4} height="9" rx="4.5" opacity={1 - n * 0.17} className={`m-stack b${n}`} />)}</>,
  <><path d="M34 46V34a16 16 0 0 1 32 0v12" className="line m-shackle" /><rect x="22" y="46" width="56" height="36" rx="8" /><g className="holes">{[38, 50, 62].map((x, n) => <circle key={x} cx={x} cy="64" r="4.5" className={`m-dot b${n}`} />)}</g></>,
  <><path d="M16 42a50 50 0 0 1 68 0M29 56a31 31 0 0 1 42 0" className="line m-wave" /><circle cx="50" cy="72" r="6" /><path d="M22 18l58 64" className="line m-draw" pathLength={1} /></>,
  <g className="m-half"><circle cx="50" cy="50" r="31" className="line" /><path d="M50 19a31 31 0 0 1 0 62z" /></g>,
  <>{[-120, -80, -40, 0, 40, 80, 120].map((a) => <path key={a} d="M50 10v5" className="line" transform={`rotate(${a} 50 50)`} opacity=".6" />)}<g className="m-dial"><circle cx="50" cy="50" r="25" /><path d="M50 30v11" className="line ink" /></g></>,
  <><path d="M10 52h18l9-26 16 50 11-34 6 10h20" className="line" opacity=".3" /><path d="M10 52h18l9-26 16 50 11-34 6 10h20" className="line m-draw" pathLength={1} /></>,
  <><path d="M20 72C20 48 48 66 50 46S66 30 74 34" className="line m-draw" pathLength={1} /><circle cx="20" cy="74" r="8" /><circle cx="50" cy="48" r="8" /><path d="M76 44V14l16 8-16 8" className="line m-flag" /></>,
  <><rect x="10" y="22" width="80" height="56" rx="12" className="line dash" />{[0, 1, 2, 3, 4, 5].map((n) => <rect key={n} x={22 + (n % 3) * 21} y={n > 2 ? 53 : 33} width="14" height="14" rx="4" className={`m-cell b${n}`} />)}</>,
];
const TONES = ["#1f5cff", "#d92b2b", "#5b2be0", "#c65a00", "#0f766e"];
const tone = (n: number) => TONES[(n + Math.floor(n / 5) * 2) % TONES.length];

export function Features({ t }: { t: Copy }) {
  const [i, setI] = useState(0);
  // La visite avance seule tant que personne n’a touché au deck.
  const [tour, setTour] = useState(false);
  const [seen, setSeen] = useState(false);
  const deck = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) setTour(true);
    const io = new IntersectionObserver(([e]) => setSeen(e.isIntersecting), { threshold: 0.35 });
    io.observe(deck.current!);
    return () => io.disconnect();
  }, []);
  useEffect(() => {
    if (!tour || !seen) return;
    const id = setTimeout(() => setI((n) => (n + 1) % t.all.length), 3200);
    return () => clearTimeout(id);
  }, [tour, seen, i, t]);
  const pick = (n: number) => { setTour(false); setI(n); };
  const [title, text] = t.all[i];
  return (
    <section id="inclus" className="all">
      <h2>{t.allTitle}</h2>
      <div className="all-row">
        <div className="all-now">
          <span className="all-big" aria-hidden="true" style={{ "--k": tone(i) } as React.CSSProperties}><svg key={i} viewBox="0 0 100 100" className="scene live">{SCENES[i]}</svg></span>
          <div className="all-says" aria-hidden="true"><h3 key={`${i}h`}>{title}</h3><p key={`${i}p`}>{text}</p></div>
          <button type="button" className="all-tour" onClick={() => setTour(!tour)}>{tour ? t.pause : t.play}</button>
        </div>
        <div className="all-deck" ref={deck}>
          {t.all.map(([a, b, short], n) => (
            <button key={a} type="button" aria-pressed={n === i} style={{ "--k": tone(n) } as React.CSSProperties} onClick={() => pick(n)} onPointerEnter={(e) => e.pointerType === "mouse" && pick(n)}>
              <svg viewBox="0 0 100 100" className={n === i ? "scene live" : "scene"} aria-hidden="true">{SCENES[n]}</svg>
              <span>{short}</span><span className="sr"> : {a}. {b}</span>
            </button>
          ))}
        </div>
      </div>
    </section>
  );
}
