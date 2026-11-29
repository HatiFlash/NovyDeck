import React from "react";
import { Easing, interpolate, useCurrentFrame } from "remotion";
import { PALETTE } from "../copy";

interface KineticBadgeProps {
  label: string;
  startFrame: number;
  endFrame: number;
  accentColor?: string;
  position?: "bottom-left" | "top-left" | "bottom-center";
  size?: "md" | "lg";
}

export const KineticBadge: React.FC<KineticBadgeProps> = ({
  label,
  startFrame,
  endFrame,
  accentColor = PALETTE.accent,
  position = "bottom-left",
  size = "md",
}) => {
  const frame = useCurrentFrame();
  if (frame < startFrame || frame > endFrame) {
    return null;
  }

  const inDuration = Math.min(10, Math.floor((endFrame - startFrame) * 0.3));
  const outDuration = Math.min(8, Math.floor((endFrame - startFrame) * 0.25));

  const enterProgress = interpolate(
    frame,
    [startFrame, startFrame + inDuration],
    [0, 1],
    {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
      easing: Easing.out(Easing.cubic),
    }
  );

  const exitProgress = interpolate(
    frame,
    [endFrame - outDuration, endFrame],
    [1, 0],
    {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
      easing: Easing.in(Easing.cubic),
    }
  );

  const opacity = Math.min(enterProgress, exitProgress);
  const translateY = interpolate(enterProgress, [0, 1], [16, 0]) + interpolate(exitProgress, [0, 1], [-8, 0]);
  const scale = interpolate(enterProgress, [0, 1], [0.97, 1]);

  const posStyle: React.CSSProperties =
    position === "top-left"
      ? { top: 44, left: 48 }
      : position === "bottom-center"
        ? { bottom: 44, left: "50%", transform: `translateX(-50%) translateY(${translateY.toFixed(2)}px) scale(${scale.toFixed(4)})` }
        : { bottom: 44, left: 48 };

  const transform =
    position === "bottom-center"
      ? posStyle.transform
      : `translateY(${translateY.toFixed(2)}px) scale(${scale.toFixed(4)})`;

  const fontSize = size === "lg" ? 30 : 25;
  const padV = size === "lg" ? 15 : 12;
  const padH = size === "lg" ? 26 : 22;

  return (
    <div
      style={{
        position: "absolute",
        ...posStyle,
        transform,
        opacity,
        display: "inline-flex",
        alignItems: "center",
        gap: 14,
        padding: `${padV}px ${padH}px`,
        borderRadius: 12,
        background: "rgba(11, 15, 23, 0.86)",
        border: `1px solid ${PALETTE.borderStrong}`,
        boxShadow: "0 18px 44px rgba(0, 0, 0, 0.52), 0 0 0 1px rgba(52, 120, 246, 0.14) inset",
        backdropFilter: "blur(14px)",
        zIndex: 40,
        pointerEvents: "none",
      }}
    >
      <span
        style={{
          width: 10,
          height: 10,
          borderRadius: 999,
          background: accentColor,
          boxShadow: `0 0 14px ${accentColor}`,
          flexShrink: 0,
        }}
      />
      <span
        style={{
          fontFamily: "'InterDisplay', 'Inter', system-ui, -apple-system, sans-serif",
          fontWeight: 700,
          fontSize,
          lineHeight: 1.15,
          letterSpacing: "-0.02em",
          color: PALETTE.text,
          whiteSpace: "nowrap",
        }}
      >
        {label}
      </span>
    </div>
  );
};
