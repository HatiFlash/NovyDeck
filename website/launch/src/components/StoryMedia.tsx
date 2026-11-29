"use client";

import { useState } from "react";
import dynamic from "next/dynamic";
import ClipPlayer from "./ClipPlayer";
import type { StoryStepIndex } from "./DeckScene";
import { SHOTS, type Locale } from "./shots";

const DeckScene = dynamic(() => import("./DeckScene"), { ssr: false });

const STATIC_KEYS = Array.from(
  { length: 15 },
  (_, i) => `assets/key-${String(i).padStart(2, "0")}.webp`
);

export function StaticDeck({ label, activeStep = 0 }: { label: string; activeStep?: StoryStepIndex }) {
  const shift = activeStep >= 2 ? 5 : 0;
  return (
    <div className="static-deck" role="img" aria-label={label} data-step={activeStep}>
      <div className={activeStep === 3 ? "static-keys is-light-chassis" : "static-keys"}>
        {STATIC_KEYS.map((_, i) => {
          const src = STATIC_KEYS[(i + shift) % 15];
          const isLit =
            (activeStep === 0 && i === 6) ||
            (activeStep === 1 && i === 7) ||
            (activeStep === 2 && i < 5) ||
            (activeStep === 3 && i === 12);
          return (
            <img
              key={i}
              src={src}
              alt=""
              loading="eager"
              className={isLit ? "is-lit" : undefined}
            />
          );
        })}
      </div>
    </div>
  );
}

export interface StoryMediaProps {
  stepIndex: StoryStepIndex;
  isActive: boolean;
  isVisible?: boolean;
  lang: Locale;
  show3D: boolean;
  deckHint: string;
  playClipLabel: string;
  pauseClipLabel: string;
  onDeckPointerMove?: (event: React.PointerEvent<HTMLDivElement>) => void;
  onDeckPointerLeave?: () => void;
}

export default function StoryMedia({
  stepIndex,
  isActive,
  isVisible = isActive,
  lang,
  show3D,
  deckHint,
  playClipLabel,
  pauseClipLabel,
  onDeckPointerMove,
  onDeckPointerLeave,
}: StoryMediaProps) {
  const [reducedLight, setReducedLight] = useState(true);

  if (stepIndex === 0) {
    return (
      <div
        className="stage-deck"
        data-story-media="deck"
        onPointerMove={onDeckPointerMove}
        onPointerLeave={onDeckPointerLeave}
      >
        {show3D && isVisible ? (
          <DeckScene label={deckHint} activeStep={0} paused={!isVisible} />
        ) : (
          <StaticDeck label={deckHint} activeStep={0} />
        )}
      </div>
    );
  }

  if (stepIndex === 1) {
    const onoffClip = SHOTS.onoff.clip!;
    return (
      <div className="story-media-shell" data-story-media="onoff">
        <figure className="story-window">
          <ClipPlayer
            clip={onoffClip}
            alt={onoffClip.ariaLabel[lang]}
            isActive={isActive}
            playLabel={playClipLabel}
            pauseLabel={pauseClipLabel}
          />
        </figure>
        {lang === "en" && (
          <p className="story-media-note">Interface shown in French.</p>
        )}
      </div>
    );
  }

  if (stepIndex === 2) {
    const mainShot = SHOTS.keys;
    return (
      <div className="story-media-shell" data-story-media="profiles">
        <figure className="story-window story-window-profiles">
          <img
            className={isActive ? "story-kenburns-img is-active" : "story-kenburns-img"}
            src={mainShot.src[lang]}
            alt={mainShot.alt[lang]}
            width={mainShot.width}
            height={mainShot.height}
            loading={isVisible ? "eager" : "lazy"}
          />
        </figure>
      </div>
    );
  }

  const darkShot = SHOTS.keys;
  const lightShot = SHOTS.appearance;
  return (
    <div className="story-media-shell" data-story-media="theme">
      <figure
        className={
          reducedLight
            ? "story-window story-window-theme is-reduced-light"
            : "story-window story-window-theme"
        }
      >
        <img
          className="story-theme-base"
          src={darkShot.src[lang]}
          alt={darkShot.alt[lang]}
          width={darkShot.width}
          height={darkShot.height}
          loading={isVisible ? "eager" : "lazy"}
        />
        <img
          className={isActive ? "story-theme-light is-active" : "story-theme-light"}
          src={lightShot.src[lang]}
          alt={lightShot.alt[lang]}
          width={lightShot.width}
          height={lightShot.height}
          loading={isVisible ? "eager" : "lazy"}
        />
        <button
          type="button"
          className="story-theme-toggle"
          onClick={() => setReducedLight((prev) => !prev)}
          aria-pressed={reducedLight}
        >
          {lang === "fr"
            ? reducedLight
              ? "Voir le thème sombre"
              : "Voir le thème clair"
            : reducedLight
              ? "Show dark theme"
              : "Show light theme"}
        </button>
      </figure>
    </div>
  );
}
