// Captures de revue de la section 0.23.4. Usage : node tests/release-shots.mjs URL dossier
import { chromium } from "playwright";
import { mkdir } from "node:fs/promises";

const [url, dir] = process.argv.slice(2);
if (!url || !dir) throw new Error("usage : release-shots.mjs URL dossier");
await mkdir(dir, { recursive: true });
// Sans WebGL : le deck 3D est hors de cette section et son rendu logiciel bloque la capture.
const browser = await chromium.launch({ args: ["--disable-3d-apis"] });

for (const [name, width, height] of [["desktop-1440", 1440, 900], ["tablet-768", 768, 1024], ["mobile-390", 390, 844], ["mobile-320", 320, 700]]) {
  const page = await browser.newPage({ viewport: { width, height }, reducedMotion: "reduce" });
  await page.goto(url, { waitUntil: "networkidle" });
  for (const lang of ["fr", "en"]) {
    if (lang === "en") await page.locator(".language").first().click();
    await page.setViewportSize({ width, height });
    await page.evaluate(() => scrollTo({ top: 0, behavior: "instant" }));
    await page.waitForTimeout(300);
    await page.screenshot({ path: `${dir}/${name}-${lang}-top.png` });
    for (const id of ["styles", "animated", "drop", "weather"]) {
      await page.locator(`#release-tab-${id}`).click();
      await page.locator("#release-panel img").evaluateAll((nodes) =>
        Promise.all(nodes.map((node) => ((node.loading = "eager"), node.decode().catch(() => null))))
      );
      // Fenêtre à la hauteur de la section : l'en-tête fixe reste au-dessus du contenu.
      const section = await page.locator("#new").evaluate((el) => Math.ceil(el.getBoundingClientRect().height));
      await page.setViewportSize({ width, height: section + 84 });
      await page.evaluate(() => document.querySelector("#new").scrollIntoView({ behavior: "instant" }));
      await page.waitForTimeout(300);
      await page.screenshot({ path: `${dir}/${name}-${lang}-${id}.png` });
    }
  }
  await page.close();
}
await browser.close();
