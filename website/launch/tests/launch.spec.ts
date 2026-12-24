import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { BRANDS, COPY, LATEST, type Locale } from "../src/components/content";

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
    await page.route("https://api.github.com/**", (route) => route.fulfill({ json: {} })); // GitHub limite les appels répétés
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/");
    if (lang === "en") await page.getByRole("button", { name: "EN, Switch to English" }).click();
    const t = COPY[lang];
    await expect(page.locator("html")).toHaveAttribute("lang", lang);
    await expect(page.locator("h1")).toHaveText(t.h1);
    for (const h of [t.decksTitle, t.keysTitle, t.verbsTitle, t.appTitle, t.workTitle, t.iconsTitle, t.allTitle, t.filmTitle, t.faqTitle, t.endTitle]) await expect(page.getByRole("heading", { name: h, exact: true })).toHaveCount(1);
    await expect(page.getByRole("link", { name: t.cta })).toHaveAttribute("href", /\/NovyDeck\/releases\/(latest|download\/v[\d.]+\/NovyDeck-[\d.]+-Setup\.exe)$/);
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
    expect(await page.evaluate(() => [...document.querySelectorAll("h1,h2,h3,p,a,button,dt,dd,li")].filter((e) => { const r = e.getBoundingClientRect(); return r.width && !e.closest(innerWidth > 600 ? ".deck-keys" : ".deck-keys, .keys-row, .app-tabs") && (r.right > innerWidth + 1 || r.left < -1); }).map((e) => e.textContent)), `${width}px`).toEqual([]);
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

test("touches à 2 fonctions : états, plus et moins, court et long", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  const t = COPY.fr, key = (n: number) => page.locator("#touches .key").nth(n);
  await key(0).click();
  await expect(key(0)).toHaveAccessibleName("Micro : Micro coupé");
  await key(0).press("Enter");
  await expect(key(0)).toHaveAccessibleName("Micro : Micro ouvert");
  await expect(key(1)).toHaveAccessibleName(`Volume : 40 %, ${t.oneKey.up}`);
  await key(1).click({ delay: 1000 });
  const v = Number((await key(1).getAttribute("aria-label"))!.match(/\d+/)![0]);
  expect(v).toBeGreaterThan(45);
  await key(1).click();
  await expect(key(1)).toHaveAccessibleName(`Volume : ${v} %, ${t.oneKey.down}`);
  await key(1).focus();
  await page.keyboard.down("Space"); await page.waitForTimeout(900); await page.keyboard.up("Space");
  expect(Number((await key(1).getAttribute("aria-label"))!.match(/\d+/)![0])).toBeLessThan(v);
  const now = page.locator('.keys-two [data-now="true"] dd');
  for (const [, name, short, long] of t.longKey.items) {
    await page.getByRole("group", { name: t.longKey.title }).getByRole("button", { name }).click();
    await key(2).click(); await expect(now).toHaveText(short);
    await key(2).click({ delay: 750 }); await expect(now).toHaveText(long);
    expect((await new AxeBuilder({ page }).include("#touches").analyze()).violations).toEqual([]);
  }
});

test("fonctions incluses : la visite avance seule, puis s'arrête au premier choix", async ({ page }) => {
  await page.goto("/");
  const t = COPY.fr, all = page.locator("#inclus"), keys = all.locator(".all-deck button");
  await expect(keys).toHaveCount(t.all.length);
  await keys.nth(9).scrollIntoViewIfNeeded();
  await expect(all.getByRole("heading", { name: t.all[1][0], includeHidden: true })).toBeVisible({ timeout: 8000 });
  await keys.nth(12).click();
  await page.waitForTimeout(3800);
  await expect(keys.nth(12)).toHaveAttribute("aria-pressed", "true");
  await expect(all.locator(".all-says")).toContainText(t.all[12][1]);
});

test("comparatif : ouvertures au temps mesuré, NovyDeck à gauche et FIFINE à droite", async ({ page }) => {
  await page.goto("/");
  const race = page.locator(".race"), [novy, fifine] = [race.locator('[data-app="novy"]'), race.locator('[data-app="fifine"]')];
  await race.scrollIntoViewIfNeeded();
  await expect(fifine).toHaveAttribute("data-open", "true", { timeout: 8000 });
  await page.getByRole("button", { name: COPY.fr.vsOpen.replay }).click();
  await expect(novy).toHaveAttribute("data-open", "true", { timeout: 2000 });
  await expect(fifine).toHaveAttribute("data-open", "false");
  await expect(fifine).toHaveAttribute("data-open", "true", { timeout: 4000 });
  await expect(page.getByRole("columnheader")).toHaveText(["NovyDeck", "FIFINE"]);
  for (const [n, [, who]] of COPY.fr.vsRows.entries()) {
    const cells = page.locator(".duel tbody tr").nth(n).getByRole("cell");
    await expect(cells.nth(0)).toHaveAttribute("data-has", String(who !== "fifine"));
    await expect(cells.nth(1)).toHaveAttribute("data-has", String(who !== "novy"));
  }
});

test("les nombres sont écrits en chiffres et chaque clip existe", async ({ request }) => {
  const words = /\b(deux|trois|quatre|cinq|six|sept|huit|neuf|dix|douze|quinze|zéro|two|three|four|five|six|seven|eight|nine|ten|fifteen|zero)\b/i;
  for (const lang of ["fr", "en"] as Locale[]) {
    expect(JSON.stringify(COPY[lang]).match(words)).toBeNull();
    for (const { id } of COPY[lang].appTabs) for (const ext of ["mp4", "webp"]) expect((await request.get(`/assets/app/${id}-${lang}.${ext}`)).status(), id).toBe(200);
  }
});

test("accueil : les decks se relaient, puis s'arrêtent dès qu'on choisit", async ({ page }) => {
  test.setTimeout(90_000);
  await page.goto("/");
  await expect(page.locator(".hero-deck")).toHaveAttribute("data-live", "true", { timeout: 30_000 });
  await page.mouse.move(30, 420); // souris posée à côté des touches : le relais continue
  const pick = page.getByRole("group", { name: COPY.fr.deckPick }), on = pick.locator('[aria-pressed="true"]');
  for (const b of [BRANDS[1], BRANDS[2]]) await expect(on).toHaveText(b.name, { timeout: 15_000 });
  const keys = page.getByRole("group", { name: COPY.fr.deckGroup }).getByRole("button");
  for (const [name, n] of [["AJAZZ", 15], ["Mirabox", 6], ["Elgato", 32], ["FIFINE", 15]] as const) {
    await pick.getByRole("button", { name }).click();
    await expect(keys).toHaveCount(n);
  }
  await page.waitForTimeout(6000);
  await expect(on).toHaveText("FIFINE");
});

test("bouton GitHub : étoiles à jour, visible partout, repli si l'API ne répond pas", async ({ page }) => {
  await page.route("https://api.github.com/**", (route) => route.fulfill({ json: { stargazers_count: 1234 } }));
  const star = page.locator("header .gh");
  for (const width of [320, 390, 860, 1024, 1440]) {
    await page.setViewportSize({ width, height: 800 });
    await page.goto("/");
    await expect(star).toContainText("1,2 k");
    await expect(star).toBeInViewport({ ratio: 1 });
    expect((await page.locator("header").boundingBox())!.height, `en-tête sur 1 ligne à ${width} px`).toBeLessThan(100);
  }
  await expect(star).toHaveAttribute("href", "https://github.com/HatiFlash/NovyDeck");
  await expect(star).toHaveAccessibleName("NovyDeck sur GitHub, 1234 étoiles");
  await page.route("https://api.github.com/**", (route) => route.abort());
  await page.evaluate(() => localStorage.clear());
  await page.goto("/");
  await expect(star).toHaveText(/^(GitHub|★ [\d.,]+( k)?)$/);
});

test("télécharger : toujours l'installateur de la dernière version", async ({ page }) => {
  const url = "https://github.com/HatiFlash/NovyDeck/releases/download/v9.8.7/NovyDeck-9.8.7-Setup.exe";
  const answer = { tag_name: "v9.8.7", assets: [{ name: "NovyDeck-9.8.7-Setup.exe.sha256", browser_download_url: `${url}.sha256` }, { name: "NovyDeck-9.8.7-Setup.exe", browser_download_url: url }] };
  await page.route("https://api.github.com/**", (route) => (route.request().url().endsWith("/releases/latest") ? route.fulfill({ json: answer }) : route.abort()));
  await page.goto("/");
  const links = page.locator("a.btn");
  await expect(links).toHaveCount(3);
  for (const link of await links.all()) await expect(link).toHaveAttribute("href", url);
  await expect(page.locator(".hero-side small")).toContainText("9.8.7");
  await page.unroute("https://api.github.com/**");
  await page.route("https://api.github.com/**", (route) => route.fulfill({ status: 403, json: {} }));
  await page.evaluate(() => localStorage.clear());
  await page.goto("/");
  await page.waitForLoadState("networkidle");
  for (const link of await links.all()) await expect(link).toHaveAttribute("href", LATEST);
});
