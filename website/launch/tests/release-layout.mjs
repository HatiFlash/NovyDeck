// Contrôle de mise en page de la section 0.23.4 : chevauchements, colonnes écrasées, débordements, lien d'évitement.
// Usage : node tests/release-layout.mjs [URL]
import { chromium } from "playwright";

const url = process.argv[2] || "http://127.0.0.1:8766/";
const TABS = ["styles", "animated", "drop", "weather"];

const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
let failed = false;

for (const width of [320, 360, 390, 430, 640, 768, 899, 900, 1024, 1440]) {
  const height = width < 768 ? 844 : 900;
  const page = await browser.newPage({ viewport: { width, height }, reducedMotion: "reduce" });
  await page.goto(url, { waitUntil: "networkidle" });
  for (const lang of ["fr", "en"]) {
    if (lang === "en") await page.locator(".language").first().click();
    for (const id of TABS) {
      await page.locator(`#release-tab-${id}`).click();
      await page.locator(`#release-panel[data-view='${id}']`).waitFor();
      await page.locator("#release-panel img").evaluateAll((nodes) =>
        Promise.all(nodes.map((node) => ((node.loading = "eager"), node.decode().catch(() => null))))
      );
      // Position d'une visite par l'ancre #new : l'en-tête fixe ne doit rien recouvrir.
      await page.evaluate(() => document.querySelector("#new").scrollIntoView({ behavior: "instant" }));
      await page.waitForTimeout(80);
      const problems = await page.evaluate(() => {
        const out = [];
        const name = (el) => `${el.tagName.toLowerCase()}.${el.className || el.id} « ${el.textContent.trim().slice(0, 24)} »`;
        const visible = (el) => {
          const b = el.getBoundingClientRect();
          return b.width > 1 && b.height > 1;
        };
        const cross = (a, b) =>
          Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1 &&
          Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 1;
        const root = document.querySelector("#new");
        const panel = document.querySelector("#release-panel");
        const inner = panel.getBoundingClientRect();

        // Blocs de texte et visuels feuilles : aucun ne doit en croiser un autre.
        const blocks = Array.from(
          root.querySelectorAll(
            "h2, .section-lead, [role=tab], h3, .release-copy > p, .app-points li, .release-switch, .release-chassis, .release-preview .app-clip-wrap, figcaption, .release-anim-key .release-key, .release-key-label, .release-key-state, .release-hint, .release-file, .release-drop-status p, .release-reset"
          )
        ).filter(visible);
        const boxes = blocks.map((el) => el.getBoundingClientRect());
        blocks.forEach((a, i) =>
          blocks.forEach((b, j) => {
            if (j > i && !a.contains(b) && !b.contains(a) && cross(boxes[i], boxes[j])) out.push(`chevauchement ${name(a)} / ${name(b)}`);
          })
        );
        blocks.forEach((el, i) => {
          if (boxes[i].left < -0.5 || boxes[i].right > innerWidth + 0.5) out.push(`hors écran ${name(el)}`);
          if (panel.contains(el) && (boxes[i].left < inner.left - 0.5 || boxes[i].right > inner.right + 0.5)) out.push(`hors cadre ${name(el)}`);
          if (el.scrollWidth > el.clientWidth + 1) out.push(`texte coupé ${name(el)}`);
        });

        // Texte courant : jamais une colonne étroite.
        for (const el of root.querySelectorAll(".release-copy p, .release-copy li, .release-hint")) {
          const box = el.getBoundingClientRect();
          const lines = box.height / parseFloat(getComputedStyle(el).lineHeight);
          if (visible(el) && lines > 1.5 && box.width < Math.min(200, innerWidth * 0.55)) out.push(`colonne écrasée ${name(el)}`);
        }
        for (const el of root.querySelectorAll(".release-key-label, .release-key-state")) {
          if (visible(el) && el.getBoundingClientRect().height > parseFloat(getComputedStyle(el).lineHeight) * 1.5) out.push(`étiquette coupée mot à mot ${name(el)}`);
        }
        if (innerWidth < 900) {
          const copy = panel.querySelector(".release-copy").getBoundingClientRect();
          const media = panel.querySelector(".release-media").getBoundingClientRect();
          if (media.top < copy.bottom) out.push("visuel non empilé sous le texte");
        }

        const header = document.querySelector(".site-header").getBoundingClientRect();
        const first = root.querySelector("h2").getBoundingClientRect();
        if (first.top < header.bottom) out.push("titre sous l'en-tête fixe");
        const skip = document.querySelector(".skip-link");
        if (getComputedStyle(skip).opacity !== "0") out.push("lien d'évitement peint sans focus");
        if (document.documentElement.scrollWidth > innerWidth) out.push("débordement horizontal");
        return out;
      });
      if (problems.length) failed = true;
      console.log(`${width} ${lang} ${id}: ${problems.length ? problems.join(" | ") : "ok"}`);
    }
  }
  // Clavier : le premier Tab affiche le lien d'évitement, le suivant le masque.
  await page.reload({ waitUntil: "networkidle" });
  const shown = () => page.locator(".skip-link").evaluate((el) => getComputedStyle(el).opacity);
  await page.keyboard.press("Tab");
  const focused = await shown();
  await page.keyboard.press("Tab");
  const blurred = await shown();
  if (focused !== "1" || blurred !== "0") failed = true;
  console.log(`${width} lien d'évitement : focus=${focused}, sans focus=${blurred}`);
  await page.close();
}
await browser.close();
if (failed) process.exitCode = 1;
