"use client";

import { useEffect, useRef, useState } from "react";
import { Pause, Play } from "lucide-react";
import {
  isConstrainedConnection,
  shouldPlayHeroClip,
  type NetworkConnectionLike,
} from "./clipPlayback";
import { HERO_MOTION, type Locale } from "./shots";

interface HeroWindowPlayerProps {
  locale: Locale;
  playLabel: string;
  pauseLabel: string;
}

function getNavigatorConnection(): NetworkConnectionLike | null {
  if (typeof navigator === "undefined") return null;
  const nav = navigator as Navigator & {
    connection?: NetworkConnectionLike;
    mozConnection?: NetworkConnectionLike;
    webkitConnection?: NetworkConnectionLike;
  };
  return nav.connection ?? nav.mozConnection ?? nav.webkitConnection ?? null;
}

function selectMotionUrl(locale: Locale, video: HTMLVideoElement): string {
  const motion = HERO_MOTION[locale];
  if (motion.webm && video.canPlayType("video/webm") !== "") {
    return motion.webm;
  }
  return motion.mp4;
}

export default function HeroWindowPlayer({
  locale,
  playLabel,
  pauseLabel,
}: HeroWindowPlayerProps) {
  const motion = HERO_MOTION[locale];
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const loadedLocaleRef = useRef<Locale | null>(null);

  const [hydrated, setHydrated] = useState(false);
  const [isVisible, setIsVisible] = useState(true);
  const [isDocumentHidden, setIsDocumentHidden] = useState(false);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [constrainedNetwork, setConstrainedNetwork] = useState(false);
  const [userPaused, setUserPaused] = useState(false);
  const [userPlayingOverride, setUserPlayingOverride] = useState(false);
  const [videoReady, setVideoReady] = useState(false);

  const shouldPlayRef = useRef(false);

  // Hydrate environment listeners (reduced-motion, Save-Data/slow network, tab visibility, IntersectionObserver, subtle scroll tilt)
  useEffect(() => {
    setHydrated(true);

    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    const syncMotion = () => setReducedMotion(mq.matches);
    syncMotion();
    mq.addEventListener("change", syncMotion);

    const conn = getNavigatorConnection();
    const syncConnection = () => setConstrainedNetwork(isConstrainedConnection(conn));
    syncConnection();
    const connTarget = conn as (NetworkConnectionLike & EventTarget) | null;
    connTarget?.addEventListener?.("change", syncConnection);

    const syncVisibility = () => setIsDocumentHidden(document.hidden);
    syncVisibility();
    document.addEventListener("visibilitychange", syncVisibility);

    const el = wrapRef.current;
    let observer: IntersectionObserver | null = null;
    if (el && typeof IntersectionObserver !== "undefined") {
      observer = new IntersectionObserver(
        (entries) => {
          const entry = entries[0];
          setIsVisible(Boolean(entry && entry.isIntersecting && entry.intersectionRatio >= 0.15));
        },
        { threshold: [0, 0.15] }
      );
      observer.observe(el);
    }

    let rafId = 0;
    const syncScrollTilt = () => {
      rafId = 0;
      if (!el) return;
      if (mq.matches) {
        el.style.setProperty("--hero-scroll-tilt", "0deg");
        el.style.setProperty("--hero-scroll-shift", "0px");
        return;
      }
      const ratio = Math.max(0, Math.min(1, window.scrollY / 400));
      el.style.setProperty("--hero-scroll-tilt", `${(ratio * 2.4).toFixed(2)}deg`);
      el.style.setProperty("--hero-scroll-shift", `${(-ratio * 8).toFixed(2)}px`);
    };
    const onScroll = () => {
      if (!rafId) rafId = window.requestAnimationFrame(syncScrollTilt);
    };
    syncScrollTilt();
    window.addEventListener("scroll", onScroll, { passive: true });

    return () => {
      mq.removeEventListener("change", syncMotion);
      connTarget?.removeEventListener?.("change", syncConnection);
      document.removeEventListener("visibilitychange", syncVisibility);
      window.removeEventListener("scroll", onScroll);
      if (rafId) window.cancelAnimationFrame(rafId);
      observer?.disconnect();
    };
  }, []);

  const shouldPlay =
    hydrated &&
    shouldPlayHeroClip({
      isActive: true,
      isVisible,
      isDocumentHidden,
      reducedMotion,
      constrainedNetwork,
      userPaused,
      userPlayingOverride,
    });
  shouldPlayRef.current = shouldPlay;

  // Load, switch locale, play or pause cleanly
  useEffect(() => {
    const video = videoRef.current;
    if (!video) return;

    if (!shouldPlay) {
      video.pause();
      if (loadedLocaleRef.current && loadedLocaleRef.current !== locale) {
        loadedLocaleRef.current = null;
        setVideoReady(false);
      }
      return;
    }

    if (loadedLocaleRef.current !== locale) {
      const nextSrc = selectMotionUrl(locale, video);
      loadedLocaleRef.current = locale;
      setVideoReady(false);
      video.preload = "auto";
      video.src = nextSrc;
      video.load();
    }

    const playPromise = video.play();
    if (playPromise && typeof playPromise.catch === "function") {
      playPromise.catch(() => {});
    }
    if (video.readyState >= 2) {
      setVideoReady(true);
    }
  }, [shouldPlay, locale]);

  // Pause video on unmount
  useEffect(() => {
    const video = videoRef.current;
    return () => {
      video?.pause();
    };
  }, []);

  const handleVideoReady = () => {
    if (shouldPlayRef.current) {
      setVideoReady(true);
    }
  };

  const handleTogglePlay = () => {
    if (constrainedNetwork) return;
    if (reducedMotion) {
      setUserPlayingOverride((prev) => !prev);
    } else {
      setUserPaused((prev) => !prev);
    }
  };

  const showVideoLayer =
    videoReady && !constrainedNetwork && (!reducedMotion || userPlayingOverride);

  return (
    <div
      ref={wrapRef}
      className="hero-window-wrap"
      data-hero-locale={locale}
      data-hero-playing={shouldPlay ? "true" : "false"}
      data-hero-constrained={constrainedNetwork ? "true" : "false"}
    >
      <div className="hero-window-glow" aria-hidden="true" />
      <div className="hero-window-tilt">
        <figure className="hero-window">
          <img
            src={motion.poster}
            alt={motion.alt}
            width={motion.width}
            height={motion.height}
            fetchPriority="high"
            className={showVideoLayer ? "hero-poster is-hidden" : "hero-poster"}
          />
          {!constrainedNetwork && (
            <video
              ref={videoRef}
              className={showVideoLayer ? "hero-video is-active" : "hero-video"}
              muted
              loop
              playsInline
              preload="none"
              poster={motion.poster}
              width={motion.width}
              height={motion.height}
              aria-label={motion.ariaLabel}
              aria-hidden={!showVideoLayer}
              onCanPlay={handleVideoReady}
              onPlaying={handleVideoReady}
            />
          )}
          {!constrainedNetwork && (
            <button
              type="button"
              className="app-clip-toggle hero-clip-toggle"
              onClick={handleTogglePlay}
              aria-label={shouldPlay ? pauseLabel : playLabel}
              aria-pressed={shouldPlay}
            >
              {shouldPlay ? (
                <Pause size={14} aria-hidden="true" />
              ) : (
                <Play size={14} aria-hidden="true" />
              )}
              <span>{shouldPlay ? pauseLabel : playLabel}</span>
            </button>
          )}
        </figure>

        {locale === "en" && (
          <p className="hero-motion-note">App UI shown in French.</p>
        )}
      </div>
    </div>
  );
}
