export interface ClipPlaybackState {
  isActive: boolean;
  isVisible: boolean;
  isDocumentHidden: boolean;
  reducedMotion: boolean;
  userPaused: boolean;
  userPlayingOverride: boolean;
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
