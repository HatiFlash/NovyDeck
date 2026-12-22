"use client";
import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent, type ReactNode, type RefObject } from "react";
import type { Copy } from "./content";

const HOLD = 300, LONG = 500; // ms, comme dans NovyDeck
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Appui court, maintien : souris, doigt et clavier. Un clic sans pointeur (lecteur d’écran) vaut un appui court. */
function usePress(delay: number, on: { tap: () => void; hold: () => void; end?: () => void }) {
  const [down, setDown] = useState(false);
  const cb = useRef(on); cb.current = on;
  const s = useRef<{ timer?: ReturnType<typeof setTimeout>; on: boolean; held: boolean; last: number }>({ on: false, held: false, last: 0 });
  const press = useCallback(() => {
    const k = s.current; if (k.on) return;
    k.on = true; k.held = false; setDown(true);
    k.timer = setTimeout(() => { k.held = true; cb.current.hold(); }, delay);
  }, [delay]);
  const release = useCallback((cancel = false) => {
    const k = s.current; if (!k.on) return;
    clearTimeout(k.timer); k.on = false; k.last = performance.now(); setDown(false);
    if (k.held) cb.current.end?.(); else if (!cancel) cb.current.tap();
  }, []);
  useEffect(() => () => clearTimeout(s.current.timer), []);
  const props = {
    onPointerDown: (e: PointerEvent) => { if (e.button) return; e.currentTarget.setPointerCapture(e.pointerId); press(); },
    onPointerUp: () => release(), onPointerCancel: () => release(true),
    onKeyDown: (e: KeyboardEvent) => { if (e.key === " " || e.key === "Enter") { e.preventDefault(); if (!e.repeat) press(); } },
    onKeyUp: (e: KeyboardEvent) => { if (e.key === " " || e.key === "Enter") { e.preventDefault(); release(); } },
    onBlur: () => release(true), onContextMenu: (e: MouseEvent) => e.preventDefault(),
    onClick: () => { if (performance.now() - s.current.last > 400) cb.current.tap(); },
  };
  return { down, press, release, props };
}

/** Petite démonstration jouée 1 seule fois quand la carte arrive à l’écran, et jamais après un geste du visiteur. */
function useDemo(ref: RefObject<HTMLElement | null>, order: number, script: (stop: () => boolean) => Promise<void>) {
  const touched = useRef(false), run = useRef(script);
  const [auto, setAuto] = useState(false);
  run.current = script;
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let gone = false;
    const io = new IntersectionObserver(async ([e]) => {
      if (!e.isIntersecting) return;
      io.disconnect(); await wait(500 + order * 350);
      if (touched.current || gone) return;
      setAuto(true); await run.current(() => touched.current || gone);
      if (!gone) setAuto(false);
    }, { threshold: 0.6 });
    io.observe(ref.current!);
    return () => { gone = true; io.disconnect(); };
  }, [ref, order]);
  const touch = useCallback(() => { touched.current = true; setAuto(false); }, []);
  return { auto, touch };
}

const Hand = ({ on, down }: { on: boolean; down: boolean }) => <svg className="hand" data-on={on} data-down={down} viewBox="0 0 24 32" aria-hidden="true"><path d="M2 2v23l6-5.5 4 9.500 4.200-1.800-4-9.200H20z" /></svg>;
const Ring = ({ v, r = 33 }: { v: number; r?: number }) => { const c = 2 * Math.PI * r; return <g className="ring" transform="rotate(-90 50 50)"><circle cx="50" cy="50" r={r} opacity=".3" /><circle cx="50" cy="50" r={r} strokeDasharray={`${c * v} ${c}`} opacity={v > 0.004 ? 1 : 0} /></g>; };
const Bulb = () => <path d="M43 62.500h14M45 68h10M44 56.500c0-4-6-6.500-6-14a12 12 0 0 1 24 0c0 7.500-6 10-6 14z" />;

function Card({ title, text, pick, value, onPick, children }: { title: string; text: string; pick: [string, string][]; value: number; onPick: (n: number) => void; children: ReactNode }) {
  return (
    <article>
      {children}
      <h3>{title}</h3>
      <p>{text}</p>
      {pick.length > 1 && <div className="keys-pick" role="group" aria-label={title}>{pick.map(([id, name], n) => <button key={id} type="button" aria-pressed={n === value} onClick={() => onPick(n)}>{name}</button>)}</div>}
    </article>
  );
}

function TwoState({ t }: { t: Copy }) {
  const c = t.twoState, box = useRef<HTMLDivElement>(null);
  const [i, setI] = useState(0);
  const [on, setOn] = useState([false, false, false]);
  const flip = () => setOn((p) => p.map((v, n) => (n === i ? !v : v)));
  const k = usePress(1e6, { tap: flip, hold: flip });
  const demo = useDemo(box, 0, async (stop) => { for (let n = 0; n < 2; n++) { k.press(); await wait(180); k.release(); await wait(1500); if (stop()) return; } });
  const [id, name, a, b] = c.items[i], state = on[i] ? b : a;
  return (
    <Card title={c.title} text={c.text} pick={c.items.map((x) => [x[0], x[1]])} value={i} onPick={(n) => { demo.touch(); setI(n); }}>
      <div className="keys-stage" ref={box} onPointerDownCapture={demo.touch} onKeyDownCapture={demo.touch}>
        <button type="button" className="key" data-down={k.down} aria-label={`${name} : ${state}`} {...k.props}>
          <svg viewBox="0 0 100 100" aria-hidden="true" className="face" data-kind={id} data-state={on[i]}>
            <rect width="100" height="100" rx="24" className="f0" /><rect width="100" height="100" rx="24" className="f1" />
            {id === "mic" && <g className="pic"><rect x="41.500" y="26" width="17" height="29" rx="8.500" /><path d="M33 47.500a17 17 0 0 0 34 0M50 65v9" /><path className="slash" pathLength="1" d="M29 28l42 42" /></g>}
            {id === "bulb" && <g className="pic"><Bulb /><path className="rays" pathLength="1" d="M50 24v-6M31 30l-4-4M69 30l4-4M26 45h-6M74 45h6" /></g>}
            {id === "rec" && <g className="pic"><circle cx="50" cy="50" r="24" /><rect className="dot" x="37" y="37" width="26" height="26" rx="13" /></g>}
          </svg>
        </button>
        <Hand on={demo.auto} down={k.down} />
        <p className="keys-says"><strong key={state}>{state}</strong><span>{t.keysTry}</span></p>
      </div>
    </Card>
  );
}

function OneKey({ t }: { t: Copy }) {
  const c = t.oneKey, box = useRef<HTMLDivElement>(null), raf = useRef(0);
  const [i, setI] = useState(0);
  const [v, setV] = useState([40, 60, 30]);
  const [up, setUp] = useState(true);
  const [said, setSaid] = useState("");
  const val = useRef(v), dir = useRef(up); val.current = v; dir.current = up;
  const hold = () => {
    const t0 = performance.now(); let last = t0;
    const step = (now: number) => {
      const dt = (now - last) / 1000, speed = 12 + Math.min(1, (now - t0) / 1600) * 55; last = now;
      setV((p) => p.map((x, n) => (n === i ? Math.max(0, Math.min(100, x + (dir.current ? 1 : -1) * speed * dt)) : x)));
      raf.current = requestAnimationFrame(step);
    };
    raf.current = requestAnimationFrame(step);
  };
  const end = () => { cancelAnimationFrame(raf.current); setSaid(c.pct(Math.round(val.current[i]))); };
  useEffect(() => () => cancelAnimationFrame(raf.current), []);
  const k = usePress(HOLD, { tap: () => { setUp((x) => !x); setSaid(dir.current ? c.down : c.up); }, hold, end });
  const demo = useDemo(box, 1, async (stop) => {
    for (const ms of [1300, 150, 1300, 150]) { k.press(); await wait(ms); k.release(); await wait(450); if (stop()) return; }
  });
  const [id, name] = c.items[i], n = Math.round(v[i]), way = up ? c.up : c.down;
  return (
    <Card title={c.title} text={c.text} pick={c.items} value={i} onPick={(x) => { demo.touch(); setI(x); }}>
      <div className="keys-stage" ref={box} onPointerDownCapture={demo.touch} onKeyDownCapture={demo.touch}>
        <button type="button" className="key" data-down={k.down} aria-label={`${name} : ${c.pct(n)}, ${way}`} {...k.props}>
          <svg viewBox="0 0 100 100" aria-hidden="true" className="face" data-kind={id} data-state={v[i] > 0}>
            <rect width="100" height="100" rx="24" className="f0" /><rect width="100" height="100" rx="24" className="f1" />
            <g className="pic"><Ring v={v[i] / 100} />
              {id === "volume" && <><path d="M36 44.500h6l9.500-8v27l-9.500-8h-6z" /><path d="M57 45.500a6 6 0 0 1 0 9" opacity={v[i] > 0 ? 1 : 0} /><path d="M61.500 41a12 12 0 0 1 0 18" opacity={v[i] > 50 ? 1 : 0} /></>}
              {id === "sun" && <><circle cx="50" cy="50" r="7" /><path d="M50 37v-3M50 66v-3M37 50h-3M66 50h-3M40.800 40.800l-2-2M61.200 61.200l-2-2M40.800 59.200l-2 2M61.200 38.800l-2 2" opacity={0.35 + v[i] / 154} /></>}
              {id === "bulb" && <g transform="translate(14.500 15) scale(.71)"><Bulb /></g>}
            </g>
            <g className="sign" key={String(up)}><circle cx="82" cy="18" r="11.500" /><path d={up ? "M76.500 18h11M82 12.500v11" : "M76.500 18h11"} /></g>
          </svg>
        </button>
        <Hand on={demo.auto} down={k.down} />
        <p className="keys-says"><strong className="num">{c.pct(n)}</strong><span>{way}</span></p>
        <span className="sr" role="status">{said}</span>
      </div>
    </Card>
  );
}

function LongKey({ t }: { t: Copy }) {
  const c = t.longKey, box = useRef<HTMLDivElement>(null);
  const [i, setI] = useState(0);
  const [on, setOn] = useState(false);   // état de l’action courte
  const [far, setFar] = useState(false); // état de l’action longue
  const [last, setLast] = useState<{ n: number; long: boolean } | null>(null);
  const [id, name, short, long] = c.items[i];
  const did = (l: boolean) => setLast((p) => ({ n: (p?.n ?? 0) + 1, long: l }));
  const k = usePress(LONG, {
    tap: () => { setOn(!on); if (id === "mic") setFar(false); did(false); },
    hold: () => { if (id === "obs") setFar(!far); else { setOn(true); setFar(id === "mic"); } did(true); },
  });
  const demo = useDemo(box, 2, async (stop) => { for (const ms of [140, 800, 140]) { k.press(); await wait(ms); k.release(); await wait(1100); if (stop()) return; } });
  const pick = (n: number) => { demo.touch(); setI(n); setOn(false); setFar(false); setLast(null); };
  return (
    <Card title={c.title} text={c.text} pick={c.items.map((x) => [x[0], x[1]])} value={i} onPick={pick}>
      <div className="keys-stage" ref={box} onPointerDownCapture={demo.touch} onKeyDownCapture={demo.touch}>
        <button type="button" className="key" data-down={k.down} aria-label={`${name}. ${c.short} : ${short}. ${c.long} : ${long}.`} {...k.props}>
          <svg viewBox="0 0 100 100" aria-hidden="true" className="face" data-kind={id} data-state={id === "obs" ? far : on}>
            <rect width="100" height="100" rx="24" className="f0" /><rect width="100" height="100" rx="24" className="f1" />
            <rect className="long" x="5" y="5" width="90" height="90" rx="20" pathLength="1" />
            {id === "music" && <g className="pic" key={last?.long ? last.n : 0} data-next={last?.long}>
              {last?.long ? <path className="full" d="M30 35l18 15-18 15zM50 35l18 15-18 15zM71 35v30" /> : on ? <path d="M42 34v32M58 34v32" strokeWidth="8" /> : <path className="full" d="M40 33l26 17-26 17z" />}
            </g>}
            {id === "mic" && <g className="pic"><g className="both" data-on={far}><rect x="41.500" y="26" width="17" height="29" rx="8.500" /><path d="M33 47.500a17 17 0 0 0 34 0M50 65v9" /></g><path className="phones" data-on={far} d="M27 56v-6a23 23 0 0 1 46 0v6M27 53h7v15h-7zM66 53h7v15h-7z" /><path className="slash" pathLength="1" d="M29 28l42 42" /></g>}
            {id === "obs" && <g className="pic" key={last?.n ?? 0} data-next={Boolean(last && !last.long)}>
              {far ? <><circle className="full" cx="50" cy="50" r="6" /><path d="M38 38a17 17 0 0 0 0 24M62 38a17 17 0 0 1 0 24M29 29a30 30 0 0 0 0 42M71 29a30 30 0 0 1 0 42" /></> : <><rect x="26" y="32" width="48" height="36" rx="5" /><path className="full" d={on ? "M33 60l11-13 8 9 6-6 9 10z" : "M45 42l13 8-13 8z"} /></>}
            </g>}
          </svg>
        </button>
        <Hand on={demo.auto} down={k.down} />
        <dl className="keys-two">
          {([[false, c.short, short], [true, c.long, long]] as const).map(([l, a, b]) => <div key={a} data-now={last?.long === l}><dt>{a}</dt><dd key={last?.long === l ? last.n : 0}>{b}</dd></div>)}
        </dl>
        <span className="sr" role="status">{last && !demo.auto ? (last.long ? long : short) : ""}</span>
      </div>
    </Card>
  );
}

export default function Keys({ t }: { t: Copy }) {
  return (
    <section id="touches" className="keys">
      <h2>{t.keysTitle}</h2>
      <p className="lead">{t.keysLead}</p>
      <div className="keys-row"><TwoState t={t} /><OneKey t={t} /><LongKey t={t} /></div>
    </section>
  );
}
