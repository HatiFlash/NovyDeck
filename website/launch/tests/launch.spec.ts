import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { BRANDS, COPY, INSTALLER, type Locale } from "../src/components/content";

const reveal = (page: Page) => page.evaluate(async () => {
  for (let y = 0; y < document.body.scrollHeight; y += 600) { scrollTo(0, y); await new Promise((r) => setTimeout(r, 40)); }
  scrollTo(0, 0);
});
const axe = async (page: Page) => (await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze()).violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(" | ")}`);

for (const lang of ["fr", "en"] as Locale[]) {
  test(`contenu, liens et accessibilité (${lang})`, async ({ page }) => {
    const bad: string[] = [];
    page.on("pageerror", (e) => bad.push(e.message));
    page.on("response", (r) => { if (r.status() >= 400) bad.push(`${r.status()} ${r.url()}`); });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/");
    if (lang === "en") await page.getByRole("button", { name: "EN, Switch to English" }).click();
    const t = COPY[lang];
    await expect(page.locator("html")).toHaveAttribute("lang", lang);
    await expect(page.locator("h1")).toHaveText(t.h1);
    for (const h of [t.decksTitle, t.verbsTitle, t.appTitle, t.workTitle, t.iconsTitle, t.allTitle, t.filmTitle, t.faqTitle, t.endTitle]) await expect(page.getByRole("heading", { name: h, exact: true })).toHaveCount(1);
    await expect(page.getByRole("link", { name: t.cta })).toHaveAttribute("href", INSTALLER);
    for (const [h] of t.nav) await expect(page.locator(h)).toHaveCount(1);
    await reveal(page);
    expect(await page.evaluate(() => [...document.images].filter((i) => i.complete && !i.naturalWidth).map((i) => i.src))).toEqual([]);
    expect(await axe(page)).toEqual([]);
    expect(bad).toEqual([]);
  });
}

test("chaque marque affiche son deck, lisible", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  for (const b of BRANDS) {
    await page.locator("#decks").getByRole("button", { name: b.name }).click();
    await expect(page.locator(".decks-info h3")).toContainText(b.name);
    await expect(page.locator('.decks-pics img[data-on="true"]')).toHaveAttribute("src", `assets/decks/${b.id}.webp`);
    expect((await new AxeBuilder({ page }).include("#decks").analyze()).violations).toEqual([]);
  }
});

test("deck 3D : clavier, lampe et page 2", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  const t = COPY.fr, group = page.getByRole("group", { name: t.deckGroup }), says = page.locator(".deck-says strong");
  await group.getByRole("button", { name: t.keys.mic[0] }).focus();
  await page.keyboard.press("Enter");
  await expect(says).toHaveText(t.keys.mic[1]);
  await group.getByRole("button", { name: t.keys.light2 }).press("Enter");
  await expect(page.locator(".top")).toHaveAttribute("data-night", "true");
  expect(await axe(page)).toEqual([]);
  await group.getByRole("button", { name: t.keys.next }).press("Enter");
  await expect(says).toHaveText(t.keys.next);
  await expect(group.getByRole("button", { name: t.keys.prev })).toHaveCount(1);
});

test("deck 3D : un clic sur une touche répond", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator(".hero-deck")).toHaveAttribute("data-live", "true", { timeout: 30_000 });
  const box = (await page.locator(".hero-deck canvas").boundingBox())!;
  await page.mouse.click(box.x + box.width * 0.55, box.y + box.height * 0.5);
  await expect(page.locator(".deck-says strong")).not.toHaveText(COPY.fr.deckHint);
});

test("simulation, icônes, onglets et film", async ({ page }) => {
  await page.goto("/");
  const t = COPY.fr;
  await page.getByRole("button", { name: t.macros[2].name }).click();
  await page.getByRole("button", { name: t.simulate }).click();
  await expect(page.locator(".work-run p")).toHaveText(t.done, { timeout: 10_000 });
  await page.getByRole("button", { name: "Prise éteinte" }).click();
  await expect(page.getByRole("button", { name: "Prise allumée" })).toHaveCount(1);
  await page.getByRole("tab").first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("tab").nth(1)).toHaveAttribute("aria-selected", "true");
  await page.getByRole("button", { name: t.filmPlay }).click();
  await expect(page.locator(".film video")).toHaveCount(1);
});

test("aucun débordement de 320 à 1920 px, menu mobile", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const width of [320, 390, 768, 1024, 1440, 1920]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto("/");
    expect(await page.evaluate(() => [...document.querySelectorAll("h1,h2,h3,p,a,button,dt,dd,li")].filter((e) => { const r = e.getBoundingClientRect(); return r.width && !e.closest(".deck-keys") && (r.right > innerWidth + 1 || r.left < -1); }).map((e) => e.textContent)), `${width}px`).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  }
  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole("button", { name: "Menu" }).click();
  await expect(page.getByRole("link", { name: "Decks", exact: true })).toBeVisible();
});

test("sans JavaScript, le contenu et le téléchargement restent là", async ({ browser }) => {
  const page = await (await browser.newContext({ javaScriptEnabled: false })).newPage();
  await page.goto("http://127.0.0.1:8766/");
  await expect(page.getByRole("link", { name: COPY.fr.cta })).toBeVisible();
  await expect(page.getByRole("heading", { name: COPY.fr.verbs.light[0] })).toBeVisible();
  const html = await page.content();
  for (const s of ["uI96OM25N4lrFdVJ5bBMg6raeGQZFyMtcFQXWG5ciiI", 'rel="canonical"', "application/ld+json"]) expect(html).toContain(s);
});
