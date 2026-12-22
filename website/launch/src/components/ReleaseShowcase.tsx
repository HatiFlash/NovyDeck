"use client";

import { useEffect, useRef, useState } from "react";
import { FileDown, RotateCcw } from "lucide-react";
import ClipPlayer from "./ClipPlayer";
import {
  ANIMATED_ICONS,
  AUDIO_PREVIEW,
  RELEASE_CAPTURES,
  STYLE_ICONS,
  WEATHER_KEYS,
  iconSrc,
  restSrc,
  transitionSrc,
  type AnimatedIcon,
  type IconStyle,
  type ReleaseViewId,
} from "./releaseShots";
import type { Locale } from "./shots";

interface ReleaseView {
  id: ReleaseViewId;
  tab: string;
  title: string;
  body: string;
  points: string[];
  note: string;
}

interface ReleaseCopy {
  title: string;
  lead: string;
  views: ReleaseView[];
  styleLabel: string;
  styleGrid: string;
  pressHint: string;
  previewCaption: string;
  dropHint: string;
  dropReset: string;
  emptyKey: string;
  dropped: (file: string, key: number) => string;
  replaced: (file: string, key: number) => string;
  weatherSource: string;
}

const COPY: Record<Locale, ReleaseCopy> = {
  fr: {
    title: "Nouveautés de la 0.23.4",
    lead: "Deux styles d’icônes, des touches qui s’animent, des applications à déposer directement sur le deck. Et, à part, le plugin Météo dans le catalogue.",
    views: [
      {
        id: "styles",
        tab: "Styles d’icônes",
        title: "Monochrome ou iOS, au choix",
        body: "Un réglage change toutes les icônes de base d’un coup. Vos propres images ne sont pas touchées.",
        points: [
          "81 icônes dessinées dans les deux styles",
          "Monochrome par défaut : trait clair sur fond noir, avec un accent de couleur sur certains états",
          "iOS : pictogramme sur une tuile arrondie",
        ],
        note: "Pictogrammes du pack 0.23.4. La grille est une illustration, pas une capture de l’application.",
      },
      {
        id: "animated",
        tab: "Icônes animées",
        title: "L’icône réagit à la touche",
        body: "Couper le micro, passer au casque, allumer une prise avec le plugin Home Assistant : l’icône joue une courte transition, puis se pose.",
        points: [
          "127 icônes animées au catalogue, dans les deux styles",
          "Sur les actions prises en charge, l’animation joue une fois, à l’appui ou au changement d’état",
          "Si vous coupez les animations des touches, seule l’icône fixe s’affiche",
        ],
        note: "Fichiers du pack 0.23.4, joués par cette page et non filmés dans l’application.",
      },
      {
        id: "drop",
        tab: "Glisser-déposer",
        title: "Déposez une application, la touche est prête",
        body: "Faites glisser un raccourci ou un programme Windows sur une touche. NovyDeck crée l’action de lancement et reprend le nom et l’icône de l’application.",
        points: [
          "Formats : .exe, .lnk, .url, .appref-ms, .com, .bat, .cmd, .ps1",
          "La touche visée s’affiche pendant le glissement",
          "Sur une touche déjà remplie, le lancement remplace son contenu ; Ctrl+Z annule",
        ],
        note: "Démonstration propre à ce site, avec des fichiers fictifs. L’application reprend l’icône réelle du programme.",
      },
      {
        id: "weather",
        tab: "Plugin Météo",
        title: "La météo sur une touche",
        body: "Un plugin séparé, pas une fonction intégrée à NovyDeck. Il affiche le temps actuel ou la prévision du jour ou du lendemain, pour la ville de votre choix. Un appui force la mise à jour.",
        points: [
          "Aucune clé API ni compte",
          "°C ou °F, mise à jour toutes les 15 minutes par défaut",
          "Aucune requête quand aucune touche météo n’est affichée",
        ],
        note: "Rendus du plugin avec des données de test. Publié séparément dans le catalogue de plugins.",
      },
    ],
    styleLabel: "Style d’icônes",
    styleGrid: "Quinze icônes du pack de base, style",
    pressHint: "Appuyez sur une touche pour changer son état.",
    previewCaption: "Aperçu : transitions entre casque, enceintes, écouteurs et écran.",
    dropHint: "Glissez un fichier sur une touche, ou cliquez dessus.",
    dropReset: "Recommencer",
    emptyKey: "vide",
    dropped: (file, key) => `${file} est prêt sur la touche ${key}.`,
    replaced: (file, key) => `${file} a remplacé le contenu de la touche ${key}.`,
    weatherSource: "Données météo : Open-Meteo.com (CC BY 4.0)",
  },
  en: {
    title: "New in 0.23.4",
    lead: "Two icon styles, keys that animate, apps you can drop straight onto the deck. Separately, the Weather plugin is published in the catalogue.",
    views: [
      {
        id: "styles",
        tab: "Icon styles",
        title: "Monochrome or iOS, your pick",
        body: "One setting switches every built-in icon at once. Your own images are left alone.",
        points: [
          "81 icons drawn in both styles",
          "Monochrome by default: light lines on black, with a colour accent on some states",
          "iOS: glyph on a rounded tile",
        ],
        note: "Icons from the 0.23.4 pack. The grid is an illustration, not an app screenshot.",
      },
      {
        id: "animated",
        tab: "Animated icons",
        title: "The icon responds to the key",
        body: "Mute the mic, switch to headphones, turn on a plug with the Home Assistant plugin: the icon plays a short transition, then settles.",
        points: [
          "127 animated icons in the catalogue, in both styles",
          "On supported actions, the animation plays once, on press or when the state changes",
          "Turn key animations off and only the still icon is shown",
        ],
        note: "Files from the 0.23.4 pack, played by this page rather than filmed in the app.",
      },
      {
        id: "drop",
        tab: "Drag and drop",
        title: "Drop an app and the key is ready",
        body: "Drag a Windows shortcut or program onto a key. NovyDeck creates the launch action and picks up the app’s name and icon.",
        points: [
          "Formats: .exe, .lnk, .url, .appref-ms, .com, .bat, .cmd, .ps1",
          "The target key is shown while you drag",
          "On a key that is already set up, the launch replaces its content; Ctrl+Z undoes it",
        ],
        note: "A demo built for this site, with made-up files. The app uses the program’s real icon.",
      },
      {
        id: "weather",
        tab: "Weather plugin",
        title: "The weather on a key",
        body: "A separate plugin, not a built-in NovyDeck feature. It shows current conditions, or the forecast for today or tomorrow, for the city you choose. Press the key to refresh.",
        points: [
          "No API key and no account",
          "°C or °F, refreshed every 15 minutes by default",
          "No requests while no weather key is on screen",
        ],
        note: "Plugin renders using test data. Published separately in the plugin catalogue.",
      },
    ],
    styleLabel: "Icon style",
    styleGrid: "Fifteen icons from the built-in pack, style:",
    pressHint: "Press a key to change its state.",
    previewCaption: "Preview: transitions between headphones, speakers, earbuds and screen.",
    dropHint: "Drag a file onto a key, or click it.",
    dropReset: "Start over",
    emptyKey: "empty",
    dropped: (file, key) => `${file} is ready on key ${key}.`,
    replaced: (file, key) => `${file} replaced what was on key ${key}.`,
    weatherSource: "Weather data by Open-Meteo.com (CC BY 4.0)",
  },
};

const STYLES: { id: IconStyle; label: string }[] = [
  { id: "mono", label: "Monochrome" },
  { id: "ios", label: "iOS" },
];

function StyleSwitch({
  value,
  label,
  onChange,
}: {
  value: IconStyle;
  label: string;
  onChange: (style: IconStyle) => void;
}) {
  return (
    <div className="release-switch" role="group" aria-label={label} data-style={value}>
      {STYLES.map((style) => (
        <button
          key={style.id}
          type="button"
          aria-pressed={value === style.id}
          onClick={() => onChange(style.id)}
        >
          {style.label}
        </button>
      ))}
    </div>
  );
}

/** Une touche qui joue le vrai GIF de transition une fois, puis se pose sur l'image de repos. */
function AnimatedKey({ icon, style, lang }: { icon: AnimatedIcon; style: IconStyle; lang: Locale }) {
  const [toggled, setToggled] = useState(false);
  const [playing, setPlaying] = useState<string | null>(null);
  const run = useRef(0);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const objectUrl = useRef<string | null>(null);

  const stop = () => {
    run.current += 1;
    if (timer.current) clearTimeout(timer.current);
    if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
    timer.current = null;
    objectUrl.current = null;
  };

  useEffect(() => stop, []);

  const press = async () => {
    stop();
    setPlaying(null);
    const next = !toggled;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setToggled(next);
      return;
    }
    const current = run.current;
    try {
      const response = await fetch(transitionSrc(style, icon.id, toggled));
      if (!response.ok) throw new Error(String(response.status));
      const blob = await response.blob();
      if (current !== run.current) return;
      // Une URL d'objet neuve relance le GIF depuis sa première image.
      objectUrl.current = URL.createObjectURL(blob);
      setPlaying(objectUrl.current);
      timer.current = setTimeout(() => setPlaying(null), icon.durationMs);
    } catch {
      // Sans le GIF, la touche passe directement à l'image de repos.
    }
    if (current === run.current) setToggled(next);
  };

  const state = icon.states[lang][toggled ? 1 : 0];
  return (
    <button
      type="button"
      className="release-anim-key"
      data-icon={icon.id}
      data-toggled={toggled}
      onClick={press}
    >
      <span className="release-key">
        <img src={playing ?? restSrc(style, icon.id, toggled)} alt="" width={85} height={85} />
      </span>
      <span className="release-key-text">
        <span className="release-key-label">{icon.label[lang]}</span>
        <span className="release-key-state">{state}</span>
      </span>
    </button>
  );
}

const DEMO_FILES: Record<Locale, string[]> = {
  fr: ["Montage.lnk", "Jeu.url", "Outil.exe"],
  en: ["Editor.lnk", "Game.url", "Tool.exe"],
};

interface DemoKey {
  icon: string | null;
  file: number | null;
  loading: boolean;
}

const DEMO_KEYS: DemoKey[] = ["mic", null, "obs", null, "play-pause", null].map((icon) => ({
  icon,
  file: null,
  loading: false,
}));

function DropDemo({ copy, lang }: { copy: ReleaseCopy; lang: Locale }) {
  const [keys, setKeys] = useState(DEMO_KEYS);
  const [hover, setHover] = useState<number | null>(null);
  const [last, setLast] = useState<{ file: number; key: number; replaced: boolean } | null>(null);
  const dragged = useRef<number | null>(null);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const files = DEMO_FILES[lang];
  const placed = new Set(keys.map((key) => key.file).filter((file) => file !== null));

  const clearTimers = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
  };
  useEffect(() => clearTimers, []);

  const drop = (file: number, target: number) => {
    setHover(null);
    const replaced = keys[target].icon !== null || keys[target].file !== null;
    setLast({ file, key: target, replaced });
    const update = (patch: Partial<DemoKey>) =>
      setKeys((all) => all.map((key, i) => (i === target ? { ...key, ...patch } : key)));
    // Comme dans l’application, le dépôt remplace la touche visée.
    update({ icon: null, file, loading: true });
    timers.current.push(setTimeout(() => update({ loading: false }), 650));
  };

  const reset = () => {
    clearTimers();
    setKeys(DEMO_KEYS);
    setLast(null);
  };

  return (
    <div className="release-drop">
      <div className="release-files">
        {files.map((name, file) => (
          <button
            key={name}
            type="button"
            className="release-file"
            draggable={!placed.has(file)}
            disabled={placed.has(file)}
            onDragStart={(event) => {
              dragged.current = file;
              event.dataTransfer.setData("text/plain", name);
              event.dataTransfer.effectAllowed = "copy";
            }}
            onDragEnd={() => {
              dragged.current = null;
              setHover(null);
            }}
            onClick={() => {
              const target = keys.findIndex((key) => key.icon === null && key.file === null);
              if (target >= 0) drop(file, target);
            }}
          >
            <FileDown size={16} aria-hidden="true" />
            <span>{name}</span>
          </button>
        ))}
      </div>
      <ol className="release-chassis release-drop-keys">
        {keys.map((key, index) => (
          <li
            key={index}
            className={hover === index ? "release-key is-target" : "release-key"}
            data-loading={key.loading || undefined}
            onDragOver={(event) => {
              if (dragged.current === null) return;
              event.preventDefault();
              event.dataTransfer.dropEffect = "copy";
              setHover(index);
            }}
            onDragLeave={() => setHover((current) => (current === index ? null : current))}
            onDrop={(event) => {
              event.preventDefault();
              if (dragged.current !== null) drop(dragged.current, index);
              dragged.current = null;
            }}
          >
            {key.loading ? (
              <span className="release-loader" aria-hidden="true">
                <i />
                <i />
                <i />
              </span>
            ) : key.icon || key.file !== null ? (
              <img
                className={key.file !== null ? "is-dropped" : undefined}
                src={iconSrc("mono", key.icon ?? "launch-app")}
                alt={key.file !== null ? files[key.file] : ""}
                width={144}
                height={144}
              />
            ) : (
              <span className="visually-hidden">{copy.emptyKey}</span>
            )}
            {key.file !== null && !key.loading && (
              <span className="release-drop-name" aria-hidden="true">
                {files[key.file].replace(/\.\w+$/, "")}
              </span>
            )}
          </li>
        ))}
      </ol>
      <div className="release-drop-status">
        <p role="status">
          {last
            ? (last.replaced ? copy.replaced : copy.dropped)(files[last.file], last.key + 1)
            : copy.dropHint}
        </p>
        {last && (
          <button type="button" className="release-reset" onClick={reset}>
            <RotateCcw size={14} aria-hidden="true" />
            <span>{copy.dropReset}</span>
          </button>
        )}
      </div>
    </div>
  );
}

export default function ReleaseShowcase({
  lang,
  playLabel,
  pauseLabel,
}: {
  lang: Locale;
  playLabel: string;
  pauseLabel: string;
}) {
  const copy = COPY[lang];
  const [active, setActive] = useState(0);
  const [style, setStyle] = useState<IconStyle>("mono");
  const tabs = useRef<(HTMLButtonElement | null)[]>([]);
  const view = copy.views[active];
  const capture = RELEASE_CAPTURES[view.id];
  const styleSwitch = <StyleSwitch value={style} label={copy.styleLabel} onChange={setStyle} />;

  const handleKeyDown = (event: React.KeyboardEvent) => {
    const count = copy.views.length;
    const next = {
      ArrowRight: (active + 1) % count,
      ArrowLeft: (active - 1 + count) % count,
      Home: 0,
      End: count - 1,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    setActive(next);
    tabs.current[next]?.focus();
  };

  return (
    <section id="new" className="release-section" aria-labelledby="release-title">
      <div className="frame">
        <div className="section-header" data-reveal="">
          <h2 id="release-title">{copy.title}</h2>
          <p className="section-lead">{copy.lead}</p>
        </div>

        <div data-reveal="">
          <div className="release-tabs" role="tablist" aria-label={copy.title}>
            {copy.views.map((item, index) => (
              <button
                key={item.id}
                ref={(el) => {
                  tabs.current[index] = el;
                }}
                id={`release-tab-${item.id}`}
                type="button"
                role="tab"
                aria-selected={active === index}
                aria-controls="release-panel"
                tabIndex={active === index ? 0 : -1}
                className={active === index ? "app-tab is-active" : "app-tab"}
                onClick={() => setActive(index)}
                onKeyDown={handleKeyDown}
              >
                {item.tab}
              </button>
            ))}
          </div>

          <div
            className="release-panel"
            id="release-panel"
            role="tabpanel"
            aria-labelledby={`release-tab-${view.id}`}
            data-view={view.id}
          >
            <div className="release-copy" key={`copy-${view.id}`}>
              <h3>{view.title}</h3>
              <p>{view.body}</p>
              <ul className="app-points">
                {view.points.map((point) => (
                  <li key={point}>{point}</li>
                ))}
              </ul>
              {!capture && <p className="release-provenance">{view.note}</p>}
            </div>

            <div className="release-media" key={`media-${view.id}`}>
              {capture ? (
                <figure className="release-capture">
                  {capture.clip ? (
                    <ClipPlayer
                      clip={capture.clip}
                      alt={capture.clip.ariaLabel[lang]}
                      isActive
                      playLabel={playLabel}
                      pauseLabel={pauseLabel}
                    />
                  ) : (
                    <img
                      src={capture.src[lang]}
                      alt={capture.alt[lang]}
                      width={capture.width}
                      height={capture.height}
                      loading="lazy"
                    />
                  )}
                  {capture.caption && <figcaption>{capture.caption[lang]}</figcaption>}
                </figure>
              ) : view.id === "styles" ? (
                <>
                  {styleSwitch}
                  <div
                    className="release-chassis release-style-grid"
                    role="img"
                    aria-label={`${copy.styleGrid} ${style === "ios" ? "iOS" : "Monochrome"}`}
                    data-style={style}
                  >
                    {STYLE_ICONS.map((name, index) => (
                      <span
                        key={name}
                        className="release-key"
                        style={{ "--i": index } as React.CSSProperties}
                      >
                        {STYLES.map(({ id }) => (
                          <img
                            key={id}
                            data-layer={id}
                            src={iconSrc(id, name)}
                            alt=""
                            width={144}
                            height={144}
                            loading="lazy"
                          />
                        ))}
                      </span>
                    ))}
                  </div>
                </>
              ) : view.id === "animated" ? (
                <>
                  {styleSwitch}
                  <div className="release-anim-keys">
                    {ANIMATED_ICONS.map((icon) => (
                      <AnimatedKey key={`${style}-${icon.id}`} icon={icon} style={style} lang={lang} />
                    ))}
                  </div>
                  <p className="release-hint">{copy.pressHint}</p>
                </>
              ) : view.id === "drop" ? (
                <DropDemo copy={copy} lang={lang} />
              ) : (
                <>
                  <ul className="release-chassis release-weather">
                    {WEATHER_KEYS.map((key) => (
                      <li key={key.src}>
                        <span className="release-key">
                          <img src={key.src} alt="" width={144} height={144} loading="lazy" />
                        </span>
                        <span className="release-key-label">{key.label[lang]}</span>
                      </li>
                    ))}
                  </ul>
                  <p className="release-hint">
                    <a href="https://open-meteo.com/" target="_blank" rel="noopener noreferrer">
                      {copy.weatherSource}
                    </a>
                  </p>
                </>
              )}
            </div>

            {view.id === "animated" && !capture && (
              <figure className="release-preview">
                <ClipPlayer
                  key={style}
                  clip={AUDIO_PREVIEW[style]}
                  alt={AUDIO_PREVIEW[style].ariaLabel[lang]}
                  isActive
                  playLabel={playLabel}
                  pauseLabel={pauseLabel}
                />
                <figcaption>{copy.previewCaption}</figcaption>
              </figure>
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
