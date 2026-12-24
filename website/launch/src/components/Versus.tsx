"use client";
import { useCallback, useEffect, useRef, useState } from "react";
import { VS_CORES, VS_CPU, VS_DISK, VS_OPEN, VS_RAM, VS_RAM_FULL, type Copy, type VsIcon } from "./content";

const ART: Record<VsIcon, string> = {
  branch: "M28 34v32M28 58c0-16 44-6 44-24M72 34a8 8 0 1 0 0-16 8 8 0 0 0 0 16M28 34a8 8 0 1 0 0-16 8 8 0 0 0 0 16M28 82a8 8 0 1 0 0-16 8 8 0 0 0 0 16",
  test: "M40 18h20M44 18v22L24 74a7 7 0 0 0 6 10h40a7 7 0 0 0 6-10L56 40V18M34 62h32",
  import: "M50 18v40M34 44l16 16 16-16M20 62v18h60V62",
  brands: "M18 24h28v22H18zM54 24h28v22H54zM18 56h28v22H18zM54 56h28v22H54z",
  ai: "M46 20l7 19 19 7-19 7-7 19-7-19-19-7 19-7zM74 64l3 8 8 3-8 3-3 8-3-8-8-3 8-3z",
  code: "M34 30L16 50l18 20M66 30l18 20-18 20M57 22L43 78",
  obs: "M20 34h42v34H20zM62 46l18-10v30L62 56",
  auto: "M18 24h44v32H18zM38 44h44v32H38z",
  store: "M22 40h56l-5 42H27zM36 40v-6a14 14 0 0 1 28 0v6",
  youtube: "M18 28h64v44H18zM44 40v20l16-10z",
  chip: "M32 32h36v36H32zM42 32V18M58 32V18M42 82V68M58 82V68M32 42H18M32 58H18M82 42H68M82 58H68",
  mac: "M26 26h48v34H26zM14 74h72",
  globe: "M50 18a32 32 0 1 0 0 64 32 32 0 0 0 0-64M18 50h64M50 18c-20 20-20 44 0 64M50 18c20 20 20 44 0 64",
};
const WHO = ["NovyDeck", "FIFINE"] as const;
const KEYS = Array.from({ length: 15 }, (_, n) => n);
const pct = (n: number, all: number) => `${(100 * n) / all}%`;

/** 2 fenêtres dessinées : elles s'ouvrent au temps mesuré, à la vraie vitesse. */
function Race({ t }: { t: Copy }) {
  const end = Math.max(...VS_OPEN);
  const [time, setTime] = useState(end);
  const box = useRef<HTMLDivElement>(null);
  const raf = useRef(0);
  const run = useCallback(() => {
    cancelAnimationFrame(raf.current);
    const t0 = performance.now();
    const step = () => { const s = Math.min((performance.now() - t0) / 1000, end); setTime(s); if (s < end) raf.current = requestAnimationFrame(step); };
    setTime(0); raf.current = requestAnimationFrame(step);
  }, [end]);
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const io = new IntersectionObserver(([e]) => { if (e.isIntersecting) { run(); io.disconnect(); } }, { threshold: 0.7 });
    io.observe(box.current!);
    return () => { io.disconnect(); cancelAnimationFrame(raf.current); };
  }, [run]);
  return (
    <>
      <div className="race" ref={box}>
        {WHO.map((who, n) => {
          const open = time >= VS_OPEN[n];
          return (
            <figure key={who} data-app={n ? "fifine" : "novy"} data-open={open}>
              <div className="race-pc" aria-hidden="true">
                <i className="race-wait" />
                <div className="race-win"><p><b>{who}</b><span /></p><div><ul>{[0, 1, 2, 3].map((k) => <li key={k} />)}</ul><ol>{KEYS.map((k) => <li key={k} />)}</ol></div></div>
              </div>
              <figcaption><strong>{who}</strong><span aria-hidden="true">{open ? t.vsOpen.text[n] : t.vsOpen.clock(time)}</span><span className="sr">{t.vsOpen.text[n]}</span></figcaption>
            </figure>
          );
        })}
      </div>
      <button type="button" onClick={run}>{t.vsOpen.replay}</button>
    </>
  );
}

/** 2 disques durs dont la surface dessinée suit la vraie taille des logiciels. */
function Disks({ t }: { t: Copy }) {
  const box = useRef<HTMLDivElement>(null);
  const [on, setOn] = useState(true);
  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    setOn(false);
    const io = new IntersectionObserver(([e]) => { if (e.isIntersecting) { setOn(true); io.disconnect(); } }, { threshold: 0.6 });
    io.observe(box.current!);
    return () => io.disconnect();
  }, []);
  return (
    <>
      <div className="disks" ref={box} data-on={on}>
        {WHO.map((who, n) => (
          <figure key={who} data-app={n ? "fifine" : "novy"} style={{ flexGrow: Math.sqrt(VS_DISK[n]) }}>
            <svg viewBox="0 0 200 224" aria-hidden="true">
              <rect width="200" height="224" rx="24" fill="#0b0f17" />
              {[[16, 16], [184, 16], [16, 208], [184, 208]].map(([x, y]) => <circle key={`${x}${y}`} cx={x} cy={y} r="4" fill="#4a5265" />)}
              <circle cx="100" cy="100" r="84" fill="#d6dbe6" />
              <circle cx="100" cy="100" r="54" className="disk-full" pathLength={100} transform="rotate(-90 100 100)" />
              <circle cx="100" cy="100" r="24" fill="#0b0f17" /><circle cx="100" cy="100" r="9" fill="#d6dbe6" />
              <path d="M172 196L126 132" stroke="#0b0f17" strokeWidth="13" strokeLinecap="round" /><path d="M172 196L126 132" stroke="#8b94a8" strokeWidth="7" strokeLinecap="round" /><circle cx="172" cy="196" r="12" fill="#8b94a8" />
            </svg>
            <figcaption><strong>{who}</strong><span>{t.vsDisk.text[n]}</span></figcaption>
          </figure>
        ))}
      </div>
    </>
  );
}

const IDLE_ART = {
  cpu: <><rect x="26" y="26" width="48" height="48" rx="8" /><rect x="40" y="40" width="20" height="20" rx="3" className="full" /><path d="M38 26V12M50 26V12M62 26V12M38 88V74M50 88V74M62 88V74M26 38H12M26 50H12M26 62H12M88 38H74M88 50H74M88 62H74" /></>,
  ram: <><path d="M10 30h80v14a6 6 0 0 0 0 12v14H10V56a6 6 0 0 0 0-12z" /><path d="M26 42v14M42 42v14M58 42v14M74 42v14" /><path d="M22 70v10M36 70v10M50 70v10M64 70v10M78 70v10" /></>,
};

export function Versus({ t }: { t: Copy }) {
  const idle = [
    { id: "cpu", name: t.vsIdle.cpu, scale: t.vsIdle.cpuScale, text: t.vsIdle.cpuText, size: VS_CPU.map((v) => pct(v, 100 * VS_CORES)) },
    { id: "ram", name: t.vsIdle.ram, scale: t.vsIdle.ramScale, text: t.vsIdle.ramText, size: VS_RAM.map((v) => pct(v, VS_RAM_FULL)) },
  ] as const;
  return (
    <section id="comparatif" className="versus">
      <h2>{t.vsTitle}</h2>
      <div className="vs-row">
        <article className="vs-open"><h3><b>{t.vsOpen.big}</b> {t.vsOpen.title}</h3><Race t={t} /></article>
        <article className="vs-disk"><h3><b>{t.vsDisk.big}</b> {t.vsDisk.title}</h3><Disks t={t} /></article>
        <article className="vs-idle">
          <div><h3>{t.vsIdle.title}</h3><p>{t.vsIdle.lead}</p></div>
          {idle.map((m) => (
            <div key={m.id} className="idle">
              <svg viewBox="0 0 100 100" aria-hidden="true">{IDLE_ART[m.id]}</svg>
              <h4>{m.name}</h4>
              <dl>{WHO.map((who, n) => <div key={who}><dt>{who}</dt><dd>{m.text[n]}</dd><i aria-hidden="true"><b style={{ width: m.size[n] }} /></i></div>)}</dl>
              <p>{m.scale}</p>
            </div>
          ))}
        </article>
      </div>
      <div className="duel">
        <span className="duel-vs" aria-hidden="true">VS</span>
        <table>
          <thead><tr>{WHO.map((who) => <th key={who} scope="col">{who}</th>)}</tr></thead>
          <tbody>
            {t.vsRows.map(([icon, who, left, right = left]) => (
              <tr key={icon}>
                {([[left, who !== "fifine"], [right, who !== "novy"]] as const).map(([name, has], n) => (
                  <td key={n} data-has={has}>
                    <div><span className="duel-key"><svg viewBox="0 0 100 100" aria-hidden="true"><path d={ART[icon]} /></svg></span><span className="duel-name">{name}</span><span className="duel-mark"><svg viewBox="0 0 24 24" aria-hidden="true"><path d={has ? "M5 12.5l5 5L19.5 7" : "M7 7l10 10M17 7L7 17"} /></svg><span className="sr">{has ? t.vsYes : t.vsNo}</span></span></div>
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <details><summary>{t.vsHow}</summary><p>{t.vsNote}</p></details>
    </section>
  );
}
