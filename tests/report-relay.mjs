// Relais des rapports : GitHub est simulé, la signature est vérifiée pour de vrai.
import assert from 'node:assert/strict';
import { generateKeyPairSync, createVerify } from 'node:crypto';
import relay, { appToken, block, plain, render } from '../tools/report-relay/worker.js';

const sample = {
  format: 1, version: '0.23.5', windows: '26100', deck: 'AJAZZ AKP03', detected: 'aucun', usb: '0300:9999',
  solved: false, problem: 'Rien @HatiFlash\n~~~~~~~~\n# titre', contact: '@alex',
  findings: ['Sans réponse : 05'], checks: [['Couleurs', 'réparé', 'a|b'], ['Fluidité', 'PROBLÈME', '<img src=x>']],
  fix: '{"model":"akp03"}', report: 'ligne\n'.repeat(30000),
};

const issue = render(sample);
assert.equal(issue.title, '[Hardware] AJAZZ AKP03 : à corriger, 1 problème');
assert.ok(issue.body.includes('| Couleurs | 🔧 réparé | a b |'));
assert.ok(!issue.body.includes('<img') && !/@alex/.test(issue.body));
assert.ok(issue.body.length <= 65536 && issue.rest.length === 3 && issue.rest.every(part => part.length <= 65536));
assert.equal(render({}), null);
assert.equal(render({ ...sample, deck: 7 }), null);
assert.equal(render(null), null);
assert.ok(!plain('![x](https://a.b) www.a.b @moi #12', 100).match(/https:\/\/|www\.|@moi|#12|\[/));
assert.equal(block('a\n~~~~~~~~~\nb').match(/^~{8}/gm).length, 2);
assert.ok(render({ ...sample, checks: 'x', findings: 3, report: null, problem: {}, fix: 5 }).body.includes('aucune'));

for (const type of ['pkcs1', 'pkcs8']) {
  const { privateKey, publicKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
  const pem = privateKey.export({ type, format: 'pem' });
  const [head, body, signature] = (await appToken('42', pem, 1000)).split('.');
  assert.ok(createVerify('RSA-SHA256').update(`${head}.${body}`).verify(publicKey, signature, 'base64url'), type);
  assert.deepEqual(JSON.parse(Buffer.from(body, 'base64url')), { iat: 940, exp: 1540, iss: '42' });
  globalThis.pem = pem;
}

let calls = [], recent = [];
globalThis.fetch = async (url, options) => {
  calls.push([options.method, url.replace('https://api.github.com', ''), options.body && JSON.parse(options.body)]);
  const reply = url.endsWith('/installation') ? { id: 5 }
    : url.endsWith('/access_tokens') ? { token: 'jeton' }
      : options.method === 'GET' ? recent
        : { number: 12, html_url: 'https://github.com/HatiFlash/NovyDeck/issues/12' };
  return new Response(JSON.stringify(reply), { status: 200 });
};
let allowed = true;
const env = { GITHUB_APP_ID: '42', GITHUB_APP_KEY: globalThis.pem, LIMITER: { limit: async () => ({ success: allowed }) } };
const post = (body, path = '/report') =>
  relay.fetch(new Request(`https://relais.test${path}`, { method: 'POST', body }), env);

const sent = await post(JSON.stringify(sample));
assert.equal(sent.status, 201);
assert.deepEqual(await sent.json(), { url: 'https://github.com/HatiFlash/NovyDeck/issues/12' });
const created = calls.find(call => call[1] === '/repos/HatiFlash/NovyDeck/issues');
assert.deepEqual([created[2].assignees, created[2].labels], [['HatiFlash'], ['hardware', 'rapport-auto']]);
assert.equal(calls.filter(call => call[1].endsWith('/issues/12/comments')).length, 3);

const state = () => relay.fetch(new Request('https://relais.test/etat'), env);
calls = [];
assert.equal((await state()).status, 200);
assert.ok(calls.every(call => !call[1].includes('/issues')), 'la vérification ne crée rien');
calls = [];
assert.equal((await post('{')).status, 400);
assert.equal((await post('x'.repeat(1_500_001))).status, 413);
assert.equal((await post('{}', '/autre')).status, 404);
assert.equal((await relay.fetch(new Request('https://relais.test/report'), env)).status, 404);
allowed = false;
assert.equal((await post(JSON.stringify(sample))).status, 429);
assert.equal(calls.length, 0, 'GitHub ne doit pas être sollicité');
allowed = true;
recent = Array.from({ length: 60 }, () => ({ created_at: new Date().toISOString() }));
assert.equal((await post(JSON.stringify(sample))).status, 429);
globalThis.fetch = async () => new Response('non', { status: 500 });
console.error = () => {};
assert.equal((await post(JSON.stringify(sample))).status, 502);
console.log('Relais des rapports : OK');
