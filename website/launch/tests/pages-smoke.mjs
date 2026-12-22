// Vérifie l'export servi sous /NovyDeck/ : node tests/pages-smoke.mjs http://127.0.0.1:<port>/NovyDeck/
import { chromium } from "playwright";
const url = process.argv[2] || "http://127.0.0.1:8769/NovyDeck/";
const b = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH || undefined, args: ["--enable-unsafe-swiftshader"] });
const p = await b.newPage(), bad = [];
p.on("pageerror", (e) => bad.push(e.message));
p.on("response", (r) => { if (r.status() >= 400) bad.push(`${r.status()} ${r.url()}`); });
await p.goto(url);
await p.waitForSelector('[data-live="true"]', { timeout: 30_000 }).catch(() => bad.push("deck 3D absent"));
await p.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 500) { scrollTo(0, y); await new Promise((r) => setTimeout(r, 60)); } });
await p.waitForTimeout(500);
bad.push(...(await p.evaluate(() => [...document.images].filter((i) => !i.naturalWidth).map((i) => `image vide ${i.src}`))));
await b.close();
console.log(bad.length ? bad.join("\n") : "OK");
process.exit(bad.length ? 1 : 0);
