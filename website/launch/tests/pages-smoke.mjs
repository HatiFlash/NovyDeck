import { chromium } from "playwright";

const target = process.argv[2] || "http://127.0.0.1:8769/NovyDeck/";
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const results = [];
let failed = false;

for (const width of [320, 390, 768, 1024, 1440]) {
  const page = await browser.newPage({ viewport: { width, height: 900 } });
  const problems = [];
  page.on("pageerror", (error) => problems.push(`JS ${error.message}`));
  page.on("response", (response) => {
    if (response.status() >= 400) problems.push(`HTTP ${response.status()} ${response.url()}`);
  });

  try {
    const response = await page.goto(target, { waitUntil: "networkidle", timeout: 45_000 });
    if (response?.status() !== 200) problems.push(`Document HTTP ${response?.status()}`);
    await page.locator("h1").waitFor();

    for (const section of ["top", "app", "compatibility", "faq", "download"]) {
      await page.locator(`#${section}`).scrollIntoViewIfNeeded();
      if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)) {
        problems.push(`overflow at #${section}`);
      }
    }

    if (width === 320 || width === 390) {
      await page.locator("#compatibility").scrollIntoViewIfNeeded();
      const tableBox = await page.locator(".table-wrap").evaluate((el) => ({
        scrollWidth: el.scrollWidth,
        clientWidth: el.clientWidth,
      }));
      if (tableBox.scrollWidth > tableBox.clientWidth) {
        problems.push(
          `compat table overflow FR (${tableBox.scrollWidth} > ${tableBox.clientWidth})`,
        );
      }
    }

    // Check all 4 tabs and their v0195 screenshots in FR
    const expectedShots = [
      ["#tab-keys", "v0195-main"],
      ["#tab-workshop", "v0195-workshop"],
      ["#tab-plugins", "v0195-store"],
      ["#tab-assistant", "v0195-assistant"],
    ];
    const tabs = page.locator("[role='tab']");
    const tabCount = await tabs.count();
    if (tabCount !== 4) problems.push(`expected 4 tabs, got ${tabCount}`);
    for (const [selector, prefix] of expectedShots) {
      await page.locator(selector).click();
      const img = page.locator("[role='tabpanel'] img");
      await img.waitFor();
      const src = await img.getAttribute("src");
      if (!src || !src.includes(`${prefix}-fr.webp`)) problems.push(`unexpected FR shot for ${selector}: ${src}`);
      const ok = await img.evaluate((node) => {
        if (!(node instanceof HTMLImageElement)) return false;
        return node.decode().then(() => node.naturalWidth > 0 && getComputedStyle(node).objectFit === "contain");
      });
      if (!ok) problems.push(`${selector} FR image decode/fit failed`);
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

    // WebGL check
    if (width < 900 && (await page.locator("canvas").count())) {
      problems.push("WebGL on mobile/tablet");
    }
    if (width >= 900) {
      await page.locator("#top").scrollIntoViewIfNeeded();
      await page.locator(".stage-deck canvas").waitFor({ timeout: 15_000 });
    }

    // Switch FR -> EN and verify localized content + all 4 v0195 shots
    await page.getByRole("button", { name: /Passer en anglais/ }).click();
    if ((await page.locator("html").getAttribute("lang")) !== "en") problems.push("EN switch failed");
    for (const [selector, prefix] of expectedShots) {
      await page.locator(selector).click();
      const img = page.locator("[role='tabpanel'] img");
      await img.waitFor();
      const enSrc = await img.getAttribute("src");
      if (!enSrc || !enSrc.includes(`${prefix}-en.webp`)) problems.push(`unexpected EN shot for ${selector}: ${enSrc}`);
      const ok = await img.evaluate((node) => {
        if (!(node instanceof HTMLImageElement)) return false;
        return node.decode().then(() => node.naturalWidth > 0 && getComputedStyle(node).objectFit === "contain");
      });
      if (!ok) problems.push(`${selector} EN image decode/fit failed`);
    }

    // CTA check
    const installerCount = await page.locator("a[href*='v0.19.5/NovyDeck-0.19.5-Setup.exe']").count();
    if (installerCount < 2) problems.push(`installer links missing (${installerCount})`);

    const height = await page.evaluate(() => document.documentElement.scrollHeight);
    results.push({ width, height, problems });
  } catch (error) {
    problems.push(`Test ${error.message}`);
    results.push({ width, problems });
  }
  failed ||= problems.length > 0;
  await page.close();
}

await browser.close();
console.log(JSON.stringify(results, null, 2));
if (failed) process.exitCode = 1;
