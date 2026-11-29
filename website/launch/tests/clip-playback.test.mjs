import test from "node:test";
import assert from "node:assert/strict";
import { shouldPlayClip } from "../src/components/clipPlayback.ts";

test("plays when active, visible, tab visible, normal motion, not paused", () => {
  assert.equal(
    shouldPlayClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: false,
      userPaused: false,
      userPlayingOverride: false,
    }),
    true
  );
});

test("pauses when view is inactive, off-screen, or tab is hidden", () => {
  const base = {
    isActive: true,
    isVisible: true,
    isDocumentHidden: false,
    reducedMotion: false,
    userPaused: false,
    userPlayingOverride: false,
  };
  assert.equal(shouldPlayClip({ ...base, isActive: false }), false);
  assert.equal(shouldPlayClip({ ...base, isVisible: false }), false);
  assert.equal(shouldPlayClip({ ...base, isDocumentHidden: true }), false);
});

test("respects user pause under normal motion", () => {
  assert.equal(
    shouldPlayClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: false,
      userPaused: true,
      userPlayingOverride: false,
    }),
    false
  );
});

test("under prefers-reduced-motion, stays paused on poster until user explicitly plays", () => {
  assert.equal(
    shouldPlayClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: true,
      userPaused: false,
      userPlayingOverride: false,
    }),
    false
  );
  assert.equal(
    shouldPlayClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: true,
      userPaused: false,
      userPlayingOverride: true,
    }),
    true
  );
  // Even with user override, pauses when tab hidden or off-screen
  assert.equal(
    shouldPlayClip({
      isActive: true,
      isVisible: false,
      isDocumentHidden: false,
      reducedMotion: true,
      userPaused: false,
      userPlayingOverride: true,
    }),
    false
  );
});
