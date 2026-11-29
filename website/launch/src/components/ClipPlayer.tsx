"use client";

import { useEffect, useRef, useState } from "react";
import { Pause, Play } from "lucide-react";
import type { ShotClip } from "./shots";
import { shouldPlayClip } from "./clipPlayback";

interface ClipPlayerProps {
  clip: ShotClip;
  alt: string;
  isActive: boolean;
  playLabel: string;
  pauseLabel: string;
  className?: string;
}

export default function ClipPlayer({
  clip,
  alt,
  isActive,
  playLabel,
  pauseLabel,
  className,
}: ClipPlayerProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const [isVisible, setIsVisible] = useState(false);
  const [isDocumentHidden, setIsDocumentHidden] = useState(false);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [userPaused, setUserPaused] = useState(false);
  const [userPlayingOverride, setUserPlayingOverride] = useState(false);

  useEffect(() => {
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    const syncMotion = () => setReducedMotion(mq.matches);
    syncMotion();
    mq.addEventListener("change", syncMotion);

    const syncVisibility = () => setIsDocumentHidden(document.hidden);
    syncVisibility();
    document.addEventListener("visibilitychange", syncVisibility);

    const el = containerRef.current;
    let observer: IntersectionObserver | null = null;
    if (el && typeof IntersectionObserver !== "undefined") {
      observer = new IntersectionObserver(
        (entries) => {
          const entry = entries[0];
          setIsVisible(Boolean(entry && entry.isIntersecting && entry.intersectionRatio >= 0.25));
        },
        { threshold: [0, 0.25] }
      );
      observer.observe(el);
    }

    return () => {
      mq.removeEventListener("change", syncMotion);
      document.removeEventListener("visibilitychange", syncVisibility);
      observer?.disconnect();
    };
  }, []);

  const shouldPlay = shouldPlayClip({
    isActive,
    isVisible,
    isDocumentHidden,
    reducedMotion,
    userPaused,
    userPlayingOverride,
  });

  useEffect(() => {
    const video = videoRef.current;
    if (!video) return;
    if (shouldPlay) {
      const promise = video.play();
      if (promise && typeof promise.catch === "function") {
        promise.catch(() => {});
      }
    } else {
      video.pause();
    }
  }, [shouldPlay]);

  useEffect(() => {
    const video = videoRef.current;
    return () => {
      video?.pause();
    };
  }, []);

  const handleToggle = () => {
    if (reducedMotion) {
      setUserPlayingOverride((prev) => !prev);
    } else {
      setUserPaused((prev) => !prev);
    }
  };

  return (
    <div ref={containerRef} className={className ? `app-clip-wrap ${className}` : "app-clip-wrap"}>
      <video
        ref={videoRef}
        muted
        loop
        playsInline
        preload="none"
        poster={clip.poster}
        width={clip.width}
        height={clip.height}
        aria-label={alt}
      >
        {clip.webm && <source src={clip.webm} type="video/webm" />}
        {clip.mp4 && <source src={clip.mp4} type="video/mp4" />}
      </video>
      <button
        type="button"
        className="app-clip-toggle"
        onClick={handleToggle}
        aria-label={shouldPlay ? pauseLabel : playLabel}
        aria-pressed={shouldPlay}
      >
        {shouldPlay ? <Pause size={14} aria-hidden="true" /> : <Play size={14} aria-hidden="true" />}
        <span>{shouldPlay ? pauseLabel : playLabel}</span>
      </button>
    </div>
  );
}
