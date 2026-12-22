import AxeBuilder from "@axe-core/playwright";
import { devices, expect, test } from "@playwright/test";
import { COPY } from "../src/components/content";

const { defaultBrowserType: _, ...phone } = devices["iPhone 13"];
test.use(phone);
const t = COPY.fr;

test("téléphone : envoyer le lien, menu fixe, accessibilité", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.addInitScript(() => { Object.defineProperty(navigator, "share", { configurable: true, value: async (d: ShareData) => { (window as unknown as { shared: string }).shared = d.url!; } }); });
  await page.goto("/");
  await page.locator(".hero-side").getByRole("button", { name: t.send }).tap();
  expect(await page.evaluate(() => (window as unknown as { shared: string }).shared)).toBe("http://127.0.0.1:8766/");
  await expect(page.getByRole("link", { name: t.cta })).toBeVisible();
  await page.evaluate(() => scrollTo({ top: 3000, behavior: "instant" }));
  await page.getByRole("button", { name: t.menu }).tap();
  await expect(page.locator("header .btn.small")).toBeInViewport({ ratio: 1 });
  expect((await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze()).violations).toEqual([]);
  await page.getByRole("link", { name: "Questions", exact: true }).tap();
  await expect(page.getByRole("heading", { name: t.faqTitle })).toBeInViewport();
  const h = (await page.locator("#questions h2").boundingBox())!, bar = (await page.locator("header").boundingBox())!;
  expect(h.y).toBeGreaterThanOrEqual(bar.y + bar.height);
});

test("téléphone : sans partage, le lien est copié", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.addInitScript(() => Object.defineProperty(navigator, "share", { configurable: true, value: undefined }));
  await page.goto("/");
  await page.locator(".hero-side").getByRole("button", { name: t.send }).tap();
  await expect(page.locator(".hero-side .send p")).toHaveText(t.sent);
});

test("téléphone : choisir une marque ou un clip change ce qu'on voit", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  const brand = page.locator("#decks").getByRole("button", { name: "AJAZZ" });
  await brand.evaluate((e) => scrollTo({ top: e.getBoundingClientRect().top + scrollY - 200, behavior: "instant" }));
  await brand.tap();
  await expect(page.locator('.decks-pics img[data-on="true"]')).toBeInViewport({ ratio: 0.85 }); // l’image dépasse exprès : 112 % de la largeur
  for (const x of t.appTabs) {
    await page.getByRole("tab", { name: x.title }).tap();
    await expect(page.locator(".clip video")).toHaveAttribute("src", `assets/app/${x.id}-fr-m.mp4`);
    await expect(page.locator(".app-text")).toHaveText(x.text);
    await expect(page.locator(".app-text")).toBeVisible();
  }
});

test("téléphone : tout tient et se touche, de 320 à 430 px", async ({ page, request }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  for (const lang of ["fr", "en"]) {
    await page.goto("/");
    await page.evaluate((l) => localStorage.setItem("novydeck:lang", l), lang);
    for (const width of [320, 360, 390, 430]) {
      await page.setViewportSize({ width, height: 740 });
      await page.reload();
      await expect(page.locator("html")).toHaveAttribute("lang", lang);
      const at = `${lang} ${width}px`;
      expect(await page.evaluate(() => document.documentElement.scrollWidth), at).toBeLessThanOrEqual(width);
      expect(await page.evaluate(() => [...document.querySelectorAll("button, a.btn, header a, summary, footer a")].filter((e) => { const r = e.getBoundingClientRect(); return r.width && !e.closest(".deck-keys") && (r.width < 43.5 || r.height < 40); }).map((e) => e.textContent)), at).toEqual([]);
      expect(await page.evaluate(() => [...document.querySelectorAll("h1,h2,h3,p,strong,dt,dd,li,.btn,.brand")].filter((e) => { const r = e.getBoundingClientRect(); return r.width && !e.closest(".keys-row, .app-tabs, .deck-keys, .sr") && (e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0 || r.right > innerWidth + 1); }).map((e) => e.textContent)), at).toEqual([]);
    }
    for (const x of t.appTabs) for (const ext of ["mp4", "webp"]) expect((await request.get(`/assets/app/${x.id}-${lang}-m.${ext}`)).status()).toBe(200);
  }
});
