import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const LATEST = "https://github.com/HatiFlash/NovyDeck/releases/latest";
const INSTALLER = "https://github.com/HatiFlash/NovyDeck/releases/latest/download/NovyDeck-0.23.4-Setup.exe";
const VIEW_COUNT = 8;

for (const width of [320, 390, 768, 1024, 1440]) {
  test(`responsive ${width}px: 8 sections, 4 story steps, 8 historical cards & views, 4 release tabs, stable height, table, no overflow or errors`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });
    await page.route("https://api.github.com/repos/HatiFlash/NovyDeck", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ stargazers_count: 1 }),
      })
    );

    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.locator(".github-stars-nav")).toBeVisible();
    await expect(page.locator(".github-stars-hero")).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toContainText("Piloter un stream deck");
    await expect(page.locator(".stage-caption")).toHaveCount(0);
    await expect(page.locator("main section")).toHaveCount(8);
    await expect(page.locator(".hero-badge")).toHaveCount(4);
    await expect.poll(() => page.locator(".hero-window img").evaluate((node) => (node as HTMLImageElement).naturalWidth)).toBeGreaterThan(0);
    await expect(page.locator(".story-step")).toHaveCount(4);
    await expect(page.locator(".feature-card")).toHaveCount(VIEW_COUNT);
    await expect(page.locator("#app [role='tab']")).toHaveCount(VIEW_COUNT);
    await expect(page.locator(".compat-table tbody tr")).toHaveCount(5);
    await expect(page.locator(".compat-table tbody tr").last()).toContainText("Non pris en charge pour l’instant");
    await expect(page.locator(".compat-table")).not.toContainText("Plugins Elgato chiffrés");
    await expect(page.locator("#faq details")).toHaveCount(5);
    // Download CTAs point directly to the 0.23.4 Setup.exe
    expect(await page.locator(`a[href='${INSTALLER}']`).count()).toBeGreaterThanOrEqual(3);
    expect(await page.locator(`a[href='${LATEST}']`).count()).toBeGreaterThanOrEqual(1);

    for (const section of ["#top", "#story", "#new", "#features", "#app", "#compatibility", "#faq", "#download"]) {
      await page.locator(section).scrollIntoViewIfNeeded();
      expect(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
        `${width}px overflow at ${section}`
      ).toBe(true);
    }

    // 0.23.4 showcase: each tab fits and loads its media
    await expect(page.locator("#new [role='tab']")).toHaveCount(4);
    for (const id of ["styles", "animated", "drop", "weather"]) {
      await page.locator(`#release-tab-${id}`).click();
      await expect(page.locator("#release-panel")).toHaveAttribute("data-view", id);
      await page.locator("#release-panel").scrollIntoViewIfNeeded();
      await page.locator(".release-media").scrollIntoViewIfNeeded();
      await expect
        .poll(() =>
          page.locator("#release-panel img").evaluateAll((nodes) =>
            nodes.length > 0 && nodes.every((n) => (n as HTMLImageElement).naturalWidth > 0)
          )
        )
        .toBe(true);
      const clipped = await page.locator("#release-panel").evaluate((panel) => {
        const limit = panel.getBoundingClientRect();
        return Array.from(panel.querySelectorAll<HTMLElement>("button, p, li, h3, .release-key-label, .release-key-state"))
          .filter((el) => {
            const box = el.getBoundingClientRect();
            return !el.closest(".release-key") && (el.scrollWidth > el.clientWidth + 1 && el.clientWidth > 0 || box.right > limit.right + 1);
          })
          .map((el) => el.textContent);
      });
      expect(clipped, `${width}px clipped text in ${id}`).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    }

    // Clicking a feature card opens its carousel view
    await page.locator(".feature-card[data-feature-id='plugins']").scrollIntoViewIfNeeded();
    await page.locator(".feature-card[data-feature-id='plugins']").click();
    await expect(page.locator("#tab-plugins")).toHaveAttribute("aria-selected", "true");
    await page.locator("#tab-keys").click();

    // Step through all 8 views via Next button and check media + height stability
    await page.locator("#app").scrollIntoViewIfNeeded();
    const nextBtn = page.getByRole("button", { name: "Suivant" });
    const heights: number[] = [];
    for (let i = 0; i < VIEW_COUNT; i++) {
      await expect(page.locator(".app-step-counter")).toHaveText(`${i + 1} / ${VIEW_COUNT}`);
      if (i === 1 || i === 2) {
        const video = page.locator("#app [role='tabpanel'] video").last();
        await expect(video).toBeVisible();
        await expect(video).toHaveAttribute("preload", "none");
        expect(await video.evaluate((node) => getComputedStyle(node).objectFit)).toBe("contain");
      } else {
        const img = page.locator("#app [role='tabpanel'] .app-shot-button img").last();
        await expect.poll(() => img.evaluate((node) => (node as HTMLImageElement).naturalWidth)).toBeGreaterThan(0);
        expect(await img.evaluate((node) => getComputedStyle(node).objectFit)).toBe("contain");
      }
      const box = await page.locator(".app-panel").boundingBox();
      if (box) heights.push(box.height);
      await nextBtn.click();
    }
    expect(Math.max(...heights) - Math.min(...heights)).toBeLessThanOrEqual(8);

    if (width < 900) {
      await expect(page.locator(".stage-deck canvas")).toHaveCount(0);
      await expect(page.locator(".static-deck")).toHaveAttribute("aria-label", "Illustration 3D du FIFINE D6");
    } else {
      await page.locator(".story-step[data-step-index='0']").scrollIntoViewIfNeeded();
      await expect(page.locator(".stage-deck canvas")).toBeVisible({ timeout: 15_000 });
      await expect(page.locator(".stage-deck [role='img']").first()).toHaveAttribute(
        "aria-label",
        "Illustration 3D du FIFINE D6"
      );
    }

    expect(errors).toEqual([]);
  });
}

test("language, step-by-step controls, keyboard tablist, lightbox, FAQ and axe", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/", { waitUntil: "networkidle" });

  // Skip link
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Aller au contenu" })).toBeFocused();

  // Mobile menu
  await page.getByRole("button", { name: "Ouvrir le menu" }).click();
  await page.getByRole("navigation", { name: "Navigation principale" }).getByRole("link", { name: "Questions" }).click();

  // Keyboard tab navigation
  const firstTab = page.locator("#tab-keys");
  await firstTab.scrollIntoViewIfNeeded();
  await firstTab.focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#tab-workshop")).toBeFocused();
  await expect(page.locator("#tab-workshop")).toHaveAttribute("aria-selected", "true");
  await expect(page.locator(".app-step-counter")).toHaveText("2 / 8");
  await page.keyboard.press("End");
  await expect(page.locator("#tab-media")).toBeFocused();
  await expect(page.locator(".app-step-counter")).toHaveText("8 / 8");

  // Previous button
  await page.getByRole("button", { name: "Précédent" }).click();
  await expect(page.locator(".app-step-counter")).toHaveText("7 / 8");

  // Lightbox
  await page.locator(".app-shot-button").click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);

  // FAQ
  await page.locator("#faq summary").first().click();
  await expect(page.locator("#faq details").first()).toHaveAttribute("open", "");

  // Switch to EN
  await page.getByRole("button", { name: /Passer en anglais/ }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.locator(".compat-table tbody tr")).toHaveCount(5);
  await expect(page.locator(".compat-table tbody tr").last()).toContainText("Not supported yet");
  await expect(page.locator(".compat-table")).not.toContainText("Encrypted Elgato plugins");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Control a stream deck");
  await page.locator("#tab-onoff").click();
  await expect(page.locator("#app [role='tabpanel'] video").last()).toHaveAttribute("poster", /v0195-onoff-fr\.webp/);
  await expect(page.locator(".app-provenance")).toContainText("Interface shown in French.");

  // Accessibility audit
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  expect(results.violations.filter((v) => ["serious", "critical"].includes(v.impact ?? ""))).toEqual([]);
});

test("reduced motion keeps responsive WebGL without sticky story or autonomous motion", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/", { waitUntil: "networkidle" });
  await page.locator("#story").scrollIntoViewIfNeeded();
  await expect(page.locator(".stage-deck canvas")).toBeVisible();
  expect(await page.evaluate(() => getComputedStyle(document.documentElement).scrollBehavior)).toBe("auto");
  expect(await page.locator(".story-stage").evaluate((el) => getComputedStyle(el).position)).toBe("static");
});

test("WebGL fits sticky story stage, centered hero with app window and Bleu nuit button contrast", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/", { waitUntil: "networkidle" });
  expect(await page.locator(".hero-inner").evaluate((el) => getComputedStyle(el).textAlign)).toBe("center");
  const heroWindowBox = await page.locator(".hero-window").boundingBox();
  expect(heroWindowBox?.width).toBeGreaterThan(800);
  await page.locator(".story-step[data-step-index='0']").scrollIntoViewIfNeeded();
  expect(await page.locator(".story-stage").evaluate((el) => getComputedStyle(el).position)).toBe("sticky");
  const canvas = page.locator(".stage-deck canvas");
  await expect(canvas).toBeVisible();
  const box = await canvas.boundingBox();
  expect(box?.width).toBeGreaterThan(200);
  expect(box?.width).toBeLessThan(1000);
  await page.waitForTimeout(500);
  const bbox = await canvas.evaluate(async (node) => {
    const el = node as HTMLCanvasElement;
    const img = new Image();
    img.src = el.toDataURL("image/png");
    await img.decode();
    const off = document.createElement("canvas");
    off.width = img.width;
    off.height = img.height;
    const ctx = off.getContext("2d");
    if (!ctx) return null;
    ctx.drawImage(img, 0, 0);
    const { data, width, height } = ctx.getImageData(0, 0, img.width, img.height);
    let minX = width, minY = height, maxX = -1, maxY = -1;
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        if (data[(y * width + x) * 4 + 3] > 8) {
          if (x < minX) minX = x;
          if (x > maxX) maxX = x;
          if (y < minY) minY = y;
          if (y > maxY) maxY = y;
        }
      }
    }
    if (maxX < minX) return null;
    return {
      widthPct: ((maxX - minX + 1) / width) * 100,
      leftPct: (minX / width) * 100,
      rightPct: ((width - 1 - maxX) / width) * 100,
      topPct: (minY / height) * 100,
      bottomPct: ((height - 1 - maxY) / height) * 100,
    };
  });
  expect(bbox).not.toBeNull();
  expect(bbox!.widthPct).toBeGreaterThanOrEqual(84);
  expect(bbox!.widthPct).toBeLessThanOrEqual(91);
  expect(bbox!.leftPct).toBeGreaterThanOrEqual(5);
  expect(bbox!.rightPct).toBeGreaterThanOrEqual(5);
  expect(bbox!.topPct).toBeGreaterThanOrEqual(5);
  expect(bbox!.bottomPct).toBeGreaterThanOrEqual(5);
  const button = await page.locator(".button-primary").first().evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(button).toBe("rgb(35, 100, 210)");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1440);
});

test("GitHubStars: nav + hero counter, >999 format, sessionStorage cache, and blocked API fallback", async ({ page }) => {
  const pageErrors: string[] = [];
  page.on("pageerror", (error) => pageErrors.push(error.message));

  // 1) Mocked >999 count: format 1,2 k (FR) / 1.2k (EN) + sessionStorage 1h cache
  let apiCalls = 0;
  await page.route("https://api.github.com/repos/HatiFlash/NovyDeck", (route) => {
    apiCalls += 1;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ stargazers_count: 1234 }),
    });
  });

  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/", { waitUntil: "networkidle" });

  const navGithub = page.locator(".github-stars-nav");
  const heroGithub = page.locator(".github-stars-hero");
  await expect(navGithub).toHaveAttribute("aria-label", "NovyDeck sur GitHub, 1234 étoiles");
  await expect(heroGithub).toHaveAttribute("aria-label", "Voir sur GitHub, 1234 étoiles (NovyDeck)");
  await expect(navGithub.locator(".github-stars-count")).toHaveText("1,2 k");
  await expect(heroGithub.locator(".github-stars-count")).toHaveText("1,2 k");
  expect(apiCalls).toBe(1);

  // Switch to EN
  await page.getByRole("button", { name: /Passer en anglais/ }).click();
  await expect(navGithub).toHaveAttribute("aria-label", "NovyDeck on GitHub, 1234 stars");
  await expect(heroGithub).toHaveAttribute("aria-label", "View on GitHub, 1234 stars (NovyDeck)");
  await expect(navGithub.locator(".github-stars-count")).toHaveText("1.2k");
  await expect(heroGithub.locator(".github-stars-count")).toHaveText("1.2k");

  // Reload uses sessionStorage cache without a second API request
  await page.reload({ waitUntil: "networkidle" });
  await expect(navGithub.locator(".github-stars-count")).toHaveText("1,2 k");
  expect(apiCalls).toBe(1);

  // 2) Blocked API (403) when build value exists: silent, keeps build value
  await page.unroute("https://api.github.com/repos/HatiFlash/NovyDeck");
  await page.evaluate(() => window.sessionStorage.clear());
  await page.route("https://api.github.com/repos/HatiFlash/NovyDeck", (route) =>
    route.fulfill({
      status: 403,
      contentType: "application/json",
      body: JSON.stringify({ message: "API rate limit exceeded" }),
    })
  );
  await page.reload({ waitUntil: "networkidle" });
  await expect(navGithub).toBeVisible();
  await expect(heroGithub).toBeVisible();

  // 3) Blocked API when no build value is available: displays only "GitHub" without any number
  await page.unroute("https://api.github.com/repos/HatiFlash/NovyDeck");
  await page.evaluate(() => window.sessionStorage.clear());
  await page.route("https://api.github.com/repos/HatiFlash/NovyDeck", (route) => route.abort());
  await page.route("**/*", async (route) => {
    const req = route.request();
    if (req.resourceType() === "document" && new URL(req.url()).pathname === "/") {
      const res = await route.fetch();
      const html = (await res.text())
        .replace(/(\\"|")initialStars(\\"|"):\d+/g, "$1initialStars$2:null")
        .replace(/aria-label="NovyDeck sur GitHub, \d+ \u00e9toiles?"/g, 'aria-label="NovyDeck sur GitHub"')
        .replace(/aria-label="Voir sur GitHub, \d+ \u00e9toiles? \(NovyDeck\)"/g, 'aria-label="Voir sur GitHub (NovyDeck)"')
        .replace(/ <span class="github-stars-count"[^>]*>[\s\S]*?<\/span><\/span>/g, "")
        .replace(/<span class="github-stars-count"[^>]*>[\s\S]*?<\/span><\/span>/g, "");
      await route.fulfill({ response: res, body: html });
      return;
    }
    await route.fallback();
  });

  await page.goto("/", { waitUntil: "networkidle" });
  await expect(navGithub).toBeVisible();
  await expect(navGithub).toHaveText("GitHub");
  await expect(navGithub).toHaveAttribute("aria-label", "NovyDeck sur GitHub");
  await expect(navGithub.locator(".github-stars-count")).toHaveCount(0);
  await expect(heroGithub).toHaveText("Voir sur GitHub");
  await expect(heroGithub.locator(".github-stars-count")).toHaveCount(0);
  expect(pageErrors).toEqual([]);
});

test("story scroll-driven crossfade: mid-transition 1->2 shows both media with 0 < opacity < 1 and symmetric 2->1", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.route("https://api.github.com/repos/HatiFlash/NovyDeck", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ stargazers_count: 1 }),
    })
  );
  await page.goto("/", { waitUntil: "networkidle" });

  const scrollToProgress = async (targetProgress: number) => {
    await page.evaluate((p) => {
      const steps = Array.from(document.querySelectorAll<HTMLElement>(".story-step"));
      const centers = steps.map((el) => {
        const rect = el.getBoundingClientRect();
        return window.scrollY + rect.top + rect.height * 0.5;
      });
      const idx = Math.min(centers.length - 2, Math.floor(p));
      const frac = p - idx;
      const targetCenter = centers[idx] + (centers[idx + 1] - centers[idx]) * frac;
      const focusY = 68 + (window.innerHeight - 68) * 0.5;
      window.scrollTo({ top: targetCenter - focusY, behavior: "instant" });
    }, targetProgress);
    await page.waitForTimeout(120);
  };

  // Step 0 resting: only 3D deck mounted at opacity 1
  await scrollToProgress(0);
  const layer0 = page.locator(".story-stage-layer[data-story-layer='0']");
  const layer1 = page.locator(".story-stage-layer[data-story-layer='1']");
  const layer2 = page.locator(".story-stage-layer[data-story-layer='2']");
  await expect(layer0).toHaveCount(1);
  await expect(layer1).toHaveCount(0);
  await expect(page.locator("#story .stage-deck canvas")).toBeVisible({ timeout: 15_000 });
  expect(await layer0.evaluate((el) => Number(getComputedStyle(el).opacity))).toBeCloseTo(1, 2);

  // Mid-transition 1 -> 2 (progress = 0.5): both 3D deck and app window visible with 0 < opacity < 1
  await scrollToProgress(0.5);
  await expect(layer0).toHaveCount(1);
  await expect(layer1).toHaveCount(1);
  await expect(layer0.locator("[data-story-media='deck'] canvas")).toBeVisible();
  await expect(layer1.locator("[data-story-media='onoff']")).toBeVisible();
  const op0Mid = await layer0.evaluate((el) => Number(getComputedStyle(el).opacity));
  const op1Mid = await layer1.evaluate((el) => Number(getComputedStyle(el).opacity));
  expect(op0Mid).toBeGreaterThan(0);
  expect(op0Mid).toBeLessThan(1);
  expect(op1Mid).toBeGreaterThan(0);
  expect(op1Mid).toBeLessThan(1);

  // Step 1 resting: WebGL unmounted, only on/off app window mounted at opacity 1
  await scrollToProgress(1);
  await expect(layer0).toHaveCount(0);
  await expect(layer1).toHaveCount(1);
  await expect(page.locator("#story canvas")).toHaveCount(0);
  expect(await layer1.evaluate((el) => Number(getComputedStyle(el).opacity))).toBeCloseTo(1, 2);

  // Mid-transition 2 -> 3 (progress = 1.5): both app media crossfading
  await scrollToProgress(1.5);
  await expect(layer1).toHaveCount(1);
  await expect(layer2).toHaveCount(1);
  const op1To2 = await layer1.evaluate((el) => Number(getComputedStyle(el).opacity));
  const op2To2 = await layer2.evaluate((el) => Number(getComputedStyle(el).opacity));
  expect(op1To2).toBeGreaterThan(0);
  expect(op1To2).toBeLessThan(1);
  expect(op2To2).toBeGreaterThan(0);
  expect(op2To2).toBeLessThan(1);

  // Step 2 resting: only profiles clip mounted at opacity 1
  await scrollToProgress(2);
  await expect(layer1).toHaveCount(0);
  await expect(layer2).toHaveCount(1);
  const profilesVid = layer2.locator("[data-story-media='profiles'] video");
  await expect(profilesVid).toBeVisible();
  await expect(profilesVid).toHaveAttribute("poster", /v0195-profiles-fr\.webp/);
  await expect(profilesVid).toHaveAttribute("preload", "none");
  expect(await layer2.evaluate((el) => Number(getComputedStyle(el).opacity))).toBeCloseTo(1, 2);

  // Symmetric return 2 -> 1 (progress = 0.5)
  await scrollToProgress(0.5);
  await expect(layer0).toHaveCount(1);
  await expect(layer1).toHaveCount(1);
  const op0Back = await layer0.evaluate((el) => Number(getComputedStyle(el).opacity));
  const op1Back = await layer1.evaluate((el) => Number(getComputedStyle(el).opacity));
  expect(op0Back).toBeGreaterThan(0);
  expect(op0Back).toBeLessThan(1);
  expect(op1Back).toBeGreaterThan(0);
  expect(op1Back).toBeLessThan(1);
});

test("hero motion: plays looping motion video, supports pause/resume, pauses off-screen, and switches FR/EN", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("/", { waitUntil: "networkidle" });

  const heroWrap = page.locator(".hero-window-wrap");
  await expect(heroWrap).toHaveAttribute("data-hero-locale", "fr");
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");
  await expect(page.locator(".hero-poster")).toHaveAttribute("src", /poster-fr\.webp$/);
  await expect(page.locator(".hero-motion-note")).toHaveCount(0);

  // Wait for motion video to be ready and playing
  const heroVideo = page.locator(".hero-video");
  const sources = heroVideo.locator("source");
  await expect(sources).toHaveCount(2);
  await expect(sources.nth(0)).toHaveAttribute("src", /assets\/motion\/novydeck-motion-fr\.webm$/);
  await expect(sources.nth(0)).toHaveAttribute("type", "video/webm");
  await expect(sources.nth(1)).toHaveAttribute("src", /assets\/motion\/novydeck-motion-fr\.mp4$/);
  await expect(sources.nth(1)).toHaveAttribute("type", "video/mp4");
  await expect.poll(async () => {
    return page.locator(".hero-video.is-active").count();
  }, { timeout: 10_000 }).toBe(1);
  await expect.poll(async () => {
    return heroVideo.evaluate((v: HTMLVideoElement) => v.currentSrc);
  }, { timeout: 10_000 }).toMatch(/novydeck-motion-fr\.(webm|mp4)$/);
  await expect(heroVideo).toHaveJSProperty("loop", true);
  await expect(heroVideo).toHaveJSProperty("muted", true);
  await expect(heroVideo).toHaveJSProperty("paused", false);
  await page.waitForTimeout(3000);
  const normalCurrentTime = await heroVideo.evaluate((v: HTMLVideoElement) => v.currentTime);
  console.log(`[hero-motion] normal currentTime=${normalCurrentTime.toFixed(2)}s`);
  expect(normalCurrentTime).toBeGreaterThan(1);

  // Accessible pause/play toggle stops and resumes playback
  const toggleBtn = page.locator(".hero-clip-toggle");
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "true");
  await toggleBtn.click();
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "false");
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "false");
  await expect(heroVideo).toHaveJSProperty("paused", true);

  await toggleBtn.click();
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "true");

  // Scrolling off-screen pauses hero playback
  await page.locator("#compatibility").scrollIntoViewIfNeeded();
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "false");
  const allHeroPaused = await page.locator(".hero-video").evaluateAll((nodes) =>
    nodes.every((v) => v instanceof HTMLVideoElement && v.paused)
  );
  expect(allHeroPaused).toBe(true);

  // Scrolling back to top resumes playback
  await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" }));
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");

  // Switching to EN updates video/poster locale and shows discrete French UI note
  await page.getByRole("button", { name: /Passer en anglais/ }).click();
  await expect(heroWrap).toHaveAttribute("data-hero-locale", "en");
  await expect(page.locator(".hero-poster")).toHaveAttribute("src", /poster-en\.webp$/);
  await expect(sources.nth(0)).toHaveAttribute("src", /assets\/motion\/novydeck-motion-en\.webm$/);
  await expect(sources.nth(1)).toHaveAttribute("src", /assets\/motion\/novydeck-motion-en\.mp4$/);
  await expect.poll(async () => {
    return heroVideo.evaluate((v: HTMLVideoElement) => v.currentSrc);
  }, { timeout: 10_000 }).toMatch(/novydeck-motion-en\.(webm|mp4)$/);
  await expect(page.locator(".hero-motion-note")).toHaveText("App UI shown in French.");
});

test("hero motion: prefers-reduced-motion still plays video while disabling UI motion", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/", { waitUntil: "networkidle" });

  const heroWrap = page.locator(".hero-window-wrap");
  const heroVideo = page.locator(".hero-video");
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");
  await expect.poll(async () => {
    return page.locator(".hero-video.is-active").count();
  }, { timeout: 10_000 }).toBe(1);
  await expect(heroVideo).toHaveJSProperty("paused", false);

  // UI perspective entrance and scroll tilt remain disabled
  const uiMotion = await page.evaluate(() => {
    const win = document.querySelector(".hero-window");
    const tilt = document.querySelector(".hero-window-tilt");
    return {
      windowAnimation: win ? getComputedStyle(win).animationName : null,
      tiltTransform: tilt ? getComputedStyle(tilt).transform : null,
    };
  });
  expect(uiMotion.windowAnimation).toBe("none");
  expect(uiMotion.tiltTransform).toBe("none");

  // Playback actually advances past 1s after 3s
  await page.waitForTimeout(3000);
  const reducedCurrentTime = await heroVideo.evaluate((v: HTMLVideoElement) => v.currentTime);
  console.log(`[hero-motion] reduced-motion currentTime=${reducedCurrentTime.toFixed(2)}s`);
  expect(reducedCurrentTime).toBeGreaterThan(1);

  // Pause button stays visible and accessible
  const toggleBtn = page.locator(".hero-clip-toggle");
  await expect(toggleBtn).toBeVisible();
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "true");
  await toggleBtn.click();
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "false");
  await expect(heroVideo).toHaveJSProperty("paused", true);
});

test("hero motion: rejected play() logs console.warn and keeps visible play button", async ({ page }) => {
  const warnings: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "warning") warnings.push(msg.text());
  });
  await page.addInitScript(() => {
    const origPlay = HTMLMediaElement.prototype.play;
    let rejectedOnce = false;
    HTMLMediaElement.prototype.play = function (...args: []) {
      if (this.classList.contains("hero-video") && !rejectedOnce) {
        rejectedOnce = true;
        return Promise.reject(new DOMException("Autoplay blocked", "NotAllowedError"));
      }
      return origPlay.apply(this, args);
    };
  });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("/", { waitUntil: "networkidle" });

  const heroWrap = page.locator(".hero-window-wrap");
  const heroVideo = page.locator(".hero-video");
  const toggleBtn = page.locator(".hero-clip-toggle");

  await expect(heroWrap).toHaveAttribute("data-hero-blocked", "true");
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "false");
  await expect(page.locator(".hero-poster")).not.toHaveClass(/is-hidden/);
  await expect(toggleBtn).toBeVisible();
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "false");
  expect(warnings.some((w) => w.includes("[HeroWindowPlayer]"))).toBe(true);

  // Clicking the play button recovers and starts playback
  await toggleBtn.click();
  await expect(heroWrap).toHaveAttribute("data-hero-blocked", "false");
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");
  await expect(heroVideo).toHaveJSProperty("paused", false);
});

test("hero motion: Save-Data keeps video and play button visible without autoplay", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "connection", {
      configurable: true,
      get: () => ({ saveData: true, effectiveType: "4g" }),
    });
  });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await page.goto("/", { waitUntil: "networkidle" });

  const heroWrap = page.locator(".hero-window-wrap");
  const heroVideo = page.locator(".hero-video");
  const toggleBtn = page.locator(".hero-clip-toggle");

  await expect(heroWrap).toHaveAttribute("data-hero-constrained", "true");
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "false");
  await expect(heroVideo).toHaveCount(1);
  await expect(heroVideo).toHaveJSProperty("paused", true);
  await expect(toggleBtn).toBeVisible();
  await expect(toggleBtn).toHaveAttribute("aria-pressed", "false");

  await toggleBtn.click();
  await expect(heroWrap).toHaveAttribute("data-hero-playing", "true");
  await expect.poll(async () => {
    return page.locator(".hero-video.is-active").count();
  }, { timeout: 10_000 }).toBe(1);
  await expect(heroVideo).toHaveJSProperty("paused", false);
});

test("0.23.4 showcase: keyboard tabs, style switch, real transitions, drop demo, EN and axe", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/", { waitUntil: "networkidle" });
  const panel = page.locator("#release-panel");
  const audit = async () => {
    const results = await new AxeBuilder({ page })
      .include("#new")
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    expect(results.violations.map((v) => `${v.id}: ${v.nodes[0]?.target}`)).toEqual([]);
  };
  await page.locator("#release-tab-styles").scrollIntoViewIfNeeded();
  await page.waitForTimeout(800);

  // Style switch swaps every key
  const layer = (style: string) => page.locator(`.release-style-grid [data-layer='${style}']`).last();
  await expect(layer("mono")).toHaveCSS("opacity", "1");
  await page.getByRole("button", { name: "iOS", exact: true }).click();
  await expect(layer("ios")).toHaveCSS("opacity", "1");
  await expect(layer("mono")).toHaveCSS("opacity", "0");
  await audit();

  // Arrow keys move between tabs and the chosen style carries over
  await page.locator("#release-tab-styles").focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("#release-tab-animated")).toBeFocused();
  await expect(panel).toHaveAttribute("data-view", "animated");
  const mic = page.locator(".release-anim-key[data-icon='mic']");
  await expect(mic.locator("img")).toHaveAttribute("src", /anim\/ios\/mic-a\.webp$/);
  const gif = page.waitForResponse(/anim\/ios\/mic-ab\.gif$/);
  await mic.click();
  expect((await gif).status()).toBe(200);
  await expect(mic).toContainText("muet");
  await expect(mic.locator("img")).toHaveAttribute("src", /anim\/ios\/mic-b\.webp$/);
  await expect(page.locator(".release-preview video")).toHaveAttribute("preload", "none");
  await page.waitForTimeout(400);
  await audit();

  // Drop demo: real drag, then click, then a key that is already set up (replaced, as in src/ui.rs)
  await page.keyboard.press("Tab");
  await page.locator("#release-tab-drop").click();
  await page.locator(".release-drop-status").scrollIntoViewIfNeeded();
  await page.waitForTimeout(600); // smooth scroll + panel entrance
  const keys = page.locator(".release-drop-keys > li");
  await page.getByRole("button", { name: "Montage.lnk" }).dragTo(keys.nth(3));
  await expect(keys.nth(3).getByRole("img", { name: "Montage.lnk" })).toBeVisible();
  await expect(page.locator(".release-drop [role='status']")).toHaveText("Montage.lnk est prêt sur la touche 4.");
  await page.getByRole("button", { name: "Jeu.url" }).click();
  await expect(keys.nth(1).getByRole("img", { name: "Jeu.url" })).toBeVisible();
  await page.getByRole("button", { name: "Outil.exe" }).dragTo(keys.nth(0));
  await expect(page.locator(".release-drop [role='status']")).toContainText("a remplacé le contenu de la touche 1");
  await expect(keys.nth(0).getByRole("img", { name: "Outil.exe" })).toBeVisible();
  await page.waitForTimeout(400);
  await audit();
  await page.getByRole("button", { name: "Recommencer" }).click();
  await expect(page.locator(".release-drop-keys img.is-dropped")).toHaveCount(0);

  await page.getByRole("button", { name: /Passer en anglais/ }).click();
  await page.locator("#release-tab-weather").click();
  await expect(panel).toContainText("not in the catalogue yet");
  await expect(panel.getByRole("link", { name: /Open-Meteo/ })).toBeVisible();
  await page.waitForTimeout(400);
  await audit();
});

test("0.23.4 showcase under reduced motion: no GIF, no autoplay, states still change", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  const heavy: string[] = [];
  page.on("request", (request) => {
    if (/v0234\/.*\.(gif|webm|mp4)$/.test(request.url())) heavy.push(request.url());
  });
  await page.goto("/", { waitUntil: "networkidle" });
  await page.locator("#release-tab-animated").click();
  const plug = page.locator(".release-anim-key[data-icon='plug']");
  await plug.click();
  await expect(plug.locator("img")).toHaveAttribute("src", /plug-b\.webp$/);
  await page.locator(".release-preview").scrollIntoViewIfNeeded();
  await page.waitForTimeout(500);
  await expect(page.locator(".release-preview video")).toHaveJSProperty("paused", true);
  expect(await page.locator(".release-copy").evaluate((el) => getComputedStyle(el).animationName)).toBe("none");
  expect(heavy).toEqual([]);
});
