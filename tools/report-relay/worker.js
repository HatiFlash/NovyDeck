// Relais des rapports de diagnostic : reçoit un rapport de NovyDeck et crée une demande GitHub.
// Le secret (clé de l'application GitHub) reste ici, jamais dans NovyDeck.
// Tout ce qui arrive vient d'un inconnu : tailles bornées, mise en forme GitHub neutralisée.
import { PER_CALL, ask, listed, record, voterMark, wishes } from './plugins.js';
import { allowed, count, deckName, totals } from './statistics.js';

export { Statistics } from './statistics.js';

const REPO = 'HatiFlash/NovyDeck';
const OWNER = 'HatiFlash';
const API = 'https://api.github.com';
const LABEL = 'rapport-auto';
const MAX_BYTES = 1_500_000;
const PER_DAY = 60;
const BODY = 60_000;
const COMMENTS = 7;

const text = (value, max) =>
  (typeof value === 'string' ? value : '')
    .replace(/[\u0000-\u0008\u000b-\u001f\u007f\u202a-\u202e\u2066-\u2069]/g, '')
    .slice(0, max);
// Sur une ligne, sans mention, lien, balise ni tableau cassé.
export const plain = (value, max) =>
  text(value, max)
    .replace(/\s+/g, ' ')
    .replace(/[\\`*_~[\]<>|!]/g, ' ')
    .replace(/&/g, '＆')
    .replace(/@/g, '@\u200b')
    .replace(/#/g, '#\u200b')
    .replace(/:\/\//g, ':\u200b//')
    .replace(/www\./gi, 'www\u200b.')
    .trim();
// Bloc de code que son contenu ne peut pas refermer.
export const block = value => `~~~~~~~~text\n${value.replace(/~{8,}/g, '~~~')}\n~~~~~~~~`;
const list = (value, max) => (Array.isArray(value) ? value.slice(0, max) : []);

const ICONS = { OK: '✅', 'réparé': '🔧', 'limite du deck': 'ℹ️', 'PROBLÈME': '❌', 'passé': '⏭️' };

export function render(data) {
  if (data?.format !== 1 || !plain(data.deck, 120)) return null;
  const deck = plain(data.deck, 120);
  const rows = list(data.checks, 30).map(row => {
    const [name, outcome, detail] = list(row, 3);
    const result = plain(outcome, 40);
    return `| ${plain(name, 60)} | ${ICONS[result] ?? '▫️'} ${result} | ${plain(detail, 300)} |`;
  });
  const problems = rows.filter(row => row.includes(ICONS['PROBLÈME'])).length;
  const state = data.solved === true ? 'réglé par le diagnostic' : 'à corriger';
  const report = text(data.report, 400_000).replace(/\t/g, '  ');
  let body = [
    `**Deck :** ${deck}`,
    `**Détecté :** ${plain(data.detected, 120) || 'aucun'}`,
    `**USB :** ${plain(data.usb, 160) || 'inconnu'}`,
    `**NovyDeck :** ${plain(data.version, 20)} · Windows ${plain(data.windows, 20)}`,
    `**Pseudo laissé :** ${plain(data.contact, 60) || 'aucun'}`,
    '',
    '| Contrôle | Résultat | Détail |',
    '| --- | --- | --- |',
    ...rows,
    '',
  ].join('\n');
  const problem = text(data.problem, 4000).trim();
  if (problem) body += `\n**Ce que voit l’utilisateur**\n${block(problem)}\n`;
  const findings = list(data.findings, 60).map(line => text(line, 300).replace(/\s+/g, ' '));
  if (findings.length) body += `\n**Constats**\n${block(findings.join('\n'))}\n`;
  body += `\n**Correction à reprendre dans le catalogue**\n${block(text(data.fix, 4000) || 'aucune')}\n`;
  const footer = '\n_Envoyé depuis le diagnostic de NovyDeck, sans compte GitHub._';
  const room = BODY - body.length - footer.length - 200;
  body += `\n<details><summary>Rapport complet</summary>\n\n${block(report.slice(0, room))}\n</details>\n${footer}`;
  const rest = [];
  for (let at = room; at < report.length && rest.length < COMMENTS; at += BODY) {
    rest.push(`<details><summary>Suite du rapport</summary>\n\n${block(report.slice(at, at + BODY))}\n</details>`);
  }
  const count = problems ? `, ${problems} problème${problems > 1 ? 's' : ''}` : '';
  return { title: `[Hardware] ${deck} : ${state}${count}`, body, rest };
}

// --- Connexion à GitHub en tant qu'application ---

const base64url = bytes =>
  btoa(String.fromCharCode(...new Uint8Array(bytes)))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '');
const der = (tag, content) => {
  const n = content.length;
  const size = n < 128 ? [n] : n < 256 ? [0x81, n] : [0x82, n >> 8, n & 255];
  return [tag, ...size, ...content];
};
// GitHub fournit une clé PKCS#1 ; Web Crypto ne lit que PKCS#8, qui n'en est qu'une enveloppe.
export function keyBytes(pem) {
  const raw = Array.from(atob(pem.replace(/-----[^-]+-----|\s|\\n/g, '')), c => c.charCodeAt(0));
  if (!pem.includes('BEGIN RSA PRIVATE KEY')) return new Uint8Array(raw);
  const rsa = [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
  return new Uint8Array(der(0x30, [0x02, 0x01, 0x00, ...rsa, ...der(0x04, raw)]));
}
export async function appToken(id, pem, now) {
  const part = value => base64url(new TextEncoder().encode(JSON.stringify(value)));
  const head = `${part({ alg: 'RS256', typ: 'JWT' })}.${part({ iat: now - 60, exp: now + 540, iss: String(id) })}`;
  const algorithm = { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' };
  const key = await crypto.subtle.importKey('pkcs8', keyBytes(pem), algorithm, false, ['sign']);
  return `${head}.${base64url(await crypto.subtle.sign(algorithm, key, new TextEncoder().encode(head)))}`;
}
async function github(token, path, body, method = body === undefined ? 'GET' : 'POST') {
  const response = await fetch(API + path, {
    method,
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: 'application/vnd.github+json',
      'User-Agent': 'novydeck-report-relay',
      'X-GitHub-Api-Version': '2022-11-28',
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok) throw new Error(`GitHub ${response.status} sur ${path.split('?')[0]}`);
  return response.json();
}
let cached = { token: '', until: 0 };
async function installationToken(env) {
  const now = Math.floor(Date.now() / 1000);
  if (cached.until > now) return cached.token;
  const app = await appToken(env.GITHUB_APP_ID, env.GITHUB_APP_KEY, now);
  const { id } = await github(app, `/repos/${REPO}/installation`);
  const { token } = await github(app, `/app/installations/${id}/access_tokens`, {
    repositories: [REPO.split('/')[1]],
    permissions: { issues: 'write' },
  });
  cached = { token, until: now + 3000 };
  return token;
}

const answer = (status, value) =>
  new Response(JSON.stringify(value), {
    status,
    headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store' },
  });

// Lit au plus MAX_BYTES, même si la taille annoncée est fausse.
async function read(request) {
  const reader = request.body?.getReader();
  if (!reader) return null;
  const parts = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > MAX_BYTES) {
      await reader.cancel();
      return null;
    }
    parts.push(value);
  }
  return new Blob(parts).text();
}

// Liste des demandes de plugins, gardée cinq minutes pour ménager GitHub.
let listing = { requests: [], until: 0 };
async function plugins(request, env) {
  let asks = null;
  let voter = '';
  if (request.method === 'POST') {
    const raw = await read(request);
    if (raw === null) return answer(413, { error: 'demande trop lourde' });
    try {
      const data = JSON.parse(raw);
      voter = data?.voter;
      asks = data?.format === 1 ? list(data.requests, PER_CALL).map(value => ask(value, { plain, text })) : [];
    } catch {
      asks = [];
    }
    // Code anonyme du PC, sans lequel une voix pourrait être comptée plusieurs fois.
    if (typeof voter !== 'string' || !/^[0-9a-f]{64}$/.test(voter)) return answer(400, { error: 'code absent' });
    if (!asks.length || asks.includes(null)) return answer(400, { error: 'demande illisible' });
  } else if (listing.until > Date.now()) {
    return answer(200, { requests: listing.requests });
  }
  try {
    const token = await installationToken(env);
    const api = (...args) => github(token, ...args);
    if (asks) {
      const requests = await record(api, REPO, OWNER, asks, block, salt => voterMark(env.GITHUB_APP_KEY, salt, voter));
      listing.until = 0;
      return requests.every(value => value === null) ? answer(429, { error: 'trop de demandes' }) : answer(200, { requests });
    }
    listing = { requests: listed(await wishes(api, REPO)), until: Date.now() + 300_000 };
    return answer(200, { requests: listing.requests });
  } catch (error) {
    console.error(error.message);
    return answer(502, { error: 'GitHub indisponible' });
  }
}

// « Un utilisateur de plus » et le modèle de son deck ; tout autre champ est ignoré.
async function counting(request, env) {
  try {
    const raw = await read(request);
    const data = raw && raw.length < 1000 ? JSON.parse(raw) : null;
    if (data?.format !== 1 || typeof data.deck !== 'string') return answer(400, { error: 'illisible' });
    const done = await count(env, deckName(data.deck));
    return done.ok ? answer(200, { ok: true }) : answer(502, { error: 'indisponible' });
  } catch (error) {
    if (error instanceof SyntaxError) return answer(400, { error: 'illisible' });
    console.error(error.message);
    return answer(502, { error: 'indisponible' });
  }
}
async function figures(request, env) {
  if (!(await allowed(request, env))) return answer(401, { error: 'clé absente ou fausse' });
  try {
    return answer(200, await totals(env));
  } catch (error) {
    console.error(error.message);
    return answer(502, { error: 'indisponible' });
  }
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const wishing = url.pathname === '/plugins' && ['GET', 'POST'].includes(request.method);
    const checking = request.method === 'GET' && url.pathname === '/etat';
    const adding = request.method === 'POST' && url.pathname === '/compte';
    const reading = request.method === 'GET' && url.pathname === '/statistiques';
    if (!wishing && !checking && !adding && !reading && (request.method !== 'POST' || url.pathname !== '/report')) return answer(404, { error: 'inconnu' });
    // L'adresse IP sert à limiter les envois ; elle n'est ni enregistrée ni transmise.
    const ip = request.headers.get('CF-Connecting-IP') ?? 'inconnue';
    if (env.LIMITER && !(await env.LIMITER.limit({ key: ip })).success) return answer(429, { error: 'trop de rapports' });
    if (adding) return counting(request, env);
    if (reading) return figures(request, env);
    if (wishing) return plugins(request, env);
    if (checking) {
      // Vérifie la connexion à GitHub sans rien créer.
      try {
        await installationToken(env);
        return answer(200, { ok: true });
      } catch (error) {
        console.error(error.message);
        return answer(502, { ok: false });
      }
    }
    const raw = await read(request);
    if (raw === null) return answer(413, { error: 'rapport trop lourd' });
    let issue = null;
    try {
      issue = render(JSON.parse(raw));
    } catch {
      issue = null;
    }
    if (!issue) return answer(400, { error: 'rapport illisible' });
    try {
      const token = await installationToken(env);
      const day = new Date(Date.now() - 86_400_000).toISOString();
      const recent = await github(
        token,
        `/repos/${REPO}/issues?labels=${LABEL}&state=all&sort=created&direction=desc&per_page=100`,
      );
      if (recent.filter(item => item.created_at > day).length >= PER_DAY) return answer(429, { error: 'trop de rapports' });
      const created = await github(token, `/repos/${REPO}/issues`, {
        title: issue.title,
        body: issue.body,
        labels: ['hardware', LABEL],
        assignees: [OWNER],
      });
      for (const body of issue.rest) {
        // La demande existe déjà : une suite manquante ne doit pas faire renvoyer le rapport.
        await github(token, `/repos/${REPO}/issues/${created.number}/comments`, { body }).catch(e => console.error(e.message));
      }
      return answer(201, { url: created.html_url });
    } catch (error) {
      console.error(error.message);
      return answer(502, { error: 'GitHub indisponible' });
    }
  },
};
