import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const INSTALLER = "v0.19.5/NovyDeck-0.19.5-Setup.exe";
const VIEW_COUNT = 8;

for (const width of [320, 390, 768, 1024, 1440]) {
  test(`responsive ${width}px: 7 sections, 4 story steps, 8 cards & views, stable height, table, no overflow or errors`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });

    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.getByRole("heading", { level: 1 })).toContainText("Piloter un stream deck");
    await expect(page.locator(".stage-caption")).toHaveCount(0);
    await expect(page.locator("main section")).toHaveCount(7);
    await expect(page.locator(".hero-badge")).toHaveCount(4);
    await expect.poll(() => page.locator(".hero-window img").evaluate((node) => (node as HTMLImageElement).naturalWidth)).toBeGreaterThan(0);
    await expect(page.locator(".story-step")).toHaveCount(4);
    await expect(page.locator(".feature-card")).toHaveCount(VIEW_COUNT);
    await expect(page.locator("[role='tab']")).toHaveCount(VIEW_COUNT);
    await expect(page.locator(".compat-table tbody tr")).toHaveCount(6);
    await expect(page.locator("#faq details")).toHaveCount(5);
    await expect(page.locator(`a[href*='${INSTALLER}']`)).toHaveCount(3);

    for (const section of ["#top", "#story", "#features", "#app", "#compatibility", "#faq", "#download"]) {
      await page.locator(section).scrollIntoViewIfNeeded();
      expect(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
        `${width}px overflow at ${section}`
      ).toBe(true);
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
        const video = page.locator("[role='tabpanel'] video").last();
        await expect(video).toBeVisible();
        await expect(video).toHaveAttribute("preload", "none");
        expect(await video.evaluate((node) => getComputedStyle(node).objectFit)).toBe("contain");
      } else {
        const img = page.locator("[role='tabpanel'] .app-shot-button img").last();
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
  await expect(page.getByRole("heading", { level: 1 })).toContainText("Control a stream deck");
  await page.locator("#tab-onoff").click();
  await expect(page.locator("[role='tabpanel'] video").last()).toHaveAttribute("poster", /v0195-onoff-fr\.webp/);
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
