// Comptage anonyme : des totaux par mois et par modèle, rien sur les personnes.
// NovyDeck retient lui-même « déjà compté ce mois-ci » : aucun identifiant n'arrive ici.
const OTHER = 'Autre modèle';
const NONE = 'Aucun deck branché';
const PER_MONTH = 150;

export const deckName = value => {
  if (value === '') return NONE;
  return typeof value === 'string' && /^[\p{L}\d][\p{L}\d .:+()/-]{0,47}$/u.test(value) ? value : OTHER;
};

// Un seul exemplaire pour tout le monde : les additions ne se marchent pas dessus.
export class Statistics {
  constructor(state) {
    this.sql = state.storage.sql;
    this.sql.exec('CREATE TABLE IF NOT EXISTS totals (month TEXT, deck TEXT, count INTEGER, PRIMARY KEY (month, deck))');
  }
  async fetch(request) {
    if (request.method === 'POST') {
      let { deck } = await request.json();
      const month = new Date().toISOString().slice(0, 7);
      const known = this.sql.exec('SELECT deck FROM totals WHERE month = ?', month).toArray();
      if (known.length >= PER_MONTH && !known.some(row => row.deck === deck)) deck = OTHER;
      this.sql.exec(
        'INSERT INTO totals VALUES (?, ?, 1) ON CONFLICT (month, deck) DO UPDATE SET count = count + 1',
        month,
        deck,
      );
      return new Response(null, { status: 204 });
    }
    return Response.json({ totals: this.sql.exec('SELECT month, deck, count FROM totals ORDER BY month, count DESC, deck').toArray() });
  }
}

const store = env => env.STATISTICS.get(env.STATISTICS.idFromName('totaux'));
export const count = (env, deck) =>
  store(env).fetch('https://totaux/', { method: 'POST', body: JSON.stringify({ deck }) });
export const totals = async env => (await store(env).fetch('https://totaux/')).json();

// Compare deux empreintes : la durée ne renseigne pas sur la clé.
export async function allowed(request, env) {
  const given = request.headers.get('Authorization')?.replace(/^Bearer /, '') ?? '';
  if (!env.STATS_KEY || !given) return false;
  const print = async text => new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text)));
  const [a, b] = await Promise.all([print(given), print(env.STATS_KEY)]);
  return a.reduce((gap, byte, i) => gap | (byte ^ b[i]), 0) === 0;
}
