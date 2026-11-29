"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Pause, Play } from "lucide-react";
import {
  isConstrainedConnection,
  shouldPlayHeroClip,
  type NetworkConnectionLike,
} from "./clipPlayback";
import { HERO_CLIPS, SHOTS, type Locale } from "./shots";

const CROSSFADE_SEC = 0.6;
const CLIP_COUNT = HERO_CLIPS.length;

type SlotIndex = 0 | 1;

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

function selectSourceUrl(clipIndex: number, video: HTMLVideoElement | null): string {
  const clip = HERO_CLIPS[clipIndex].clip;
  if (video && clip.webm && video.canPlayType("video/webm") !== "") {
    return clip.webm;
  }
  return clip.mp4 ?? clip.webm ?? "";
}

export default function HeroWindowPlayer({
  locale,
  playLabel,
  pauseLabel,
}: HeroWindowPlayerProps) {
  const heroShot = SHOTS.keys;
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const videoRefs = useRef<[HTMLVideoElement | null, HTMLVideoElement | null]>([null, null]);
  const loadedClipRef = useRef<[number | null, number | null]>([null, null]);
  const transitioningRef = useRef(false);
  const fadeTimerRef = useRef<number | null>(null);

  const [hydrated, setHydrated] = useState(false);
  const [isVisible, setIsVisible] = useState(true);
  const [isDocumentHidden, setIsDocumentHidden] = useState(false);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [constrainedNetwork, setConstrainedNetwork] = useState(false);
  const [userPaused, setUserPaused] = useState(false);
  const [userPlayingOverride, setUserPlayingOverride] = useState(false);

  const [activeSlot, setActiveSlot] = useState<SlotIndex>(0);
  const [slotClips, setSlotClips] = useState<[number, number]>([0, 1]);
  const [activeClipIndex, setActiveClipIndex] = useState(0);
  const [videoReady, setVideoReady] = useState(false);
  const [progress, setProgress] = useState(0);

  const activeSlotRef = useRef<SlotIndex>(0);
  const activeClipRef = useRef<number>(0);
  const shouldPlayRef = useRef<boolean>(false);

  activeSlotRef.current = activeSlot;
  activeClipRef.current = activeClipIndex;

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
      if (fadeTimerRef.current !== null) {
        window.clearTimeout(fadeTimerRef.current);
      }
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

  const loadClipIntoSlot = useCallback((slot: SlotIndex, clipIndex: number, preload: "auto" | "none") => {
    const video = videoRefs.current[slot];
    if (!video) return;
    if (loadedClipRef.current[slot] === clipIndex) {
      if (video.preload !== preload) video.preload = preload;
      return;
    }
    const src = selectSourceUrl(clipIndex, video);
    if (!src) return;
    loadedClipRef.current[slot] = clipIndex;
    video.preload = preload;
    video.src = src;
    video.load();
  }, []);

  const preloadStandby = useCallback(
    (standbySlot: SlotIndex, nextClipIndex: number) => {
      setSlotClips((prev) => {
        if (prev[standbySlot] === nextClipIndex) return prev;
        const copy: [number, number] = [prev[0], prev[1]];
        copy[standbySlot] = nextClipIndex;
        return copy;
      });
      loadClipIntoSlot(standbySlot, nextClipIndex, "auto");
    },
    [loadClipIntoSlot]
  );

  const transitionToClip = useCallback(
    (targetClipIndex: number) => {
      if (transitioningRef.current) return;
      const prevSlot = activeSlotRef.current;
      const nextSlot: SlotIndex = prevSlot === 0 ? 1 : 0;
      const nextVideo = videoRefs.current[nextSlot];
      const prevVideo = videoRefs.current[prevSlot];
      if (!nextVideo) return;

      transitioningRef.current = true;
      if (fadeTimerRef.current !== null) {
        window.clearTimeout(fadeTimerRef.current);
        fadeTimerRef.current = null;
      }

      setSlotClips((prev) => {
        const copy: [number, number] = [prev[0], prev[1]];
        copy[nextSlot] = targetClipIndex;
        return copy;
      });
      loadClipIntoSlot(nextSlot, targetClipIndex, "auto");

      const startCrossfade = () => {
        if (!shouldPlayRef.current) {
          transitioningRef.current = false;
          return;
        }
        try {
          nextVideo.currentTime = 0;
        } catch {
          // Ignore seek errors before metadata is ready
        }
        const playPromise = nextVideo.play();
        if (playPromise && typeof playPromise.catch === "function") {
          playPromise.catch(() => {});
        }
        setActiveSlot(nextSlot);
        setActiveClipIndex(targetClipIndex);
        setProgress(0);
        setVideoReady(true);

        fadeTimerRef.current = window.setTimeout(() => {
          prevVideo?.pause();
          const upcomingClip = (targetClipIndex + 1) % CLIP_COUNT;
          preloadStandby(prevSlot, upcomingClip);
          transitioningRef.current = false;
          fadeTimerRef.current = null;
        }, Math.round(CROSSFADE_SEC * 1000) + 40);
      };

      if (nextVideo.readyState >= 2) {
        startCrossfade();
      } else {
        const onReady = () => {
          nextVideo.removeEventListener("canplay", onReady);
          startCrossfade();
        };
        nextVideo.addEventListener("canplay", onReady, { once: true });
      }
    },
    [loadClipIntoSlot, preloadStandby]
  );

  // Start / pause playback cleanly when shouldPlay changes
  useEffect(() => {
    const slot = activeSlotRef.current;
    const standbySlot: SlotIndex = slot === 0 ? 1 : 0;
    const activeVideo = videoRefs.current[slot];
    const standbyVideo = videoRefs.current[standbySlot];

    if (!shouldPlay) {
      activeVideo?.pause();
      standbyVideo?.pause();
      return;
    }

    const currentClip = activeClipRef.current;
    const nextClip = (currentClip + 1) % CLIP_COUNT;
    loadClipIntoSlot(slot, currentClip, "auto");
    preloadStandby(standbySlot, nextClip);

    if (activeVideo) {
      const playPromise = activeVideo.play();
      if (playPromise && typeof playPromise.catch === "function") {
        playPromise.catch(() => {});
      }
      if (activeVideo.readyState >= 2) {
        setVideoReady(true);
      }
    }
  }, [shouldPlay, loadClipIntoSlot, preloadStandby]);

  // Smooth progress bar animation frame loop while playing
  useEffect(() => {
    if (!shouldPlay) return;
    let rafId = 0;
    const tick = () => {
      const slot = activeSlotRef.current;
      const video = videoRefs.current[slot];
      if (video && Number.isFinite(video.duration) && video.duration > 0) {
        const ratio = Math.max(0, Math.min(1, video.currentTime / video.duration));
        setProgress(ratio);
        if (
          !transitioningRef.current &&
          video.duration > CROSSFADE_SEC * 2 &&
          video.currentTime >= video.duration - CROSSFADE_SEC
        ) {
          transitionToClip((activeClipRef.current + 1) % CLIP_COUNT);
        }
      }
      rafId = window.requestAnimationFrame(tick);
    };
    rafId = window.requestAnimationFrame(tick);
    return () => window.cancelAnimationFrame(rafId);
  }, [shouldPlay, transitionToClip]);

  // Pause videos on unmount
  useEffect(() => {
    const refs = videoRefs.current;
    return () => {
      refs[0]?.pause();
      refs[1]?.pause();
    };
  }, []);

  const handleCanPlay = (slot: SlotIndex) => {
    if (slot === activeSlotRef.current && shouldPlayRef.current) {
      setVideoReady(true);
    }
  };

  const handleEnded = (slot: SlotIndex) => {
    if (slot !== activeSlotRef.current || !shouldPlayRef.current) return;
    transitionToClip((activeClipRef.current + 1) % CLIP_COUNT);
  };

  const handleTogglePlay = () => {
    if (constrainedNetwork) return;
    if (reducedMotion) {
      setUserPlayingOverride((prev) => !prev);
    } else {
      setUserPaused((prev) => !prev);
    }
  };

  const handleSelectClip = (clipIndex: number) => {
    if (constrainedNetwork) return;
    if (reducedMotion && !userPlayingOverride) {
      setUserPlayingOverride(true);
    } else if (!reducedMotion && userPaused) {
      setUserPaused(false);
    }
    if (clipIndex === activeClipRef.current) {
      const activeVideo = videoRefs.current[activeSlotRef.current];
      if (activeVideo) {
        try {
          activeVideo.currentTime = 0;
        } catch {
          // Ignore
        }
        const p = activeVideo.play();
        if (p && typeof p.catch === "function") p.catch(() => {});
      }
      setProgress(0);
      return;
    }
    transitioningRef.current = false;
    shouldPlayRef.current = true;
    transitionToClip(clipIndex);
  };

  const activeClip = HERO_CLIPS[activeClipIndex];
  const showVideoLayer = videoReady && !constrainedNetwork && (!reducedMotion || userPlayingOverride);
  const selectorLabel = locale === "fr" ? "Extraits de l’application" : "Application clips";

  return (
    <div
      ref={wrapRef}
      className="hero-window-wrap"
      data-hero-clip={activeClip.id}
      data-hero-playing={shouldPlay ? "true" : "false"}
      data-hero-constrained={constrainedNetwork ? "true" : "false"}
    >
      <div className="hero-window-glow" aria-hidden="true" />
      <div className="hero-window-tilt">
        <figure className="hero-window">
          <img
            src={heroShot.src[locale]}
            alt={heroShot.alt[locale]}
            width={heroShot.width}
            height={heroShot.height}
            fetchPriority="high"
            className={showVideoLayer ? "hero-poster is-hidden" : "hero-poster"}
          />
          {!constrainedNetwork &&
            ([0, 1] as const).map((slot) => {
              const clipItem = HERO_CLIPS[slotClips[slot]];
              const isSlotActive = showVideoLayer && activeSlot === slot;
              return (
                <video
                  key={slot}
                  ref={(node) => {
                    videoRefs.current[slot] = node;
                  }}
                  className={isSlotActive ? "hero-video is-active" : "hero-video"}
                  data-hero-slot={slot}
                  data-hero-clip-id={clipItem.id}
                  muted
                  playsInline
                  preload="none"
                  width={clipItem.clip.width}
                  height={clipItem.clip.height}
                  aria-label={clipItem.clip.ariaLabel[locale]}
                  aria-hidden={!isSlotActive}
                  onCanPlay={() => handleCanPlay(slot)}
                  onPlaying={() => handleCanPlay(slot)}
                  onEnded={() => handleEnded(slot)}
                />
              );
            })}
        </figure>

        {!constrainedNetwork && (
          <div className="hero-clip-bar">
            <div className="hero-clip-caption" aria-live="polite">
              <span className="hero-clip-label">{activeClip.label[locale]}</span>
              {locale === "en" && <span className="hero-clip-locale">French UI</span>}
            </div>

            <div className="hero-clip-controls">
              <div className="hero-clip-indicators" role="group" aria-label={selectorLabel}>
                {HERO_CLIPS.map((item, idx) => {
                  const isCurrent = idx === activeClipIndex;
                  const fill = isCurrent && showVideoLayer ? progress : 0;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      className={isCurrent ? "hero-clip-dot is-active" : "hero-clip-dot"}
                      data-hero-indicator={item.id}
                      aria-label={item.label[locale]}
                      aria-pressed={isCurrent}
                      onClick={() => handleSelectClip(idx)}
                    >
                      <span
                        className="hero-clip-dot-fill"
                        style={{ transform: `scaleX(${fill.toFixed(4)})` }}
                      />
                    </button>
                  );
                })}
              </div>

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
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
