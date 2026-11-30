import test from "node:test";
import assert from "node:assert/strict";
import {
  isConstrainedConnection,
  shouldPlayClip,
  shouldPlayHeroClip,
} from "../src/components/clipPlayback.ts";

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

test("isConstrainedConnection detects Save-Data and slow 2g/3g connections", () => {
  assert.equal(isConstrainedConnection(null), false);
  assert.equal(isConstrainedConnection({ saveData: false, effectiveType: "4g" }), false);
  assert.equal(isConstrainedConnection({ saveData: true, effectiveType: "4g" }), true);
  assert.equal(isConstrainedConnection({ saveData: false, effectiveType: "3g" }), true);
  assert.equal(isConstrainedConnection({ saveData: false, effectiveType: "2g" }), true);
  assert.equal(isConstrainedConnection({ saveData: false, effectiveType: "slow-2g" }), true);
});

test("shouldPlayHeroClip plays automatically under prefers-reduced-motion unless paused by user", () => {
  assert.equal(
    shouldPlayHeroClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: true,
      userPaused: false,
      userPlayingOverride: false,
      constrainedNetwork: false,
    }),
    true
  );
  assert.equal(
    shouldPlayHeroClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: true,
      userPaused: true,
      userPlayingOverride: false,
      constrainedNetwork: false,
    }),
    false
  );
});

test("shouldPlayHeroClip disables autoplay on constrained network until user plays explicitly", () => {
  assert.equal(
    shouldPlayHeroClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: false,
      userPaused: false,
      userPlayingOverride: false,
      constrainedNetwork: true,
    }),
    false
  );
  assert.equal(
    shouldPlayHeroClip({
      isActive: true,
      isVisible: true,
      isDocumentHidden: false,
      reducedMotion: false,
      userPaused: false,
      userPlayingOverride: true,
      constrainedNetwork: true,
    }),
    true
  );
  // Still pauses when off-screen or tab hidden even with user override
  assert.equal(
    shouldPlayHeroClip({
      isActive: true,
      isVisible: false,
      isDocumentHidden: false,
      reducedMotion: false,
      userPaused: false,
      userPlayingOverride: true,
      constrainedNetwork: true,
    }),
    false
  );
});
