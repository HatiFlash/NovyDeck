export interface ClipPlaybackState {
  isActive: boolean;
  isVisible: boolean;
  isDocumentHidden: boolean;
  reducedMotion: boolean;
  userPaused: boolean;
  userPlayingOverride: boolean;
}

export interface NetworkConnectionLike {
  saveData?: boolean;
  effectiveType?: string;
}

const SLOW_EFFECTIVE_TYPES = new Set(["slow-2g", "2g", "3g"]);

/**
 * Returns true when the browser signals Save-Data or a slow cellular connection (2g/3g).
 */
export function isConstrainedConnection(connection?: NetworkConnectionLike | null): boolean {
  if (!connection) return false;
  if (connection.saveData === true) return true;
  if (typeof connection.effectiveType === "string" && SLOW_EFFECTIVE_TYPES.has(connection.effectiveType)) {
    return true;
  }
  return false;
}

/**
 * Determines whether a showcase clip video should be playing.
 * Plays only when the view is active, visible in the viewport, and the tab is visible.
 * Under prefers-reduced-motion: reduce, stays paused on the poster until explicitly played.
 */
export function shouldPlayClip(state: ClipPlaybackState): boolean {
  if (!state.isActive || !state.isVisible || state.isDocumentHidden) {
    return false;
  }
  if (state.reducedMotion) {
    return state.userPlayingOverride;
  }
  return !state.userPaused;
}

export interface HeroPlaybackState extends ClipPlaybackState {
  constrainedNetwork: boolean;
}

/**
 * Determines whether the hero reel should play.
 * Plays automatically even under prefers-reduced-motion: reduce (muted looping video,
 * not UI chrome motion); only UI perspective/scroll tilt are disabled under reduced-motion.
 * On Save-Data or slow (2g/3g) connections, disables autoplay until the user explicitly plays.
 */
export function shouldPlayHeroClip(state: HeroPlaybackState): boolean {
  if (!state.isActive || !state.isVisible || state.isDocumentHidden) {
    return false;
  }
  if (state.constrainedNetwork) {
    return state.userPlayingOverride;
  }
  return !state.userPaused;
}
