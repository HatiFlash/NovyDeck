// Demandes de plugins : une seule demande GitHub par plugin, avec un compteur.
// L'état du compteur est dans un commentaire caché de la demande ; le relais ne garde rien d'autre.
export const LABEL = 'demande-plugin';
const MARK = /^<!-- demande:(\{.*\}) -->/;
const END = '<!-- fin de la partie automatique -->';
const NEW_PER_DAY = 40;
export const PER_CALL = 20;
const PAGES = 3;
// Au-delà, les plus anciennes marques sont oubliées : la demande GitHub a une taille maximale.
const VOTERS = 3000;
const MARK_SIZE = 10;

// Mots qui ne distinguent pas une idée d'une autre.
const COMMON = new Set(
  'a an app application avec commande control controle controler controller de des du et for la le les logiciel my mon novydeck of plugin plugins pour stream deck streamdeck sur the to un une with'.split(' '),
);
/** Même nom à l'ordre des mots, aux accents, à la casse et aux mots courants près. */
export const nameKey = name => {
  const words = name
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean);
  const telling = words.filter(word => !COMMON.has(word));
  return [...new Set(telling.length ? telling : words)].sort().join(' ');
};
const uuid = value => (/^[a-z0-9][a-z0-9._-]{2,119}$/i.test(value ?? '') ? value.toLowerCase() : '');
const names = (value, clean) => [
  ...new Set((Array.isArray(value) ? value.slice(0, 60) : []).map(name => clean(name, 80)).filter(Boolean)),
];

/** Demande reçue, nettoyée ; `null` si elle ne dit rien d'utilisable. */
export function ask(value, { plain, text }) {
  const about = text(value?.about, 2000).trim();
  const excerpt = plain(value?.about, 160);
  if (Number.isSafeInteger(value?.number) && value.number > 0) return { number: value.number, about, excerpt };
  const name = plain(value?.name, 80);
  if (!/[\p{L}\p{N}]{2}/u.test(name)) return null;
  const id = uuid(value.plugin);
  if (!id && about.length < 10) return null;
  return {
    name,
    id,
    about,
    // Affiché dans NovyDeck à qui a une idée proche.
    excerpt,
    link: plain(value.link, 200),
    used: names(value.used, plain),
    offered: names(value.offered, plain),
  };
}
const hex = bytes => [...new Uint8Array(bytes)].map(byte => byte.toString(16).padStart(2, '0')).join('');
const newSalt = () => hex(crypto.getRandomValues(new Uint8Array(8)));
/**
 * Marque d'un PC, différente pour chaque demande : elle évite de compter deux fois la même personne,
 * sans permettre de relier ses demandes entre elles ni de la retrouver. Le secret reste sur le relais.
 */
export async function voterMark(secret, salt, voter) {
  const algorithm = { name: 'HMAC', hash: 'SHA-256' };
  const key = await crypto.subtle.importKey('raw', new TextEncoder().encode(secret), algorithm, false, ['sign']);
  const mark = await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(`demande:${salt}:${voter}`));
  return hex(mark).slice(0, MARK_SIZE);
}
const voted = (voters, mark) => {
  for (let i = 0; i < voters.length; i += MARK_SIZE) if (voters.startsWith(mark, i)) return true;
  return false;
};
const state = issue => (issue.state === 'open' ? 'open' : issue.state_reason === 'not_planned' ? 'refused' : 'done');
/** Lit une demande GitHub ; `null` si elle n'a pas été créée par le relais. */
export function read(issue) {
  if (issue?.pull_request) return null;
  try {
    const data = JSON.parse(issue.body.match(MARK)[1]);
    if (typeof data.name !== 'string' || !Number.isSafeInteger(data.votes) || data.votes < 1) return null;
    const list = value => (Array.isArray(value) ? value.filter(item => typeof item === 'string') : []);
    return {
      number: issue.number,
      state: state(issue),
      body: issue.body,
      created: issue.created_at,
      name: data.name,
      votes: data.votes,
      ids: list(data.ids),
      used: list(data.used),
      offered: list(data.offered),
      salt: /^[0-9a-f]{16}$/.test(data.salt) ? data.salt : newSalt(),
      voters: /^[0-9a-f]*$/.test(data.voters) ? data.voters : '',
      about: typeof data.about === 'string' ? data.about : '',
    };
  } catch {
    return null;
  }
}
const title = wish => `[Plugin] ${wish.name} (${wish.votes} demande${wish.votes > 1 ? 's' : ''})`;
/** Partie automatique, refaite à chaque voix ; ce qui suit `END` appartient au créateur. */
export function render(wish, rest) {
  const { name, votes, ids, used, offered, about, salt, voters } = wish;
  const lines = (label, items) => (items.length ? ['', `**${label}**`, ...items.map(item => `- ${item}`)] : []);
  const others = offered.filter(item => !used.includes(item));
  return [
    `<!-- demande:${JSON.stringify({ votes, name, ids, used, offered, about, salt, voters })} -->`,
    `**Plugin :** ${name}`,
    `**Demandes :** ${votes}`,
    ...(ids.length ? [`**Identifiant d’origine :** ${ids.map(id => `\`${id}\``).join(', ')}`] : []),
    ...lines('Actions utilisées sur les touches', used),
    ...lines('Autres actions du plugin d’origine', others),
    '',
    END,
    rest,
  ].join('\n');
}
const rest = body => body.slice(body.indexOf(END) + END.length).replace(/^\r?\n/, '');
const clear = value => value.replace(/\u200b/g, '').replace(/＆/g, '&');
const shown = wish => ({
  number: wish.number,
  name: clear(wish.name),
  votes: wish.votes,
  state: wish.state,
  about: clear(wish.about),
  ids: wish.ids,
});

export async function wishes(github, repo) {
  const found = [];
  for (let page = 1; page <= PAGES; page++) {
    const issues = await github(`/repos/${repo}/issues?labels=${LABEL}&state=all&sort=created&direction=asc&per_page=100&page=${page}`);
    found.push(...issues.map(read).filter(Boolean));
    if (issues.length < 100) break;
  }
  return found;
}
export const listed = list => list.map(shown).sort((a, b) => b.votes - a.votes || a.number - b.number);

const union = (a, b, max) => [...new Set([...a, ...b])].slice(0, max);
/** Même plugin d'origine, puis même nom : la demande existante prend une voix de plus. */
const same = (list, wanted) =>
  wanted.number
    ? list.find(wish => wish.number === wanted.number)
    : list.find(wish => wanted.id && wish.ids.includes(wanted.id)) ??
      list.find(wish => nameKey(wish.name) === nameKey(wanted.name));

/**
 * Ajoute chaque demande à celle qui existe, ou en crée une ; `null` pour celle qui n'a pas pu l'être.
 * `sign(salt)` donne la marque du PC qui envoie : il n'a qu'une voix par demande (`already` sinon).
 */
export async function record(github, repo, owner, asks, block, sign) {
  const list = await wishes(github, repo);
  const yesterday = new Date(Date.now() - 86_400_000).toISOString();
  let room = NEW_PER_DAY - list.filter(wish => wish.created > yesterday).length;
  const touched = new Set();
  const answers = [];
  for (const wanted of asks) {
    const known = same(list, wanted);
    if (!known && (wanted.number || room <= 0)) {
      answers.push(null);
      continue;
    }
    if (known) {
      const mark = await sign(known.salt);
      if (!touched.has(known.number) && voted(known.voters, mark)) {
        answers.push({ ...shown(known), already: true });
        continue;
      }
      // Deux touches du même envoi ne comptent que pour une voix.
      if (!touched.has(known.number)) {
        known.votes += 1;
        known.voters = (known.voters + mark).slice(-VOTERS * MARK_SIZE);
        known.ids = union(known.ids, wanted.id ? [wanted.id] : [], 10);
        known.used = union(known.used, wanted.used ?? [], 60);
        known.offered = union(known.offered, wanted.offered ?? [], 100);
        known.about ||= wanted.excerpt;
        known.body = render(known, rest(known.body));
        await github(`/repos/${repo}/issues/${known.number}`, { title: title(known), body: known.body }, 'PATCH');
        if (wanted.about) {
          // Une précision perdue ne doit pas faire revoter.
          const body = `**Précision reçue avec une nouvelle voix :**\n${block(wanted.about)}`;
          await github(`/repos/${repo}/issues/${known.number}/comments`, { body }).catch(e => console.error(e.message));
        }
        touched.add(known.number);
      }
      answers.push(shown(known));
      continue;
    }
    const salt = newSalt();
    const wish = {
      salt,
      voters: await sign(salt),
      name: wanted.name,
      votes: 1,
      ids: wanted.id ? [wanted.id] : [],
      used: wanted.used,
      offered: wanted.offered,
      about: wanted.excerpt,
      state: 'open',
    };
    const details = [
      ...(wanted.about ? ['**Ce qu’il doit faire**', block(wanted.about)] : []),
      ...(wanted.link ? [`**Lien donné :** ${wanted.link}`] : []),
      '',
      wanted.id ? '_Demandé depuis l’import de profils de NovyDeck._' : '_Demandé depuis le magasin de NovyDeck._',
    ].join('\n');
    wish.body = render(wish, details);
    const created = await github(`/repos/${repo}/issues`, {
      title: title(wish),
      body: wish.body,
      labels: [LABEL],
      assignees: [owner],
    });
    wish.number = created.number;
    wish.created = new Date().toISOString();
    list.push(wish);
    touched.add(wish.number);
    room -= 1;
    answers.push(shown(wish));
  }
  return answers;
}
