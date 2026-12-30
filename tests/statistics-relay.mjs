// Statistiques : ce que le relais accepte et garde, puis ce que le tableau de bord en fait.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import relay, { Statistics } from '../tools/report-relay/worker.js';
import { dashboard } from '../tools/dashboard/server.mjs';
import { deckName } from '../tools/report-relay/statistics.js';
import { github, kind, site, users } from '../tools/dashboard/sources.mjs';

// Chaque deck du catalogue garde son nom.
const catalog = readFileSync(new URL('../src/devices/catalog.rs', import.meta.url), 'utf8');
const models = [...catalog.slice(catalog.indexOf('pub const MODELS')).matchAll(/"[a-z0-9_]+",\s*"([^"\n]+)"/g)].map(match => match[1]);
assert.ok(models.length > 30, `${models.length} modèles lus`);
for (const name of models) assert.equal(deckName(name), name);

// Même stockage que Cloudflare, réduit aux trois requêtes utilisées.
const rows = [];
const sql = {
  exec(query, month, deck) {
    if (query.startsWith('INSERT')) {
      const row = rows.find(item => item.month === month && item.deck === deck);
      if (row) row.count++;
      else rows.push({ month, deck, count: 1 });
    }
    return { toArray: () => rows.filter(row => !query.includes('WHERE') || row.month === month).map(row => ({ ...row })) };
  },
};
const totals = new Statistics({ storage: { sql } });
let limited = false;
const env = {
  STATS_KEY: 'bonne-cle',
  LIMITER: { limit: async () => ({ success: !limited }) },
  STATISTICS: { idFromName: name => name, get: () => ({ fetch: (url, options) => totals.fetch(new Request(url, options)) }) },
};
const ask = (method, path, { body, key } = {}) =>
  relay.fetch(new Request(`https://relais.test${path}`, { method, body, headers: { 'CF-Connecting-IP': '203.0.113.7', ...(key && { Authorization: `Bearer ${key}` }) } }), env);
const send = data => ask('POST', '/compte', { body: JSON.stringify(data) });

const month = new Date().toISOString().slice(0, 7);
assert.equal((await send({ format: 1, deck: 'FIFINE D6' })).status, 200);
await send({ format: 1, deck: 'FIFINE D6', nom: 'Camille', ip: '203.0.113.7' });
await send({ format: 1, deck: '' });
await send({ format: 1, deck: '<img src=x>' });
assert.deepEqual(rows, [
  { month, deck: 'FIFINE D6', count: 2 },
  { month, deck: 'Aucun deck branché', count: 1 },
  { month, deck: 'Autre modèle', count: 1 },
], 'des totaux, et rien sur la personne');
for (const bad of ['{', '{}', '[]', 'null', '{"format":1}', JSON.stringify({ format: 1, deck: 'a'.repeat(2000) })]) {
  assert.equal((await ask('POST', '/compte', { body: bad })).status, 400, bad.slice(0, 20));
}
for (let i = 0; i < 200; i++) await send({ format: 1, deck: `Inventé ${i}` });
assert.ok(rows.length <= 151, 'des noms inventés ne remplissent pas le stockage');

assert.equal((await ask('GET', '/statistiques')).status, 401);
assert.equal((await ask('GET', '/statistiques', { key: 'mauvaise' })).status, 401);
const read = await ask('GET', '/statistiques', { key: 'bonne-cle' });
assert.equal(read.status, 200);
assert.equal((await read.json()).totals[0].count, 2);
limited = true;
assert.equal((await send({ format: 1, deck: 'FIFINE D6' })).status, 429);
limited = false;
delete env.STATS_KEY;
assert.equal((await ask('GET', '/statistiques', { key: 'undefined' })).status, 401, 'sans clé posée, rien ne sort');

// Tableau de bord : les trois services sont simulés.
const real = globalThis.fetch, now = Date.parse('2026-12-30T10:00:00Z'), urls = [];
let down = false;
const issue = (number, more = {}) => ({ number, title: `n° ${number}`, html_url: 'https://github.com/x', state: 'open', labels: [{ name: 'hardware' }], created_at: '2026-12-01T00:00:00Z', closed_at: null, comments: 0, ...more });
globalThis.fetch = async (url, options) => {
  url = String(url);
  if (url.startsWith('http://127.0.0.1')) return real(url, options);
  urls.push([url, options.headers.Authorization]);
  if (down) return new Response('', { status: 500 });
  const reply = url.includes('/stats/hits') ? { hits: [
    { path: '/', count: 12, event: false, stats: [{ day: '2026-12-29', daily: 5 }, { day: '2026-12-30', daily: 7 }] },
    { path: 'clic', title: 'Clic', count: 4, event: true, stats: [{ day: '2026-12-30', daily: 4 }] },
  ] }
    : url.includes('goatcounter') ? { stats: [{ name: '', count: 3 }] }
      : url.includes('workers.dev') ? { totals: [{ month: '2026-12', deck: 'A', count: 1 }, { month: '2026-12', deck: 'B', count: 4 }] }
        : url.includes('novydeck-plugins/issues') ? []
          : url.includes('/issues') ? [issue(1), issue(2, { pull_request: {} })]
            : url.includes('/releases') ? [{ tag_name: 'v1', assets: [{ name: 'N-Setup.exe', download_count: 8 }, { name: 'N-Setup.exe.sha256', download_count: 3 }, { name: 'N-Setup.exe.sig', download_count: 50 }] }, { tag_name: 'v0', assets: [{ name: 'N-Setup.exe', download_count: 2 }, { name: 'N-Setup.exe.sha256', download_count: 4 }] }]
              : { stargazers_count: 6 };
  return Response.json(reply);
};
const visits = await site(30, { GOATCOUNTER_TOKEN: 'jeton' }, now);
assert.equal(visits.visits, 12, 'un clic n’est pas une visite');
assert.equal(visits.daily.length, 30);
assert.deepEqual(visits.daily.at(-1), { day: '2026-12-30', count: 7 });
assert.deepEqual(visits.clicks, [{ name: 'Clic', count: 4 }]);
assert.ok(urls[0][0].includes('start=2026-12-01T00:00:00Z&end=2026-12-30T23:59:59Z'));
assert.ok(urls[1][0].includes('start=2026-11-01T00:00:00Z&end=2026-11-30T23:59:59Z'), 'période d’avant');
const counted = await users({ STATS_KEY: 'k' }, now);
assert.equal(counted.months.length, 12);
assert.deepEqual([counted.months[0].month, counted.months.at(-1).count, counted.months.at(-1).decks[0].name], ['2026-01', 5, 'B']);
const state = await github({});
assert.deepEqual([state.issues.length, state.stars, state.releases[0].count, state.issues[0].kind], [1, 6, 8, 'Matériel']);
assert.deepEqual(state.releases.map(r => r.manual), [5, 0], 'installateur sans fichier de contrôle, jamais négatif');
assert.equal(kind(['demande-plugin']), 'Plugin demandé');

const start = async settings => {
  const server = dashboard(settings).listen(0, '127.0.0.1');
  await once(server, 'listening');
  const home = `http://127.0.0.1:${server.address().port}`;
  return { server, get: (path, key) => fetch(home + path, { headers: key ? { Authorization: `Basic ${Buffer.from(key).toString('base64')}` } : {} }) };
};
const error = console.error;
console.error = () => {};
const locked = await start({ DASHBOARD_PASSWORD: 'secret', GOATCOUNTER_TOKEN: 'jeton-cache' });
assert.equal((await locked.get('/data')).status, 401);
assert.equal((await locked.get('/', 'novydeck:faux')).status, 401);
assert.equal((await locked.get('/', 'novydeck:secret')).status, 200);
const page = await (await locked.get('/data?days=30', 'novydeck:secret')).text();
assert.ok(!page.includes('jeton-cache') && page.includes('"missing":"STATS_KEY"'), 'les clés ne sortent pas');
assert.equal((await locked.get('/../.env', 'novydeck:secret')).status, 404);
assert.equal((await locked.get('/constructor', 'novydeck:secret')).status, 404);
locked.server.close();
down = true;
const broken = await start({ STATS_KEY: 'k' });
const partial = await (await broken.get('/data')).json();
assert.equal(partial.users.error, 'réponse 500');
broken.server.close();
console.error = error;
console.log('Statistiques : relais et tableau de bord vérifiés.');
