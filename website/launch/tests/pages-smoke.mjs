import { chromium } from "playwright";

const target = process.argv[2] || "http://127.0.0.1:8769/NovyDeck/";
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const results = [];
let failed = false;

const EXPECTED_VIEWS = [
  { id: "keys", fr: "v0195-main-fr.webp", en: "v0195-main-en.webp" },
  { id: "workshop", fr: "v0195-workshop-fr.webp", en: "v0195-workshop-en.webp", clip: "v0195-workshop-fr" },
  { id: "onoff", fr: "v0195-onoff-fr.webp", en: "v0195-onoff-en.webp", clip: "v0195-onoff-fr" },
  { id: "plugins", fr: "v0195-store-fr.webp", en: "v0195-store-en.webp" },
  { id: "plugin-macros", fr: "workshop-plugins-fr.webp", en: "workshop-plugins-en.webp" },
  { id: "assistant", fr: "v0195-assistant-fr.webp", en: "v0195-assistant-en.webp" },
  { id: "appearance", fr: "v0195-main-light-fr.webp", en: "v0195-main-light-en.webp" },
  { id: "media", fr: "novydeck-media-crop.webp", en: "novydeck-media-crop.webp" },
];

async function checkActiveMedia(page, view, locale, label, problems) {
  if (view.clip) {
    const video = page.locator("#app [role='tabpanel'] video").last();
    await video.waitFor({ timeout: 5_000 });
    const meta = await video.evaluate((node) => {
      if (!(node instanceof HTMLVideoElement)) return null;
      const sources = Array.from(node.querySelectorAll("source")).map((s) => ({
        src: s.getAttribute("src") || "",
        type: s.getAttribute("type") || "",
      }));
      return {
        poster: node.getAttribute("poster") || "",
        preload: node.getAttribute("preload") || "",
        muted: node.muted,
        loop: node.loop,
        playsInline: node.hasAttribute("playsinline"),
        ariaLabel: node.getAttribute("aria-label") || "",
        objectFit: getComputedStyle(node).objectFit,
        sources,
      };
    });
    if (!meta) {
      problems.push(`${label} missing HTMLVideoElement`);
      return;
    }
    if (!meta.poster.includes(`${view.clip}.webp`)) {
      problems.push(`unexpected clip poster for ${label}: ${meta.poster}`);
    }
    if (meta.preload !== "none") {
      problems.push(`${label} preload should be none, got ${meta.preload}`);
    }
    if (!meta.muted || !meta.loop || !meta.playsInline) {
      problems.push(`${label} missing muted/loop/playsinline`);
    }
    if (!meta.ariaLabel.trim()) {
      problems.push(`${label} missing video aria-label`);
    }
    if (meta.objectFit !== "contain") {
      problems.push(`${label} video object-fit should be contain, got ${meta.objectFit}`);
    }
    if (
      meta.sources.length < 2 ||
      meta.sources[0].type !== "video/webm" ||
      meta.sources[1].type !== "video/mp4" ||
      !meta.sources[0].src.includes(`${view.clip}.webm`) ||
      !meta.sources[1].src.includes(`${view.clip}.mp4`)
    ) {
      problems.push(`${label} unexpected video sources: ${JSON.stringify(meta.sources)}`);
    }
    if ((await page.locator("#app [role='tabpanel'] .app-clip-toggle").count()) === 0) {
      problems.push(`${label} missing clip play/pause toggle`);
    }
    if (locale === "en") {
      const provenance = (await page.locator(".app-provenance").textContent()) || "";
      if (!provenance.includes("Interface shown in French.")) {
        problems.push(`${label} missing EN French-UI note: ${provenance}`);
      }
    }
    return;
  }
  const expectedFile = view[locale];
  const img = page.locator("#app [role='tabpanel'] .app-shot-button img").last();
  await img.waitFor({ timeout: 5_000 });
  const src = await img.getAttribute("src");
  if (!src || !src.includes(expectedFile)) {
    problems.push(`unexpected shot for ${label}: ${src} (expected ${expectedFile})`);
  }
  const ok = await img.evaluate((node) => {
    if (!(node instanceof HTMLImageElement)) return false;
    return node.decode().then(() => node.naturalWidth > 0 && getComputedStyle(node).objectFit === "contain");
  });
  if (!ok) problems.push(`${label} image decode/fit failed`);
}

for (const width of [320, 390, 768, 1024, 1440]) {
  const page = await browser.newPage({ viewport: { width, height: 900 } });
  const problems = [];
  page.on("pageerror", (error) => problems.push(`JS ${error.message}`));
  page.on("response", (response) => {
    if (response.status() >= 400 && !response.url().startsWith("https://api.github.com/")) {
      problems.push(`HTTP ${response.status()} ${response.url()}`);
    }
  });

  try {
    const response = await page.goto(target, { waitUntil: "networkidle", timeout: 45_000 });
    if (response?.status() !== 200) problems.push(`Document HTTP ${response?.status()}`);
    await page.locator("h1").waitFor();

    // GitHub stars buttons in nav and hero
    const navStarsCount = await page.locator(".github-stars-nav").count();
    const heroStarsCount = await page.locator(".github-stars-hero").count();
    if (navStarsCount !== 1 || heroStarsCount !== 1) {
      problems.push(`expected 1 nav and 1 hero GitHubStars button, got nav=${navStarsCount}, hero=${heroStarsCount}`);
    }

    // Centered hero, badges, and large app window
    const heroAlign = await page.locator(".hero-inner").evaluate((el) => getComputedStyle(el).textAlign);
    if (heroAlign !== "center") {
      problems.push(`hero-inner text-align expected center, got ${heroAlign}`);
    }
    const badgeCount = await page.locator(".hero-badge").count();
    if (badgeCount !== 4) {
      problems.push(`expected 4 hero badges, got ${badgeCount}`);
    }
    const heroImgOk = await page.locator(".hero-window img").evaluate((node) => {
      if (!(node instanceof HTMLImageElement)) return false;
      return node.decode().then(() => node.naturalWidth > 0 && node.getAttribute("src")?.includes("poster-fr.webp"));
    });
    if (!heroImgOk) problems.push("hero window image FR decode/src failed");

    // No visible caption under 3D deck
    if (await page.locator(".stage-caption").count()) {
      problems.push("visible stage-caption should be removed");
    }

    for (const section of ["top", "story", "new", "features", "app", "compatibility", "faq", "download"]) {
      await page.locator(`#${section}`).scrollIntoViewIfNeeded();
      if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)) {
        problems.push(`overflow at #${section}`);
      }
    }

    // Story section: 4 steps + stage media switches per step (step 1 = 3D canvas, steps 2-4 = v0195 clip/captures)
    const storyStepsCount = await page.locator(".story-step").count();
    if (storyStepsCount !== 4) {
      problems.push(`expected 4 story steps, got ${storyStepsCount}`);
    }
    const seenSteps = new Set();
    for (let idx = 0; idx < 4; idx++) {
      const stepEl = page.locator(`.story-step[data-step-index='${idx}']`);
      await stepEl.scrollIntoViewIfNeeded();
      if (width < 900) {
        await stepEl.click();
        await page.waitForTimeout(120);
      } else {
        // Center step near 45% of viewport to trigger scroll observer
        await stepEl.evaluate((el) => {
          const rect = el.getBoundingClientRect();
          window.scrollTo({ top: window.scrollY + rect.top + rect.height * 0.5 - window.innerHeight * 0.45, behavior: "instant" });
        });
        await page.waitForTimeout(200);
      }
      const activeStep = await page.locator("#story").getAttribute("data-story-step");
      if (activeStep) seenSteps.add(activeStep);

      if (width >= 900) {
        const visibleMediaCount = await page.locator("#story .story-stage [data-story-media]").count();
        if (visibleMediaCount !== 1) {
          problems.push(`story step ${idx}: expected 1 media source in stage, got ${visibleMediaCount}`);
        }
        const canvasCount = await page.locator("#story canvas").count();
        const videoCount = await page.locator("#story video").count();
        if (idx === 0) {
          await page.locator("#story .stage-deck canvas").waitFor({ timeout: 15_000 });
          if (videoCount !== 0) problems.push(`story step 0 should not mount video, got ${videoCount}`);
        } else if (idx === 1) {
          if (canvasCount !== 0) problems.push(`story step 1 should unmount WebGL canvas, got ${canvasCount}`);
          const vid = page.locator("#story [data-story-media='onoff'] video");
          await vid.waitFor({ timeout: 5_000 });
          const poster = (await vid.getAttribute("poster")) || "";
          const preload = (await vid.getAttribute("preload")) || "";
          if (!poster.includes("v0195-onoff-fr.webp") || preload !== "none") {
            problems.push(`story step 1 unexpected video attrs: poster=${poster}, preload=${preload}`);
          }
        } else if (idx === 2) {
          if (canvasCount !== 0) problems.push(`story step 2 should unmount WebGL canvas, got ${canvasCount}`);
          const vid = page.locator("#story [data-story-media='profiles'] video");
          await vid.waitFor({ timeout: 5_000 });
          const poster = (await vid.getAttribute("poster")) || "";
          const preload = (await vid.getAttribute("preload")) || "";
          if (!poster.includes("v0195-profiles-fr.webp") || preload !== "none") {
            problems.push(`story step 2 unexpected video attrs: poster=${poster}, preload=${preload}`);
          }
        } else if (idx === 3) {
          if (canvasCount !== 0) problems.push(`story step 3 should unmount WebGL canvas, got ${canvasCount}`);
          if (videoCount !== 0) problems.push(`story step 3 should not have active video, got ${videoCount}`);
          const baseSrc = (await page.locator("#story [data-story-media='theme'] img.story-theme-base").getAttribute("src")) || "";
          const lightSrc = (await page.locator("#story [data-story-media='theme'] img.story-theme-light").getAttribute("src")) || "";
          if (!baseSrc.includes("v0195-main-fr.webp") || !lightSrc.includes("v0195-main-light-fr.webp")) {
            problems.push(`story step 3 unexpected theme imgs: ${baseSrc}, ${lightSrc}`);
          }
        }
      } else {
        if (await page.locator("#story canvas").count()) {
          problems.push(`story mobile step ${idx}: WebGL canvas should not mount`);
        }
        if (idx !== 1 && idx !== 2) {
          const allPaused = await page.locator("#story video").evaluateAll((nodes) =>
            nodes.every((v) => v instanceof HTMLVideoElement && v.paused)
          );
          if (!allPaused) {
            problems.push(`story mobile step ${idx}: video should be paused outside steps 2 and 3`);
          }
        }
      }
    }
    if (seenSteps.size < 4) {
      problems.push(`story deck did not cycle all 4 steps, saw: ${[...seenSteps].join(",")}`);
    }

    // Features 8-card grid -> opens corresponding carousel view
    const featureCount = await page.locator(".feature-card").count();
    if (featureCount !== EXPECTED_VIEWS.length) {
      problems.push(`expected ${EXPECTED_VIEWS.length} feature cards, got ${featureCount}`);
    }
    await page.locator(".feature-card[data-feature-id='plugins']").scrollIntoViewIfNeeded();
    await page.locator(".feature-card[data-feature-id='plugins']").click();
    if ((await page.locator("#tab-plugins").getAttribute("aria-selected")) !== "true") {
      problems.push("clicking feature card 'plugins' did not select #tab-plugins");
    }
    // Reset back to first view before step-by-step check
    await page.locator("#tab-keys").click();

    if (width === 320 || width === 390) {
      await page.locator("#compatibility").scrollIntoViewIfNeeded();
      const tableBox = await page.locator(".table-wrap").evaluate((el) => ({
        scrollWidth: el.scrollWidth,
        clientWidth: el.clientWidth,
      }));
      if (tableBox.scrollWidth > tableBox.clientWidth) {
        problems.push(
          `compat table overflow FR (${tableBox.scrollWidth} > ${tableBox.clientWidth})`
        );
      }
    }

    // Step-by-step showcase in FR: Next through all 8 views, check height stability & images
    await page.locator("#app").scrollIntoViewIfNeeded();
    const tabCount = await page.locator("#app [role='tab']").count();
    if (tabCount !== EXPECTED_VIEWS.length) {
      problems.push(`expected ${EXPECTED_VIEWS.length} tabs, got ${tabCount}`);
    }

    const nextBtn = page.getByRole("button", { name: "Suivant" });
    const prevBtn = page.getByRole("button", { name: "Précédent" });
    const frHeights = [];

    for (let i = 0; i < EXPECTED_VIEWS.length; i++) {
      const view = EXPECTED_VIEWS[i];
      const counterText = (await page.locator(".app-step-counter").textContent())?.trim();
      const expectedCounter = `${i + 1} / ${EXPECTED_VIEWS.length}`;
      if (counterText !== expectedCounter) {
        problems.push(`FR Next counter mismatch: got '${counterText}', expected '${expectedCounter}'`);
      }
      await checkActiveMedia(page, view, "fr", `FR-next-${view.id}`, problems);
      const box = await page.locator(".app-panel").boundingBox();
      if (box) frHeights.push(box.height);
      await nextBtn.click();
    }

    // Should have wrapped back to 1 / 8
    const wrappedCounter = (await page.locator(".app-step-counter").textContent())?.trim();
    if (wrappedCounter !== `1 / ${EXPECTED_VIEWS.length}`) {
      problems.push(`FR wrap-around counter mismatch: got '${wrappedCounter}'`);
    }

    const frHeightDiff = Math.max(...frHeights) - Math.min(...frHeights);
    if (frHeightDiff > 8) {
      problems.push(`FR panel height jump ${frHeightDiff.toFixed(1)}px (> 8px)`);
    }

    // Step backwards with Précédent
    for (let i = EXPECTED_VIEWS.length - 1; i >= 0; i--) {
      await prevBtn.click();
      const view = EXPECTED_VIEWS[i];
      const counterText = (await page.locator(".app-step-counter").textContent())?.trim();
      if (counterText !== `${i + 1} / ${EXPECTED_VIEWS.length}`) {
        problems.push(`FR Prev counter mismatch at ${view.id}: got '${counterText}'`);
      }
    }

    // Keyboard navigation on tabs
    await page.locator("#tab-keys").focus();
    await page.keyboard.press("ArrowRight");
    if ((await page.locator("#tab-workshop").getAttribute("aria-selected")) !== "true") {
      problems.push("Keyboard ArrowRight did not select workshop");
    }
    await page.keyboard.press("ArrowLeft");
    if ((await page.locator("#tab-keys").getAttribute("aria-selected")) !== "true") {
      problems.push("Keyboard ArrowLeft did not return to keys");
    }

    // Lightbox open & close
    await page.locator(".app-shot-button").click();
    await page.locator("[role='dialog']").waitFor({ timeout: 5_000 });
    await page.keyboard.press("Escape");
    if (await page.locator("[role='dialog']").count()) problems.push("lightbox did not close on Escape");

    // FAQ native details
    const firstSummary = page.locator("#faq summary").first();
    await firstSummary.scrollIntoViewIfNeeded();
    await firstSummary.click();
    if ((await page.locator("#faq details").first().getAttribute("open")) === null) {
      problems.push("FAQ details did not open");
    }

    // WebGL check + accessible label
    if (width < 900) {
      if (await page.locator("canvas").count()) problems.push("WebGL on mobile/tablet");
      const staticLabel = await page.locator(".static-deck").getAttribute("aria-label");
      if (staticLabel !== "Illustration 3D du FIFINE D6") {
        problems.push(`unexpected static deck aria-label FR: ${staticLabel}`);
      }
    } else {
      const step0 = page.locator(".story-step[data-step-index='0']");
      await step0.scrollIntoViewIfNeeded();
      await step0.click();
      await page.locator(".stage-deck canvas").waitFor({ timeout: 15_000 });
      const deckLabel = await page.locator(".stage-deck [role='img']").first().getAttribute("aria-label");
      if (deckLabel !== "Illustration 3D du FIFINE D6") {
        problems.push(`unexpected 3D deck aria-label FR: ${deckLabel}`);
      }
    }

    // Switch FR -> EN and verify localized content + hero EN shot + all 8 shots + height stability
    await page.getByRole("button", { name: /Passer en anglais/ }).click();
    if ((await page.locator("html").getAttribute("lang")) !== "en") problems.push("EN switch failed");

    const heroEnSrc = await page.locator(".hero-window img").getAttribute("src");
    if (!heroEnSrc || !heroEnSrc.includes("poster-en.webp")) {
      problems.push(`hero window image EN mismatch: ${heroEnSrc}`);
    }

    // EN story step 2 & step 3 French-UI notes
    for (const [stepIdx, mediaName] of [[1, "onoff"], [2, "profiles"]]) {
      const stepEl = page.locator(`.story-step[data-step-index='${stepIdx}']`);
      await stepEl.scrollIntoViewIfNeeded();
      if (width < 900) {
        await stepEl.click();
      } else {
        await stepEl.evaluate((el) => {
          const rect = el.getBoundingClientRect();
          window.scrollTo({ top: window.scrollY + rect.top + rect.height * 0.5 - window.innerHeight * 0.45, behavior: "instant" });
        });
      }
      await page.waitForTimeout(180);
      const storyEnNote = (await page.locator(`#story [data-story-media='${mediaName}'] .story-media-note`).first().textContent()) || "";
      if (!storyEnNote.includes("Interface shown in French.")) {
        problems.push(`story EN step ${stepIdx + 1} missing French-UI note: ${storyEnNote}`);
      }
    }

    await page.locator("#app").scrollIntoViewIfNeeded();
    const enNextBtn = page.getByRole("button", { name: "Next" });
    const enHeights = [];
    for (let i = 0; i < EXPECTED_VIEWS.length; i++) {
      const view = EXPECTED_VIEWS[i];
      await checkActiveMedia(page, view, "en", `EN-next-${view.id}`, problems);
      const box = await page.locator(".app-panel").boundingBox();
      if (box) enHeights.push(box.height);
      await enNextBtn.click();
    }
    const enHeightDiff = Math.max(...enHeights) - Math.min(...enHeights);
    if (enHeightDiff > 8) {
      problems.push(`EN panel height jump ${enHeightDiff.toFixed(1)}px (> 8px)`);
    }

    // CTA check
    const latestCount = await page.locator("a[href='https://github.com/HatiFlash/NovyDeck/releases/latest']").count();
    if (latestCount < 3) problems.push(`releases/latest links missing (${latestCount})`);
    if (await page.locator("a[href*='/releases/download/']").count()) {
      problems.push("direct asset link present before the 0.23.4 release exists");
    }

    // 0.23.4 showcase media resolve under the base path in both languages
    for (const locale of ["en", "fr"]) {
      if (locale === "fr") await page.locator(".language").first().click();
      for (const id of ["styles", "animated", "drop", "weather"]) {
        await page.locator(`#release-tab-${id}`).click();
        await page.locator(".release-media").scrollIntoViewIfNeeded();
        const broken = await page.locator("#release-panel img").evaluateAll(async (nodes) => {
          const checks = await Promise.all(
            nodes.map((node) => {
              node.loading = "eager";
              return node.decode().then(() => null, () => node.getAttribute("src"));
            })
          );
          return checks.filter(Boolean);
        });
        if (broken.length) problems.push(`release ${locale}/${id} broken images: ${broken.join(", ")}`);
        if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)) {
          problems.push(`release ${locale}/${id} overflow`);
        }
      }
    }

    const height = await page.evaluate(() => document.documentElement.scrollHeight);
    results.push({ width, height, frHeightDiff: Number(frHeightDiff.toFixed(1)), enHeightDiff: Number(enHeightDiff.toFixed(1)), problems });
  } catch (error) {
    problems.push(`Test ${error.message}`);
    results.push({ width, problems });
  }
  failed ||= problems.length > 0;
  await page.close();
}

// Dedicated clip lifecycle checks: lazy load, active playback, pause on switch, reduced-motion
{
  const clipProblems = [];
  const videoRequests = [];
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  page.on("request", (req) => {
    if (/\.(webm|mp4)(\?|$)/i.test(req.url())) videoRequests.push(req.url());
  });
  page.on("pageerror", (error) => clipProblems.push(`JS ${error.message}`));
  try {
    await page.goto(target, { waitUntil: "networkidle", timeout: 45_000 });
    await page.locator("#app").scrollIntoViewIfNeeded();
    await page.waitForTimeout(400);

    // Hero video pauses when scrolled down to #app; tabpanel has no video on initial keys view
    const heroPausedOffscreen = await page.locator(".hero-video").evaluateAll((nodes) =>
      nodes.every((v) => v instanceof HTMLVideoElement && v.paused)
    );
    if (!heroPausedOffscreen) {
      clipProblems.push("hero video did not pause when scrolled off-screen to #app");
    }
    if (videoRequests.some((url) => url.includes("v0195-onoff-fr"))) {
      clipProblems.push(`onoff clip preloaded before clip view: ${videoRequests.join(", ")}`);
    }
    if ((await page.locator("#app [role='tabpanel'] video").count()) !== 0) {
      clipProblems.push("video element present on non-clip initial view");
    }

    for (const clipView of ["workshop", "onoff"]) {
      await page.locator(`#tab-${clipView}`).click();
      const video = page.locator("#app [role='tabpanel'] video").last();
      await video.waitFor({ timeout: 5_000 });
      await video.scrollIntoViewIfNeeded();
      await page.locator("#app [role='tabpanel'] .app-clip-toggle").focus();
      await page.keyboard.press("ArrowRight");
      if ((await page.locator(`#tab-${clipView}`).getAttribute("aria-selected")) !== "true") {
        clipProblems.push(`${clipView} keyboard arrow on clip control changed the view`);
      }

      // Wait for playback to start and advance currentTime
      const t1 = await video.evaluate((v) => {
        window.__lastNovyVideo = v;
        return v.currentTime;
      });
      await page.waitForFunction(
        (start) => {
          const v = window.__lastNovyVideo;
          return Boolean(v && !v.paused && v.readyState >= 2 && v.currentTime > start + 0.15);
        },
        t1,
        { timeout: 8_000 }
      );
      const playingState = await page.evaluate(() => ({
        paused: window.__lastNovyVideo?.paused,
        currentTime: window.__lastNovyVideo?.currentTime,
        readyState: window.__lastNovyVideo?.readyState,
      }));
      if (playingState.paused || !(playingState.currentTime > t1)) {
        clipProblems.push(`${clipView} did not play: ${JSON.stringify(playingState)}`);
      }

      // Switch to another view and verify previous video is paused
      await page.locator("#tab-keys").click();
      await page.waitForTimeout(200);
      const pausedAfterSwitch = await page.evaluate(() => Boolean(window.__lastNovyVideo?.paused));
      if (!pausedAfterSwitch) {
        clipProblems.push(`${clipView} video not paused after switching to another view`);
      }
    }
  } catch (error) {
    clipProblems.push(`Clip playback check failed: ${error.message}`);
  }
  results.push({ check: "clip-playback", videoRequestCount: videoRequests.length, problems: clipProblems });
  failed ||= clipProblems.length > 0;
  await page.close();
}

{
  const reducedProblems = [];
  const videoRequests = [];
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.emulateMedia({ reducedMotion: "reduce" });
  page.on("request", (req) => {
    if (/assets\/clips\/.*\.(webm|mp4)(\?|$)/i.test(req.url())) videoRequests.push(req.url());
  });
  page.on("pageerror", (error) => reducedProblems.push(`JS ${error.message}`));
  try {
    await page.goto(target, { waitUntil: "networkidle", timeout: 45_000 });
    const storyStagePos = await page.locator(".story-stage").evaluate((el) => getComputedStyle(el).position);
    if (storyStagePos !== "static") {
      reducedProblems.push(`reduced-motion story-stage expected static, got ${storyStagePos}`);
    }
    await page.locator("#app").scrollIntoViewIfNeeded();
    for (const clipView of ["workshop", "onoff"]) {
      await page.locator(`#tab-${clipView}`).click();
      const video = page.locator("#app [role='tabpanel'] video").last();
      await video.waitFor({ timeout: 5_000 });
      await page.waitForTimeout(800);
      const state = await video.evaluate((v) => ({
        paused: v.paused,
        currentTime: v.currentTime,
        readyState: v.readyState,
        networkState: v.networkState,
        poster: v.getAttribute("poster") || "",
        rect: v.getBoundingClientRect(),
      }));
      if (!state.paused || state.currentTime !== 0) {
        reducedProblems.push(`reduced-motion ${clipView} autoplayed: ${JSON.stringify(state)}`);
      }
      if (state.readyState > 0) {
        reducedProblems.push(`reduced-motion ${clipView} loaded video data (readyState=${state.readyState})`);
      }
      if (!state.poster || state.rect.width < 100 || state.rect.height < 100) {
        reducedProblems.push(`reduced-motion ${clipView} poster not visible: ${JSON.stringify(state)}`);
      }
    }
    if (videoRequests.length > 0) {
      reducedProblems.push(`reduced-motion fetched video files: ${videoRequests.join(", ")}`);
    }
  } catch (error) {
    reducedProblems.push(`Reduced-motion clip check failed: ${error.message}`);
  }
  results.push({ check: "clip-reduced-motion", videoRequestCount: videoRequests.length, problems: reducedProblems });
  failed ||= reducedProblems.length > 0;
  await page.close();
}

await browser.close();
console.log(JSON.stringify(results, null, 2));
if (failed) process.exitCode = 1;
