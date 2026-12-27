// Demandes de plugins : GitHub est simulé par une liste en mémoire.
import assert from 'node:assert/strict';
import { generateKeyPairSync } from 'node:crypto';
import relay from '../tools/report-relay/worker.js';
import { nameKey, read } from '../tools/report-relay/plugins.js';

const issues = [];
const comments = [];
let creations = 0;
const reply = value => new Response(JSON.stringify(value), { status: 200 });
globalThis.fetch = async (url, { method, body }) => {
  const path = url.replace('https://api.github.com', '');
  const data = body && JSON.parse(body);
  if (path.endsWith('/installation')) return reply({ id: 5 });
  if (path.endsWith('/access_tokens')) return reply({ token: 'jeton' });
  if (method === 'GET') return reply(path.endsWith('page=1') ? issues : []);
  const number = Number(path.match(/issues\/(\d+)/)?.[1]);
  if (path.endsWith('/comments')) return comments.push([number, data.body]), reply({});
  if (method === 'PATCH') return reply(Object.assign(issues.find(issue => issue.number === number), data));
  creations += 1;
  const issue = { number: 100 + creations, state: 'open', created_at: new Date().toISOString(), ...data };
  issues.push(issue);
  return reply(issue);
};
const { privateKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
let allowed = true;
const env = {
  GITHUB_APP_ID: '42',
  GITHUB_APP_KEY: privateKey.export({ type: 'pkcs8', format: 'pem' }),
  LIMITER: { limit: async () => ({ success: allowed }) },
};
const call = (method, body) => relay.fetch(new Request('https://relais.test/plugins', { method, body }), env);
const pc = n => String(n).padStart(64, '0');
const sendFrom = async (voter, ...requests) => {
  const response = await call('POST', JSON.stringify({ format: 1, voter, requests }));
  return { status: response.status, requests: (await response.json()).requests };
};

// Une personne différente à chaque envoi, sauf mention contraire.
let people = 0;
const send = (...requests) => sendFrom(pc(++people), ...requests);

assert.equal(nameKey('Un plugin Spotify pour le Stream Deck'), nameKey('spotify'));
assert.equal(nameKey('Lumières Hue'), nameKey('hue LUMIERES'));
assert.notEqual(nameKey('Spotify'), nameKey('Spotify paroles'));
assert.ok(nameKey('Stream Deck'));

// Import : un plugin connu par son identifiant.
const spotify = { plugin: 'com.exemple.spotify', name: 'Spotify', used: ['Lecture'], offered: ['Lecture', 'Aimer'] };
let sent = await send(spotify, { ...spotify, plugin: 'com.exemple.hue', name: 'Hue @tous -->', used: [] });
assert.equal(sent.status, 200);
assert.deepEqual(sent.requests.map(wish => [wish.number, wish.votes, wish.state]), [[101, 1, 'open'], [102, 1, 'open']]);
assert.equal(issues[0].title, '[Plugin] Spotify (1 demande)');
assert.deepEqual([issues[0].labels, issues[0].assignees], [['demande-plugin'], ['HatiFlash']]);
assert.ok(!/@tous|-->.*-->/.test(issues[1].body.split('\n')[0]));

// Une seconde personne, d'autres actions : même demande, compteur et liste à jour, notes gardées.
issues[0].body += '\nMa note à moi';
sent = await send({ ...spotify, plugin: 'COM.exemple.Spotify', used: ['Aimer'] });
assert.deepEqual(sent.requests.map(wish => [wish.number, wish.votes]), [[101, 2]]);
assert.equal(issues[0].title, '[Plugin] Spotify (2 demandes)');
assert.ok(issues[0].body.includes('**Demandes :** 2') && issues[0].body.endsWith('Ma note à moi'));
assert.deepEqual(read(issues[0]).used, ['Lecture', 'Aimer']);

// Magasin : le même nom rejoint la demande, la description devient un commentaire.
const about = 'Afficher la pochette\n~~~~~~~~\n# et les paroles';
sent = await send({ name: 'un plugin spotify', about, link: 'https://exemple.fr' });
assert.deepEqual([creations, sent.requests[0].number, sent.requests[0].votes], [2, 101, 3]);
assert.ok(comments[0][0] === 101 && comments[0][1].includes('la pochette'));
assert.ok(sent.requests[0].about.startsWith('Afficher la pochette'));
// Une idée proche, confirmée par la personne, est envoyée par son numéro.
sent = await send({ number: 102 });
assert.deepEqual([sent.requests[0].number, sent.requests[0].votes, comments.length], [102, 2, 1]);
// Une idée différente crée sa demande.
sent = await send({ name: 'Imprimante 3D', about: 'Voir la progression sur une touche', link: 'https://exemple.fr' });
assert.equal(sent.requests[0].number, 103);
assert.ok(!issues[2].body.includes('https://'), 'lien neutralisé');

// Le même plugin envoyé deux fois d'un coup ne compte qu'une voix.
sent = await send({ number: 103 }, { number: 103 });
assert.deepEqual(sent.requests.map(wish => wish.votes), [2, 2]);

// Une personne n'a qu'une voix par demande, quelle que soit la façon de la refaire.
const again = pc('abc');
assert.equal((await sendFrom(again, { number: 103 })).requests[0].votes, 3);
const said = comments.length;
for (const repeat of [{ number: 103, about: 'Encore moi, avec des détails' }, { name: 'imprimante 3d', about: 'Voir la progression' }]) {
  const { requests: [wish] } = await sendFrom(again, repeat);
  assert.deepEqual([wish.number, wish.votes, wish.already], [103, 3, true]);
}
assert.equal(comments.length, said, 'pas de commentaire répété');
// Celle qui a créé la demande ne revote pas non plus, mais peut soutenir une autre idée.
assert.equal((await sendFrom(again, { name: 'Idée neuve', about: 'Une idée jamais demandée' })).requests[0].votes, 1);
assert.equal((await sendFrom(again, { name: 'idee NEUVE', about: 'Une idée jamais demandée' })).requests[0].already, true);
assert.equal((await sendFrom(pc('def'), { number: 104 })).requests[0].votes, 2);
// Les marques publiées ne disent rien du PC et changent d'une demande à l'autre.
assert.ok(issues.every(issue => !issue.body.includes(again)));
const marks = [read(issues[2]).voters.slice(-10), read(issues[3]).voters.slice(0, 10)];
assert.ok(marks.every(mark => /^[0-9a-f]{10}$/.test(mark)) && marks[0] !== marks[1]);

// Une demande fermée dit son état ; celle qu'un inconnu imite est ignorée.
Object.assign(issues[1], { state: 'closed', state_reason: 'not_planned' });
issues.push({ number: 900, state: 'open', body: '<!-- demande:{"votes":"9","name":"x"} -->' }, { number: 901, body: null });
const list = await (await call('GET')).json();
assert.ok(!/voters|salt/.test(JSON.stringify(list)));
assert.deepEqual(list.requests.map(wish => [wish.number, wish.votes, wish.state]), [[101, 3, 'open'], [103, 3, 'open'], [102, 2, 'refused'], [104, 2, 'open']]);
assert.equal((await send(spotify)).requests[0].votes, 4);

for (const bad of ['{', '{"format":1}', '{"format":2,"requests":[{"number":101}]}', '{"format":1,"requests":[{"name":"x","about":"assez long pour passer"}]}', '{"format":1,"requests":[{"name":"Idée","about":"court"}]}']) {
  assert.equal((await call('POST', bad.replace('{"format"', `{"voter":"${pc(1)}","format"`))).status, 400, bad);
}
assert.equal((await sendFrom(undefined, { number: 101 })).status, 400, 'code absent');
assert.equal((await sendFrom('x', { number: 101 })).status, 400, 'code invalide');
assert.equal((await send({ number: 555 })).status, 429, 'numéro inconnu');
assert.equal((await relay.fetch(new Request('https://relais.test/plugins', { method: 'DELETE' }), env)).status, 404);
// Au-delà de quarante nouveautés par jour, seules les demandes existantes comptent encore.
for (let n = 0; n < 40; n += 20) {
  await send(...Array.from({ length: 20 }, (_, i) => ({ plugin: `com.exemple.p${n + i}`, name: `Extension ${n + i}` })));
}
assert.equal(creations, 40);
assert.equal((await send({ plugin: 'com.exemple.trop', name: 'Trop' })).status, 429);
assert.equal((await send(spotify)).status, 200);
allowed = false;
assert.equal((await call('GET')).status, 429);
console.log('Demandes de plugins : OK');
