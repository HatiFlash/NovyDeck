import { expect, test } from "@playwright/test";

const code = process.env.NEXT_PUBLIC_GOATCOUNTER ?? "hatiflash";

test("statistiques : rien sans code, visites et clics avec", async ({ page }) => {
  await page.route("https://api.github.com/**", (r) => r.fulfill({ json: {} }));
  await page.route("https://github.com/**", (r) => r.fulfill({ body: "" }));
  await page.route("https://gc.zgo.at/**", (r) => r.fulfill({ contentType: "text/javascript", body: "window.hits=[];window.goatcounter={count:(o)=>window.hits.push(o.path)}" }));
  await page.goto("/");
  const script = page.locator("script[data-goatcounter]");
  if (!code) { await page.waitForLoadState("networkidle"); await expect(script).toHaveCount(0); return; }
  await expect(script).toHaveAttribute("data-goatcounter", `https://${code}.goatcounter.com/count`);
  await page.waitForFunction(() => "hits" in window);
  await page.evaluate(() => document.addEventListener("click", (e) => { if ((e.target as Element).closest("a")) e.preventDefault(); }));
  for (const s of ["header .btn.small", ".hero-side a.btn", ".end a.btn", "header .gh", ".film > button"]) await page.locator(s).click();
  await page.locator(".hero-side .send button").evaluate((e) => (e as HTMLElement).click());
  await page.locator(".faq summary").first().click();
  expect(await page.evaluate(() => (window as unknown as { hits: string[] }).hits)).toEqual(["clic-telecharger-menu", "clic-telecharger-accueil", "clic-telecharger-fin", "clic-github", "clic-film", "clic-envoyer-lien"]);
});
