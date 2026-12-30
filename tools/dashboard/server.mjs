// Tableau de bord de NovyDeck. Node seul, sans rien à installer : node server.mjs
import { createHash, timingSafeEqual } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { fileURLToPath } from 'node:url';
import * as example from './example.mjs';
import { Unset, github, site, users } from './sources.mjs';

const FRESH = 10 * 60_000;
const PERIODS = [30, 90, 365];
const FILES = {
  '/': ['index.html', 'text/html'],
  '/app.js': ['app.js', 'text/javascript'],
  '/style.css': ['style.css', 'text/css'],
};
const hash = text => createHash('sha256').update(text).digest();

export function dashboard(env) {
  const cache = new Map();
  // Une source en panne n'efface pas ses derniers chiffres et ne gêne pas les autres.
  const source = (key, read, sample) => {
    const known = cache.get(key);
    if (known && known.until > Date.now()) return known.reading;
    const reading = (async () => {
      if (env.EXAMPLE === '1' && sample) return { example: true, data: sample() };
      try {
        const result = { data: await read(), at: new Date().toISOString() };
        cache.get(key).last = result;
        return result;
      } catch (error) {
        cache.get(key).until = Date.now() + 60_000;
        if (error instanceof Unset) return { missing: error.message };
        console.error(`${key} : ${error.message}`);
        return { ...known?.last, error: error.message };
      }
    })();
    cache.set(key, { until: Date.now() + FRESH, last: known?.last, reading });
    return reading;
  };
  const allowed = request => {
    if (!env.DASHBOARD_PASSWORD) return true;
    const given = Buffer.from((request.headers.authorization ?? '').replace(/^Basic /, ''), 'base64').toString();
    return timingSafeEqual(hash(given), hash(`novydeck:${env.DASHBOARD_PASSWORD}`));
  };
  return createServer(async (request, response) => {
    const send = (status, type, body, more = {}) => {
      response.writeHead(status, {
        'Content-Type': `${type}; charset=utf-8`,
        'Cache-Control': 'no-store',
        'Referrer-Policy': 'no-referrer',
        'X-Content-Type-Options': 'nosniff',
        'Content-Security-Policy': "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        ...more,
      });
      response.end(body);
    };
    try {
      const url = new URL(request.url, 'http://localhost');
      if (!allowed(request)) return send(401, 'text/plain', 'Mot de passe requis', { 'WWW-Authenticate': 'Basic realm="NovyDeck"' });
      if (request.method !== 'GET') return send(405, 'text/plain', 'Lecture seule');
      if (url.pathname === '/data') {
        const asked = Number(url.searchParams.get('days'));
        const days = PERIODS.includes(asked) ? asked : 30;
        const [a, b, c] = await Promise.all([
          source(`site ${days}`, () => site(days, env), () => example.site(days)),
          source('users', () => users(env), () => example.users()),
          source('github', () => github(env)),
        ]);
        return send(200, 'application/json', JSON.stringify({ days, site: a, users: b, github: c }));
      }
      const file = Object.hasOwn(FILES, url.pathname) && FILES[url.pathname];
      if (!file) return send(404, 'text/plain', 'Page inconnue');
      return send(200, file[1], await readFile(new URL(`public/${file[0]}`, import.meta.url)));
    } catch (error) {
      console.error(error.message);
      return send(500, 'text/plain', 'Erreur');
    }
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const port = Number(process.env.PORT) || 8090;
  dashboard(process.env).listen(port, () => console.log(`Tableau de bord : http://localhost:${port}`));
}
