// Met le relais en ligne : Cloudflare, puis l'application GitHub, puis un contrôle.
// La clé privée passe de GitHub à Cloudflare en mémoire : ni affichée, ni enregistrée.
import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { appToken } from './worker.js';

const REPO = 'HatiFlash/NovyDeck';
const HOME = `https://github.com/${REPO}`;
const here = dirname(fileURLToPath(import.meta.url));
const wait = ms => new Promise(done => setTimeout(done, ms));
const step = text => console.log(`\n=== ${text}`);

function wrangler(args, { input, extra = {}, capture = false } = {}) {
  return new Promise((done, fail) => {
    // Sous Windows, npx est un script : il faut un shell. Tous les arguments sont fixes.
    const child = spawn(`npx --yes wrangler@4 ${args}`, {
      cwd: here,
      shell: true,
      stdio: [input === undefined ? 'inherit' : 'pipe', capture ? 'pipe' : 'inherit', 'inherit'],
      env: { ...process.env, WRANGLER_SEND_METRICS: 'false', ...extra },
    });
    let output = '';
    child.stdout?.on('data', part => (output += part));
    child.on('error', fail);
    child.on('close', code => (code === 0 ? done(output) : fail(new Error(`wrangler ${args} a échoué`))));
    if (input !== undefined) child.stdin.end(input);
  });
}
function open(url) {
  const [command, ...args] =
    process.platform === 'win32' ? ['rundll32', 'url.dll,FileProtocolHandler', url]
      : process.platform === 'darwin' ? ['open', url] : ['xdg-open', url];
  const child = spawn(command, args, { stdio: 'ignore' });
  child.on('error', () => {});
  console.log(`Si la page ne s'ouvre pas : ${url}`);
}

async function deploy() {
  const folder = mkdtempSync(join(tmpdir(), 'novydeck-relais-'));
  const output = join(folder, 'sortie.ndjson');
  try {
    await wrangler('deploy', { extra: { WRANGLER_OUTPUT_FILE_PATH: output } });
    const lines = readFileSync(output, 'utf8').split('\n').filter(Boolean).map(line => JSON.parse(line));
    const url = lines.flatMap(line => line.targets ?? []).find(target => target.includes('.workers.dev'));
    if (!url) throw new Error('Cloudflare n’a pas donné d’adresse au relais');
    return `https://${url.replace(/^https:\/\/|\/$/g, '')}`;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

// GitHub crée l'application depuis un formulaire prérempli, puis revient ici avec un code à usage unique.
function createApp() {
  const state = randomBytes(24).toString('hex');
  return new Promise((done, fail) => {
    const server = createServer(async (request, response) => {
      const url = new URL(request.url, 'http://127.0.0.1');
      const page = (status, html) => {
        response.writeHead(status, { 'Content-Type': 'text/html; charset=utf-8', Connection: 'close' });
        response.end(`<!doctype html><meta charset="utf-8"><title>NovyDeck</title><body style="font:18px system-ui;margin:15vh auto;max-width:32em">${html}`);
      };
      if (url.pathname === '/') {
        const manifest = JSON.stringify({
          name: 'NovyDeck rapports',
          url: HOME,
          description: 'Crée les demandes envoyées depuis le diagnostic de NovyDeck.',
          hook_attributes: { url: HOME, active: false },
          redirect_url: `http://127.0.0.1:${server.address().port}/retour`,
          public: false,
          default_permissions: { issues: 'write' },
          default_events: [],
        }).replace(/&/g, '&amp;').replace(/"/g, '&quot;');
        return page(200, `<form method="post" action="https://github.com/settings/apps/new?state=${state}">
<input type="hidden" name="manifest" value="${manifest}"><p>Ouverture de GitHub…</p><button>Continuer</button></form>
<script>document.forms[0].submit()</script>`);
      }
      const code = url.searchParams.get('code') ?? '';
      if (url.pathname !== '/retour' || url.searchParams.get('state') !== state || !/^[\w-]+$/.test(code)) {
        return page(404, '<p>Page inconnue.</p>');
      }
      try {
        const reply = await fetch(`https://api.github.com/app-manifests/${code}/conversions`, {
          method: 'POST',
          headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'novydeck-report-relay' },
        });
        if (!reply.ok) throw new Error(`GitHub a refusé la création (${reply.status})`);
        const { id, slug, pem } = await reply.json();
        page(200, '<p>Application créée. Retourne dans la fenêtre noire.</p>');
        done({ id, slug, pem });
      } catch (error) {
        page(502, '<p>GitHub n’a pas répondu. Relance l’installation.</p>');
        fail(error);
      }
      server.close();
    });
    server.on('error', fail);
    server.listen(0, '127.0.0.1', () => open(`http://127.0.0.1:${server.address().port}/`));
  });
}
async function installed(app) {
  const token = await appToken(app.id, app.pem, Math.floor(Date.now() / 1000));
  const reply = await fetch(`https://api.github.com/repos/${REPO}/installation`, {
    headers: { Authorization: `Bearer ${token}`, Accept: 'application/vnd.github+json', 'User-Agent': 'novydeck-report-relay' },
  });
  return reply.ok;
}
async function ready(url, tries) {
  for (let n = 0; n < tries; n++) {
    if (n) await wait(3000);
    const reply = await fetch(`${url}/etat`).catch(() => null);
    if (reply?.ok && (await reply.json().catch(() => null))?.ok === true) return true;
  }
  return false;
}

try {
  step('1/4  Cloudflare');
  console.log('Connecte-toi ou crée un compte gratuit dans la page qui s’ouvre, puis clique sur « Allow ».');
  console.log('Si on te demande un nom de sous-domaine workers.dev, réponds : novydeck');
  console.log('(il sera public : n’y mets ni ton nom ni ton e-mail)');
  const url = await deploy();
  // Une nouvelle adresse n'est pas interrogée tout de suite : Windows retiendrait son absence.
  const known = await wrangler('secret list', { capture: true });
  if (process.argv.includes('--refaire') || !known.includes('GITHUB_APP_KEY')) {
    step('2/4  Application GitHub');
    console.log('Dans la page qui s’ouvre, clique sur « Create GitHub App ».');
    const app = await createApp();
    step('3/4  Accès au dépôt');
    console.log('Clique sur « Only select repositories », choisis NovyDeck, puis « Install ».');
    open(`https://github.com/apps/${app.slug}/installations/new`);
    while (!(await installed(app).catch(() => false))) await wait(3000);
    step('4/4  Clé et contrôle');
    await wrangler('secret bulk', { input: JSON.stringify({ GITHUB_APP_ID: String(app.id), GITHUB_APP_KEY: app.pem }) });
    await wait(20_000);
  }
  console.log('Contrôle du relais, jusqu’à trois minutes…');
  if (!(await ready(url, 60))) {
    throw new Error(`le relais ne répond pas encore. Relance dans quelques minutes, ou avec --refaire pour recréer l’application GitHub (${url})`);
  }
  if (process.argv.includes('--cle') || !known.includes('STATS_KEY')) {
    const key = randomBytes(24).toString('base64url');
    await wrangler('secret bulk', { input: JSON.stringify({ STATS_KEY: key }) });
    console.log('\nClé des statistiques, affichée une seule fois. Elle va dans le fichier .env du tableau de bord (STATS_KEY) :');
    console.log(`\n  ${key}`);
  }
  console.log(`\nC'est en ligne. Envoie cette adresse à Claude :\n\n  ${url}/report\n`);
} catch (error) {
  console.error(`\nArrêt : ${error.message}\nTu peux relancer la même commande.`);
  process.exitCode = 1;
}
