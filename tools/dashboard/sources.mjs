// Lit les trois sources et n'en garde que ce que la page affiche. Les clés restent dans ce programme.
const DAY = 86_400_000;
export const REPOS = ['HatiFlash/NovyDeck', 'HatiFlash/novydeck-plugins'];
const GOAT = 'https://hatiflash.goatcounter.com/api/v0';
const RELAY = 'https://novydeck-rapports.novydeck.workers.dev/statistiques';

export class Unset extends Error {}
const iso = time => new Date(time).toISOString().slice(0, 10);

async function json(url, token) {
  const headers = { Accept: 'application/json', 'User-Agent': 'novydeck-dashboard' };
  if (token) headers.Authorization = `Bearer ${token}`;
  const reply = await fetch(url, { headers, signal: AbortSignal.timeout(20_000), redirect: 'error' });
  if (reply.status === 401) throw Error('clé refusée');
  if (reply.status === 403 || reply.status === 429) throw Error('accès refusé ou trop de lectures');
  if (!reply.ok) throw Error(`réponse ${reply.status}`);
  return reply.json();
}

// Les clics suivis sont des « événements » : ils ne comptent pas comme des visites.
export async function site(days, env, now = Date.now()) {
  if (!env.GOATCOUNTER_TOKEN) throw new Unset('GOATCOUNTER_TOKEN');
  const first = Date.parse(iso(now)) - (days - 1) * DAY;
  const range = (from, to) =>
    `start=${iso(from)}T00:00:00Z&end=${iso(to)}T23:59:59Z`;
  const get = path => json(`${GOAT}/stats/${path}`, env.GOATCOUNTER_TOKEN);
  // L'une après l'autre : GoatCounter limite les lectures simultanées.
  const current = await get(`hits?daily=true&limit=100&${range(first, now)}`);
  const before = await get(`hits?daily=true&limit=100&${range(first - days * DAY, first - DAY)}`);
  const sources = await get(`toprefs?limit=6&${range(first, now)}`);
  const countries = await get(`locations?limit=6&${range(first, now)}`);
  const pages = list => (list.hits ?? []).filter(hit => !hit.event);
  const sum = list => list.reduce((total, hit) => total + hit.count, 0);
  const daily = new Map(Array.from({ length: days }, (_, i) => [iso(first + i * DAY), 0]));
  for (const hit of pages(current)) {
    for (const { day, daily: count } of hit.stats ?? []) if (daily.has(day)) daily.set(day, daily.get(day) + count);
  }
  const names = (list, empty) => (list.stats ?? []).map(({ name, count }) => ({ name: name || empty, count }));
  return {
    visits: sum(pages(current)),
    before: sum(pages(before)),
    daily: [...daily].map(([day, count]) => ({ day, count })),
    clicks: (current.hits ?? []).filter(hit => hit.event).map(hit => ({ name: hit.title || hit.path, count: hit.count })),
    sources: names(sources, 'Accès direct'),
    countries: names(countries, 'Inconnu'),
  };
}

export async function users(env, now = Date.now()) {
  if (!env.STATS_KEY) throw new Unset('STATS_KEY');
  const { totals } = await json(RELAY, env.STATS_KEY);
  const date = new Date(`${iso(now).slice(0, 7)}-01T00:00:00Z`);
  const months = [];
  for (let i = 0; i < 12; i++) {
    const month = iso(date).slice(0, 7);
    const decks = totals.filter(row => row.month === month).map(row => ({ name: row.deck, count: row.count }));
    decks.sort((a, b) => b.count - a.count);
    months.unshift({ month, count: decks.reduce((n, deck) => n + deck.count, 0), decks });
    date.setUTCMonth(date.getUTCMonth() - 1);
  }
  return { months };
}

export const kind = labels =>
  labels.includes('demande-plugin') ? 'Plugin demandé' : labels.includes('hardware') ? 'Matériel' : 'Autre';
export async function github(env) {
  const get = path => json(`https://api.github.com/repos/${path}`, env.GITHUB_TOKEN);
  const issues = [];
  for (const repo of REPOS) {
    for (let page = 1; page <= 5; page++) {
      const list = await get(`${repo}/issues?state=all&per_page=100&page=${page}`);
      for (const issue of list.filter(item => !item.pull_request)) {
        issues.push({
          repo: repo.split('/')[1],
          number: issue.number,
          title: issue.title,
          url: issue.html_url,
          open: issue.state === 'open',
          kind: kind(issue.labels.map(label => label.name)),
          created: issue.created_at,
          closed: issue.closed_at,
          comments: issue.comments,
        });
      }
      if (list.length < 100) break;
    }
  }
  const [releases, repo] = [await get(`${REPOS[0]}/releases?per_page=100`), await get(REPOS[0])];
  return {
    issues,
    stars: repo.stargazers_count,
    releases: releases.filter(release => !release.draft).map(release => {
      const sum = end => release.assets.filter(asset => asset.name.endsWith(end)).reduce((n, asset) => n + asset.download_count, 0);
      const count = sum('Setup.exe');
      // Une mise à jour lit aussi le .sha256 ; un clic sur « Télécharger » ne prend que l'installateur.
      return { name: release.tag_name, count, manual: Math.max(0, count - sum('Setup.exe.sha256')) };
    }),
  };
}
