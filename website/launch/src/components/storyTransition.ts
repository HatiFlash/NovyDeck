import type { StoryStepIndex } from "./DeckScene";

export const STORY_STEP_COUNT = 4;
// Crossfade spans 40% of a step height, centered on the midpoint between two steps.
export const STORY_TRANSITION_START = 0.3;
export const STORY_TRANSITION_END = 0.7;

export interface StoryLayerState {
  stepIndex: StoryStepIndex;
  opacity: number;
  scale: number;
  translateY: number;
  zIndex: number;
  isPrimary: boolean;
}

export function clamp01(value: number): number {
  if (value <= 0) return 0;
  if (value >= 1) return 1;
  return value;
}

export function smoothstep(t: number): number {
  const x = clamp01(t);
  return x * x * (3 - 2 * x);
}

/**
 * Computes continuous scroll progress in [0, stepCenters.length - 1]
 * from the viewport focus line (focusY) and each step's vertical center.
 */
export function computeStoryProgress(stepCenters: readonly number[], focusY: number): number {
  const count = stepCenters.length;
  if (count <= 1) return 0;
  if (focusY <= stepCenters[0]) return 0;
  if (focusY >= stepCenters[count - 1]) return count - 1;

  for (let i = 0; i < count - 1; i++) {
    const a = stepCenters[i];
    const b = stepCenters[i + 1];
    if (focusY <= b) {
      const span = b - a;
      if (span <= 0) return i;
      return i + clamp01((focusY - a) / span);
    }
  }
  return count - 1;
}

/**
 * Maps continuous scroll progress in [0, 3] to the 1 or 2 visible story layers.
 * - Steps 0 -> 1: 3D deck recedes (scale 1 -> 0.9, opacity 1 -> 0) while the app window
 *   arrives (scale 1.04 -> 1, opacity 0 -> 1, translateY 24 -> 0 px) in a true crossfade.
 * - Steps 1 -> 2 -> 3: continuous scroll-driven crossfade between app media.
 * - Reverse scrolling is strictly symmetric.
 */
export function computeStoryLayers(progress: number): StoryLayerState[] {
  const clamped = Math.max(0, Math.min(STORY_STEP_COUNT - 1, progress));
  const baseIdx = Math.min(STORY_STEP_COUNT - 2, Math.floor(clamped)) as StoryStepIndex;
  const nextIdx = (baseIdx + 1) as StoryStepIndex;
  const frac = clamped - baseIdx;

  if (frac <= STORY_TRANSITION_START) {
    return [
      {
        stepIndex: baseIdx,
        opacity: 1,
        scale: 1,
        translateY: 0,
        zIndex: 2,
        isPrimary: true,
      },
    ];
  }

  if (frac >= STORY_TRANSITION_END) {
    return [
      {
        stepIndex: nextIdx,
        opacity: 1,
        scale: 1,
        translateY: 0,
        zIndex: 2,
        isPrimary: true,
      },
    ];
  }

  const u = (frac - STORY_TRANSITION_START) / (STORY_TRANSITION_END - STORY_TRANSITION_START);
  const eased = smoothstep(u);

  const outOpacity = 1 - eased;
  const inOpacity = eased;

  const outScale = baseIdx === 0 ? 1 - 0.1 * eased : 1 - 0.03 * eased;
  const outTranslateY = baseIdx === 0 ? 0 : -12 * eased;

  const inScale = 1.04 - 0.04 * eased;
  const inTranslateY = 24 * (1 - eased);

  return [
    {
      stepIndex: baseIdx,
      opacity: outOpacity,
      scale: outScale,
      translateY: outTranslateY,
      zIndex: eased < 0.5 ? 2 : 1,
      isPrimary: eased < 0.5,
    },
    {
      stepIndex: nextIdx,
      opacity: inOpacity,
      scale: inScale,
      translateY: inTranslateY,
      zIndex: eased >= 0.5 ? 2 : 1,
      isPrimary: eased >= 0.5,
    },
  ];
}
