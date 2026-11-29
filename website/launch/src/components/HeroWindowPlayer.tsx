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

const BASE_PATH = (process.env.NEXT_PUBLIC_SITE_BASE_PATH || "").replace(/\/+$/, "");

function withBasePath(assetPath: string): string {
  const clean = assetPath.replace(/^\/+/, "");
  return BASE_PATH ? `${BASE_PATH}/${clean}` : clean;
}

export default function HeroWindowPlayer({
  locale,
  playLabel,
  pauseLabel,
}: HeroWindowPlayerProps) {
  const motion = HERO_MOTION[locale];
  const posterSrc = withBasePath(motion.poster);
  const webmSrc = withBasePath(motion.webm);
  const mp4Src = withBasePath(motion.mp4);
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
  const [playbackBlocked, setPlaybackBlocked] = useState(false);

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
        setPlaybackBlocked(false);
      }
      return;
    }

    if (loadedLocaleRef.current !== locale) {
      loadedLocaleRef.current = locale;
      setVideoReady(false);
      setPlaybackBlocked(false);
      video.preload = "auto";
      video.load();
    }

    let cancelled = false;
    const playPromise = video.play();
    if (playPromise && typeof playPromise.then === "function") {
      playPromise
        .then(() => {
          if (cancelled) return;
          setPlaybackBlocked(false);
          if (video.readyState >= 2) {
            setVideoReady(true);
          }
        })
        .catch((err: unknown) => {
          if (cancelled || !shouldPlayRef.current) return;
          console.warn("[HeroWindowPlayer] video.play() rejected:", err);
          setPlaybackBlocked(true);
          setVideoReady(false);
        });
    } else if (video.readyState >= 2) {
      setVideoReady(true);
    }

    return () => {
      cancelled = true;
    };
  }, [shouldPlay, locale]);

  // Pause video on unmount
  useEffect(() => {
    const video = videoRef.current;
    return () => {
      video?.pause();
    };
  }, []);

  const handleVideoReady = () => {
    if (shouldPlayRef.current && !videoRef.current?.paused) {
      setPlaybackBlocked(false);
      setVideoReady(true);
    }
  };

  const handleVideoError = () => {
    if (!shouldPlayRef.current) return;
    const mediaError = videoRef.current?.error;
    console.warn(
      "[HeroWindowPlayer] video playback error:",
      mediaError?.message || mediaError?.code || "unknown"
    );
    setPlaybackBlocked(true);
    setVideoReady(false);
  };

  const handleTogglePlay = () => {
    const video = videoRef.current;
    if (playbackBlocked) {
      setPlaybackBlocked(false);
      setUserPaused(false);
      if (constrainedNetwork) {
        setUserPlayingOverride(true);
      }
      if (video) {
        video.preload = "auto";
        if (loadedLocaleRef.current !== locale) {
          loadedLocaleRef.current = locale;
          video.load();
        }
        const playPromise = video.play();
        if (playPromise && typeof playPromise.then === "function") {
          playPromise
            .then(() => {
              setPlaybackBlocked(false);
              if (video.readyState >= 2) {
                setVideoReady(true);
              }
            })
            .catch((err: unknown) => {
              console.warn("[HeroWindowPlayer] video.play() rejected on click:", err);
              setPlaybackBlocked(true);
              setVideoReady(false);
            });
        }
      }
      return;
    }
    if (constrainedNetwork) {
      setUserPlayingOverride((prev) => !prev);
    } else {
      setUserPaused((prev) => !prev);
    }
  };

  const isPlaying = shouldPlay && !playbackBlocked;
  const showVideoLayer =
    videoReady && !playbackBlocked && (!constrainedNetwork || userPlayingOverride);

  return (
    <div
      ref={wrapRef}
      className="hero-window-wrap"
      data-hero-locale={locale}
      data-hero-playing={isPlaying ? "true" : "false"}
      data-hero-constrained={constrainedNetwork ? "true" : "false"}
      data-hero-blocked={playbackBlocked ? "true" : "false"}
    >
      <div className="hero-window-glow" aria-hidden="true" />
      <div className="hero-window-tilt">
        <figure className="hero-window">
          <img
            src={posterSrc}
            alt={motion.alt}
            width={motion.width}
            height={motion.height}
            fetchPriority="high"
            className={showVideoLayer ? "hero-poster is-hidden" : "hero-poster"}
          />
          <video
            ref={videoRef}
            className={showVideoLayer ? "hero-video is-active" : "hero-video"}
            muted
            loop
            playsInline
            preload="none"
            poster={posterSrc}
            width={motion.width}
            height={motion.height}
            aria-label={motion.ariaLabel}
            aria-hidden={!showVideoLayer}
            onCanPlay={handleVideoReady}
            onPlaying={handleVideoReady}
            onError={handleVideoError}
          >
            <source src={webmSrc} type="video/webm" />
            <source src={mp4Src} type="video/mp4" />
          </video>
          <button
            type="button"
            className="app-clip-toggle hero-clip-toggle"
            onClick={handleTogglePlay}
            aria-label={isPlaying ? pauseLabel : playLabel}
            aria-pressed={isPlaying}
          >
            {isPlaying ? (
              <Pause size={14} aria-hidden="true" />
            ) : (
              <Play size={14} aria-hidden="true" />
            )}
            <span>{isPlaying ? pauseLabel : playLabel}</span>
          </button>
        </figure>

        {locale === "en" && (
          <p className="hero-motion-note">App UI shown in French.</p>
        )}
      </div>
    </div>
  );
}
