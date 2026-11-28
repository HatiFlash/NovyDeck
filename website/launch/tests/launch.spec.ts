import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const INSTALLER = "v0.19.5/NovyDeck-0.19.5-Setup.exe";

for (const width of [320, 390, 768, 1024, 1440]) {
  test(`responsive ${width}px: 5 sections, tabs, table, no overflow or errors`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("response", (response) => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });

    await page.goto("/", { waitUntil: "networkidle" });
    await expect(page.getByRole("heading", { level: 1 })).toContainText("Piloter un stream deck");
    await expect(page.locator("main section")).toHaveCount(5);
    await expect(page.locator("[role='tab']")).toHaveCount(4);
    await expect(page.locator(".compat-table tbody tr")).toHaveCount(6);
    await expect(page.locator("#faq details")).toHaveCount(5);
    await expect(page.locator(`a[href*='${INSTALLER}']`)).toHaveCount(3);

    for (const section of ["#top", "#app", "#compatibility", "#faq", "#download"]) {
      await page.locator(section).scrollIntoViewIfNeeded();
      expect(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
        `${width}px overflow at ${section}`
      ).toBe(true);
    }

    // Verify all 4 tab screenshots load cleanly with object-fit: contain
    const tabs = page.locator("[role='tab']");
    for (let i = 0; i < 4; i++) {
      await tabs.nth(i).click();
      const img = page.locator("[role='tabpanel'] img");
      await expect.poll(() => img.evaluate((node) => (node as HTMLImageElement).naturalWidth)).toBeGreaterThan(0);
      expect(await img.evaluate((node) => getComputedStyle(node).objectFit)).toBe("contain");
    }

    if (width < 900) {
      await expect(page.locator(".stage-deck canvas")).toHaveCount(0);
    } else {
      await page.locator("#top").scrollIntoViewIfNeeded();
      await expect(page.locator(".stage-deck canvas")).toBeVisible({ timeout: 15_000 });
    }

    expect(errors).toEqual([]);
  });
}

test("language, keyboard tablist, lightbox, FAQ and axe", async ({ page }) => {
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
  await page.keyboard.press("End");
  await expect(page.locator("#tab-assistant")).toBeFocused();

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
  await page.locator("#tab-workshop").click();
  await expect(page.locator("[role='tabpanel'] img")).toHaveAttribute("src", /v016-workshop-cards-en/);

  // Accessibility audit
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
    .analyze();
  expect(results.violations.filter((v) => ["serious", "critical"].includes(v.impact ?? ""))).toEqual([]);
});

test("reduced motion keeps responsive WebGL without autonomous motion", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/", { waitUntil: "networkidle" });
  await expect(page.locator(".stage-deck canvas")).toBeVisible();
  expect(await page.evaluate(() => getComputedStyle(document.documentElement).scrollBehavior)).toBe("auto");
});

test("WebGL fits the stage, hero <= 100svh and Bleu nuit button contrast", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/", { waitUntil: "networkidle" });
  const canvas = page.locator(".stage-deck canvas");
  await expect(canvas).toBeVisible();
  const box = await canvas.boundingBox();
  expect(box?.width).toBeGreaterThan(200);
  expect(box?.width).toBeLessThan(1000);
  const heroBox = await page.locator("#top").boundingBox();
  expect(heroBox?.height).toBeLessThanOrEqual(900);
  const button = await page.locator(".button-primary").first().evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(button).toBe("rgb(35, 100, 210)");
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1440);
});
