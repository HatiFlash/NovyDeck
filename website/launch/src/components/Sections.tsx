"use client";
import { useEffect, useRef, useState } from "react";
import { BRANDS, VERBS, VS_CPU, VS_DISK, VS_OPEN, VS_RAM, type BlockKind, type BrandId, type Copy, type Locale, type VsIcon } from "./content";

export function Decks({ t }: { t: Copy }) {
  const [id, setId] = useState<BrandId>("d6");
  const brand = BRANDS.find((b) => b.id === id)!;
  return (
    <section id="decks" className="decks" data-brand={id}>
      <div className="decks-text">
        <h2>{t.decksTitle}</h2>
        <p className="lead">{t.decksLead}</p>
        <ul>
          {BRANDS.map((b) => (
            <li key={b.id}>
              <button type="button" aria-pressed={b.id === id} onClick={() => setId(b.id)} onPointerEnter={(e) => e.pointerType === "mouse" && setId(b.id)}>
                <span className="brand">{b.name}</span>
              </button>
            </li>
          ))}
        </ul>
      </div>
      <div className="decks-stage">
        <div className="decks-pics">
          {BRANDS.map((b) => <img key={b.id} src={`assets/decks/${b.id}.webp`} width={1600} height={1000} alt={b.id === id ? t.brandAlt(b.name, t.brands[b.id].models) : ""} data-on={b.id === id} loading="lazy" />)}
        </div>
        <div className="decks-info" aria-live="polite">
          <h3 key={`${id}-h`}>{brand.name} {t.brands[id].models}</h3>
          <p key={`${id}-p`}>{t.brands[id].text}</p>
        </div>
      </div>
    </section>
  );
}

export function Verbs({ t }: { t: Copy }) {
  return (
    <section id="fonctions" className="verbs">
      <h2>{t.verbsTitle}</h2>
      <div className="verbs-row">
        {VERBS.map((v) => {
          const [name, text, list] = t.verbs[v];
          return (
            <article key={v} data-verb={v}>
              <div><h3>{name}</h3><p>{text}</p><ul>{list.map((l) => <li key={l}>{l}</li>)}</ul></div>
              <img src={`assets/decks/key-${v}.webp`} width={900} height={900} alt="" loading="lazy" />
            </article>
          );
        })}
      </div>
    </section>
  );
}

/** Téléphone : clips recadrés en hauteur. Vrai seulement après le premier affichage. */
function usePhone() {
  const [phone, setPhone] = useState(false);
  useEffect(() => {
    const m = matchMedia("(max-width: 600px)"), set = () => setPhone(m.matches);
    set(); m.addEventListener("change", set);
    return () => m.removeEventListener("change", set);
  }, []);
  return phone;
}

function Clip({ id, lang, t, title, phone }: { id: string; lang: Locale; t: Copy; title: string; phone: boolean }) {
  const file = `assets/app/${id}-${lang}${phone ? "-m" : ""}`;
  const ref = useRef<HTMLVideoElement>(null);
  const [on, setOn] = useState(false);
  const stopped = useRef(false);
  useEffect(() => {
    const v = ref.current!;
    stopped.current = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const io = new IntersectionObserver(([e]) => { if (e.isIntersecting && !stopped.current) v.play().catch(() => {}); else v.pause(); }, { threshold: 0.4 });
    io.observe(v);
    return () => io.disconnect();
  }, []);
  const toggle = () => { const v = ref.current!; if (v.paused) { stopped.current = false; v.play().catch(() => {}); } else { stopped.current = true; v.pause(); } };
  return (
    <div className="clip">
      <video ref={ref} src={`${file}.mp4`} poster={`${file}.webp`} width={phone ? 800 : 1600} height={1000} muted loop playsInline preload="none" aria-label={`${t.clipLabel} ${title}`} onPlay={() => setOn(true)} onPause={() => setOn(false)} />
      <button type="button" onClick={toggle}>{on ? t.pause : t.play}</button>
    </div>
  );
}

export function App({ t, lang }: { t: Copy; lang: Locale }) {
  const [i, setI] = useState(0);
  const phone = usePhone();
  const tabs = useRef<(HTMLButtonElement | null)[]>([]);
  const go = (n: number) => { const j = (n + t.appTabs.length) % t.appTabs.length; setI(j); tabs.current[j]?.focus(); };
  // Sur téléphone, les onglets forment une bande : on garde l’onglet choisi en vue, sans bouger la page.
  const pick = (n: number) => { setI(n); const b = tabs.current[n]!, row = b.parentElement!; if (row.scrollWidth > row.clientWidth) row.scrollTo({ left: b.offsetLeft - row.offsetLeft - 20, behavior: "smooth" }); };
  const tab = t.appTabs[i];
  return (
    <section id="app" className="app">
      <h2>{t.appTitle}</h2>
      <div className="app-view" role="tabpanel" id="app-panel" aria-labelledby={`app-tab-${tab.id}`}>
        <Clip key={tab.id + lang + phone} id={tab.id} lang={lang} t={t} title={tab.title} phone={phone} />
        <p className="app-text">{tab.text}</p>
        <p className="note">{t.clipNote}</p>
      </div>
      <div className="app-tabs" role="tablist" aria-label={t.appTitle}>
        {t.appTabs.map((x, n) => (
          <button key={x.id} id={`app-tab-${x.id}`} ref={(el) => { tabs.current[n] = el; }} role="tab" type="button" aria-selected={n === i} aria-controls="app-panel" tabIndex={n === i ? 0 : -1} onClick={() => pick(n)}
            onKeyDown={(e) => { if (e.key === "ArrowRight" || e.key === "ArrowDown") { e.preventDefault(); go(i + 1); } if (e.key === "ArrowLeft" || e.key === "ArrowUp") { e.preventDefault(); go(i - 1); } }}>
            <strong>{x.title}</strong><span>{x.text}</span>
          </button>
        ))}
      </div>
    </section>
  );
}

const BLOCK_ICON: Record<BlockKind, string> = { app: "launch-app", wait: "timer", obs: "obs", volume: "volume-up", notify: "notify", if: "condition", key: "hotkey" };

export function Workshop({ t }: { t: Copy }) {
  const [m, setM] = useState(0);
  const [step, setStep] = useState(-1);
  const blocks = t.macros[m].blocks, done = step >= blocks.length, running = step >= 0 && !done;
  useEffect(() => {
    if (!running) return;
    const id = setTimeout(() => setStep((s) => s + 1), blocks[step].kind === "wait" ? 750 : 480);
    return () => clearTimeout(id);
  }, [step, running, blocks]);
  const pick = (n: number) => { setM(n); setStep(-1); };
  return (
    <section id="atelier" className="work">
      <div className="work-text">
        <h2>{t.workTitle}</h2>
        <p className="lead">{t.workLead}</p>
        <div className="work-pick">
          {t.macros.map((x, n) => <button key={n} type="button" aria-pressed={n === m} onClick={() => pick(n)}>{x.name}</button>)}
        </div>
      </div>
      <div className="work-demo">
        {t.macros[m].say && <div className="work-say"><p>{t.macros[m].say}</p><small>{t.sayNote}</small></div>}
        <ol key={m}>
          {blocks.map((b, n) => (
            <li key={n} data-kind={b.kind} data-now={n === step} data-ok={n < step} data-indent={Boolean(b.indent)} style={{ animationDelay: `${n * 60}ms` }}>
              <img src={`assets/icons/ios/${BLOCK_ICON[b.kind]}.webp`} width={144} height={144} alt="" />
              <span><strong>{b.title}</strong><span>{b.sub}</span></span>
              {b.indent && <em>{b.indent}</em>}
            </li>
          ))}
        </ol>
        <div className="work-run">
          <button type="button" className="btn" disabled={running} onClick={() => setStep(0)}>{running ? t.running : t.simulate}</button>
          <p role="status">{done ? t.done : running ? "" : t.idle}</p>
        </div>
      </div>
    </section>
  );
}

export function Icons({ t }: { t: Copy }) {
  const [style, setStyle] = useState<"ios" | "mono">("ios");
  const [state, setState] = useState<Record<string, { on: boolean; n: number }>>({});
  const [still, setStill] = useState(false);
  useEffect(() => setStill(matchMedia("(prefers-reduced-motion: reduce)").matches), []);
  return (
    <section id="icones" className="icons">
      <div className="icons-text">
        <h2>{t.iconsTitle}</h2>
        <p className="lead">{t.iconsLead}</p>
        <div className="seg" role="group" aria-label={t.styleLabel}>
          {(["ios", "mono"] as const).map((x) => <button key={x} type="button" aria-pressed={style === x} onClick={() => { setStyle(x); setState((p) => Object.fromEntries(Object.entries(p).map(([k, v]) => [k, { on: v.on, n: 0 }]))); }}>{t[x]}</button>)}
        </div>
      </div>
      <div className="icons-grid">
        {Object.entries(t.icons).map(([id, [name, a, b]]) => {
          const s = state[id] ?? { on: false, n: 0 }, root = `assets/v0235/anim/${style}/${id}`;
          const src = s.n && !still ? `${root}-${s.on ? "ab" : "ba"}.gif?${s.n}` : `${root}-${s.on ? "b" : "a"}.webp`;
          return (
            <button key={id} type="button" onClick={() => setState((p) => ({ ...p, [id]: { on: !s.on, n: s.n + 1 } }))}>
              <span className="cap"><img src={src} width={144} height={144} alt="" /></span>
              <strong>{name}</strong>{" "}<span>{s.on ? b : a}</span>
            </button>
          );
        })}
      </div>
    </section>
  );
}

export function Film({ t }: { t: Copy }) {
  const [on, setOn] = useState(false);
  return (
    <section id="film" className="film">
      <h2>{t.filmTitle}</h2>
      {on ? <video src="assets/film/novydeck-film-fr.mp4" poster="assets/film/poster.webp" width={1920} height={1080} controls autoPlay playsInline aria-label={t.filmPlay} />
        : <button type="button" onClick={() => setOn(true)}><img src="assets/film/poster.webp" width={1920} height={1080} alt="" loading="lazy" /><span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 4.5v15l12-7.5z" /></svg>{t.filmPlay}</span></button>}
      {t.filmNote && <p className="note">{t.filmNote}</p>}
    </section>
  );
}

const VS_ART: Record<VsIcon, string> = {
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
export function Versus({ t }: { t: Copy }) {
  // « ready » : barres vides ; « go » : elles avancent à la même allure et s'arrêtent au temps mesuré.
  const [race, setRace] = useState<"done" | "ready" | "go">("done");
  const track = useRef<HTMLDListElement>(null);
  useEffect(() => {
    if (!track.current || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    setRace("ready");
    const io = new IntersectionObserver(([e]) => { if (e.isIntersecting) { setRace("go"); io.disconnect(); } }, { threshold: 0.7 });
    io.observe(track.current);
    return () => io.disconnect();
  }, []);
  const again = () => { setRace("ready"); requestAnimationFrame(() => requestAnimationFrame(() => setRace("go"))); };
  const side = (n: number) => `${100 * Math.sqrt(n / Math.max(...VS_DISK))}%`;
  const idle = [[t.vsIdle.cpu, VS_CPU, t.vsIdle.cpuText], [t.vsIdle.ram, VS_RAM, t.vsIdle.ramText]] as const;
  return (
    <section id="comparatif" className="versus">
      <h2>{t.vsTitle}</h2>
      <div className="vs-row">
        <article className="vs-open">
          <h3><b>{t.vsOpen.big}</b> {t.vsOpen.title}</h3>
          <dl ref={track} data-race={race}>
            {WHO.map((who, n) => (
              <div key={who}><dt>{who}</dt><dd style={{ gridTemplateColumns: `${100 * VS_OPEN[n] / Math.max(...VS_OPEN)}fr auto ${100 - 100 * VS_OPEN[n] / Math.max(...VS_OPEN)}fr` }}><i aria-hidden="true"><b style={{ transitionDuration: `${VS_OPEN[n]}s` }} /></i><strong style={{ transitionDelay: `${VS_OPEN[n]}s` }}>{t.vsOpen.text[n]}</strong></dd></div>
            ))}
          </dl>
          <button type="button" onClick={again}>{t.vsOpen.replay}</button>
        </article>
        <article className="vs-disk">
          <h3><b>{t.vsDisk.big}</b> {t.vsDisk.title}</h3>
          <dl>
            {WHO.map((who, n) => <div key={who} style={{ width: side(VS_DISK[n]) }}><dt>{who}</dt><dd>{t.vsDisk.text[n]}</dd></div>)}
          </dl>
        </article>
        <article className="vs-idle">
          <h3>{t.vsIdle.title}</h3>
          {idle.map(([name, values, text]) => (
            <dl key={name}>
              <dt>{name}</dt>
              {WHO.map((who, n) => <dd key={who}><span>{who}</span><i aria-hidden="true"><b style={{ width: `${100 * values[n] / Math.max(...values)}%` }} /></i><strong>{text[n]}</strong></dd>)}
            </dl>
          ))}
        </article>
      </div>
      <div className="vs-keys">
        {t.vsGroups.map((g) => (
          <div key={g.who} data-who={g.who}>
            <h3>{g.name}</h3>
            <ul>{g.keys.map(([icon, name]) => <li key={icon}><span className="vs-cap"><svg viewBox="0 0 100 100" aria-hidden="true"><path d={VS_ART[icon]} /></svg></span>{name}</li>)}</ul>
          </div>
        ))}
      </div>
      <details><summary>{t.vsHow}</summary><p>{t.vsNote}</p></details>
    </section>
  );
}
