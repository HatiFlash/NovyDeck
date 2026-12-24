"use client";
import { useCallback, useEffect, useState } from "react";
import HeroDeck from "./HeroDeck";
import Send from "./Send";
import Stats from "./Stats";
import Keys from "./Keys";
import { App, Decks, Film, Icons, Verbs, Versus, Workshop } from "./Sections";
import { COPY, LATEST, LICENSE, REPO, STATS, type Locale } from "./content";
import { formatStarCount, formatStarsAriaLabel } from "./githubStars";
import { useRelease } from "./useRelease";
import { useStars } from "./useStars";

export default function Site({ stars: built }: { stars: number | null }) {
  const stars = useStars(built);
  const [lang, setLang] = useState<Locale>("fr");
  const [menu, setMenu] = useState(false);
  const [night, setNight] = useState(false);
  const t = COPY[lang];
  const release = useRelease();
  const note = release.version ? `Version ${release.version} · ${t.ctaNote}` : t.ctaNote;
  const onNight = useCallback((on: boolean) => setNight(on), []);
  useEffect(() => { try { if (localStorage.getItem("novydeck:lang") === "en") setLang("en"); } catch { /* stockage bloqué */ } }, []);
  useEffect(() => { document.documentElement.lang = lang; }, [lang]);
  const swap = () => { const n = lang === "fr" ? "en" : "fr"; setLang(n); try { localStorage.setItem("novydeck:lang", n); } catch { /* stockage bloqué */ } };

  return (
    <>
      <Stats />
      <a className="skip" href="#contenu">{t.skip}</a>
      <div className="top" data-night={night}>
        <header>
          <a className="logo" href="#contenu"><img src="assets/novydeck-logo.webp" width={220} height={220} alt="" />NovyDeck</a>
          <nav aria-label={t.navLabel} data-open={menu} id="menu">
            {t.nav.map(([h, l]) => <a key={h} href={h} onClick={() => setMenu(false)}>{l}</a>)}
          </nav>
          <a className="gh" href={REPO} aria-label={formatStarsAriaLabel(stars, lang)}>
            <svg viewBox="0 0 16 16" width="20" height="20" aria-hidden="true"><path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82a7.6 7.6 0 0 1 4 0c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z" /></svg>
            {stars === null ? "GitHub" : <span><b aria-hidden="true">★</b> {formatStarCount(stars, lang)}</span>}
          </a>
          <button type="button" className="lang" onClick={swap} aria-label={`${t.lang}, ${t.langLabel}`}>{t.lang}</button>
          <a className="btn small" href={release.url}>{t.download}</a>
          <button type="button" className="burger" aria-expanded={menu} aria-controls="menu" onClick={() => setMenu(!menu)}>{menu ? t.close : t.menu}</button>
        </header>
        <main id="contenu" tabIndex={-1} className="hero">
          <h1>{t.h1}</h1>
          <div className="hero-side">
            <p>{t.intro}</p>
            <Send t={t} />
            <a className="btn get" href={release.url}>{t.cta}</a>
            <small>{note}</small>
          </div>
          <HeroDeck t={t} onNight={onNight} />
        </main>
      </div>
      <Decks t={t} />
      <Keys t={t} />
      <Verbs t={t} />
      <App t={t} lang={lang} />
      <Workshop t={t} />
      <Icons t={t} />
      <section id="inclus" className="all">
        <h2>{t.allTitle}</h2>
        <dl>{t.all.map(([a, b]) => <div key={a}><dt>{a}</dt><dd>{b}</dd></div>)}</dl>
      </section>
      <Versus t={t} />
      <Film t={t} />
      <section id="questions" className="faq">
        <h2>{t.faqTitle}</h2>
        <div>{t.faq.map(([q, a]) => <details key={q}><summary>{q}</summary><p>{a}</p></details>)}</div>
      </section>
      <section id="telecharger" className="end">
        <h2>{t.endTitle}</h2>
        <Send t={t} />
        <a className="btn get" href={release.url}>{t.endCta}{release.version && ` ${release.version}`}</a>
        <small>{note}</small>
        <img src="assets/decks/d6.webp" width={1600} height={1000} alt="" loading="lazy" />
        <footer>
          <p>{t.foot}{STATS && ` ${t.stats}`}</p>
          <nav aria-label="NovyDeck"><a href={LATEST}>{t.notes}</a><a href={REPO}>{t.repo}</a><a href={LICENSE}>{t.license}</a></nav>
        </footer>
      </section>
    </>
  );
}
