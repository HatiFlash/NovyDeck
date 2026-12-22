"use client";
import { useCallback, useEffect, useState } from "react";
import HeroDeck from "./HeroDeck";
import Keys from "./Keys";
import { App, Decks, Film, Icons, Verbs, Workshop } from "./Sections";
import { COPY, INSTALLER, LATEST, LICENSE, REPO, type Locale } from "./content";
import { formatStarCount } from "./githubStars";

export default function Site({ stars }: { stars: number | null }) {
  const [lang, setLang] = useState<Locale>("fr");
  const [menu, setMenu] = useState(false);
  const [night, setNight] = useState(false);
  const t = COPY[lang];
  const onNight = useCallback((on: boolean) => setNight(on), []);
  useEffect(() => { try { if (localStorage.getItem("novydeck:lang") === "en") setLang("en"); } catch { /* stockage bloqué */ } }, []);
  useEffect(() => { document.documentElement.lang = lang; }, [lang]);
  const swap = () => { const n = lang === "fr" ? "en" : "fr"; setLang(n); try { localStorage.setItem("novydeck:lang", n); } catch { /* stockage bloqué */ } };

  return (
    <>
      <a className="skip" href="#contenu">{t.skip}</a>
      <div className="top" data-night={night}>
        <header>
          <a className="logo" href="#contenu"><img src="assets/novydeck-logo.webp" width={220} height={220} alt="" />NovyDeck</a>
          <nav aria-label={t.navLabel} data-open={menu} id="menu">
            {t.nav.map(([h, l]) => <a key={h} href={h} onClick={() => setMenu(false)}>{l}</a>)}
            <a href={REPO}>GitHub{stars !== null && <span className="stars" aria-label={t.stars(stars)}>★ {formatStarCount(stars, lang)}</span>}</a>
          </nav>
          <button type="button" className="lang" onClick={swap} aria-label={`${t.lang}, ${t.langLabel}`}>{t.lang}</button>
          <a className="btn small" href={INSTALLER}>{t.download}</a>
          <button type="button" className="burger" aria-expanded={menu} aria-controls="menu" onClick={() => setMenu(!menu)}>{menu ? t.close : t.menu}</button>
        </header>
        <main id="contenu" tabIndex={-1} className="hero">
          <h1>{t.h1}</h1>
          <div className="hero-side">
            <p>{t.intro}</p>
            <a className="btn" href={INSTALLER}>{t.cta}</a>
            <small>{t.ctaNote}</small>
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
      <Film t={t} />
      <section id="questions" className="faq">
        <h2>{t.faqTitle}</h2>
        <div>{t.faq.map(([q, a]) => <details key={q}><summary>{q}</summary><p>{a}</p></details>)}</div>
      </section>
      <section id="telecharger" className="end">
        <h2>{t.endTitle}</h2>
        <a className="btn" href={INSTALLER}>{t.endCta}</a>
        <small>{t.ctaNote}</small>
        <img src="assets/decks/d6.webp" width={1600} height={1000} alt="" loading="lazy" />
        <footer>
          <p>{t.foot}</p>
          <nav aria-label="NovyDeck"><a href={LATEST}>{t.notes}</a><a href={REPO}>{t.repo}</a><a href={LICENSE}>{t.license}</a></nav>
        </footer>
      </section>
    </>
  );
}
