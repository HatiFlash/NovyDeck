const $ = id => document.getElementById(id);
const make = (tag, name = '', text) => {
  const e = document.createElement(tag);
  if (name) e.className = name;
  if (text !== undefined) e.textContent = text;
  return e;
};
const draw = (tag, attributes, text) => {
  const e = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attributes)) e.setAttribute(key, value);
  if (text !== undefined) e.textContent = text;
  return e;
};
const number = n => n.toLocaleString('fr-FR');
const many = (n, one, more) => `${number(n)} ${n > 1 ? more : one}`;
const date = (value, options) => new Date(value).toLocaleDateString('fr-FR', { timeZone: 'UTC', ...options });
const monthName = (month, style) => date(`${month}-01T00:00:00Z`, style === 'long' ? { month: 'long', year: 'numeric' } : { month: 'short' });
const PERIOD = { 30: 'en 30 jours', 90: 'en 90 jours', 365: 'en 12 mois' };
let data = null, days = 30, month = null, filter = 'Ouvertes', asked = 0;

const HELP = {
  GOATCOUNTER_TOKEN: 'Ajoute GOATCOUNTER_TOKEN dans le fichier .env pour voir les visites.',
  STATS_KEY: 'Ajoute STATS_KEY dans le fichier .env pour voir les utilisateurs.',
};
const absent = source => make('p', 'empty', HELP[source.missing] ?? `Pas de réponse : ${source.error}. Nouvel essai dans une minute.`);

function levels(list, empty) {
  if (!list.length) return make('p', 'empty', empty);
  const table = make('table', 'levels'), body = make('tbody'), most = Math.max(1, ...list.map(row => row.count));
  for (const { name, count } of list) {
    const row = make('tr'), head = make('th', '', name), cell = make('td'), bar = make('span', 'level');
    head.scope = 'row';
    bar.style.width = `${(count / most) * 100}%`;
    if (count) cell.append(bar);
    row.append(head, cell, make('td', 'n', number(count)));
    body.append(row);
  }
  table.append(body);
  return table;
}

function tile(name, value, detail) {
  const box = make('div', 'tile');
  box.append(make('span', 'name', name), make('b', '', value === null ? '–' : typeof value === 'string' ? value : number(value)), make('span', '', detail));
  return box;
}
function change({ visits, before }) {
  if (!before) return PERIOD[days];
  const gap = Math.round((visits / before - 1) * 100);
  return `${PERIOD[days]}, ${gap > 0 ? '+' : gap < 0 ? '−' : ''}${Math.abs(gap)} % sur la période d’avant`;
}

function curve(daily) {
  const box = $('visits'), W = Math.max(320, box.clientWidth), H = 220, left = 40, right = 12, top = 12, bottom = 28;
  const most = Math.max(4, ...daily.map(d => d.count));
  const unit = 10 ** Math.floor(Math.log10(most / 4)), step = [1, 2, 5, 10].map(n => Math.max(1, n * unit)).find(n => n * 4 >= most);
  const high = Math.ceil(most / step) * step;
  const x = i => left + (i / (daily.length - 1)) * (W - left - right), y = n => H - bottom - (n / high) * (H - top - bottom);
  const svg = draw('svg', { viewBox: `0 0 ${W} ${H}`, role: 'img', tabindex: 0, 'aria-label': `Visites par jour ${PERIOD[days]}. Flèches gauche et droite pour lire chaque jour.` });
  for (let n = 0; n <= high; n += step) {
    svg.append(draw('line', { x1: left, x2: W - right, y1: y(n), y2: y(n), class: n ? 'grid' : 'base' }));
    svg.append(draw('text', { x: left - 8, y: y(n) + 4, 'text-anchor': 'end' }, number(n)));
  }
  const ticks = Math.min(6, Math.floor(W / 110));
  for (let t = 0; t <= ticks; t++) {
    const i = Math.round((t / ticks) * (daily.length - 1));
    svg.append(draw('text', { x: x(i), y: H - 6, 'text-anchor': t === 0 ? 'start' : t === ticks ? 'end' : 'middle' }, date(daily[i].day, { day: 'numeric', month: 'short' })));
  }
  svg.append(draw('polyline', { class: 'curve', points: daily.map((d, i) => `${x(i)},${y(d.count)}`).join(' ') }));
  const cross = draw('line', { class: 'cross', y1: top, y2: H - bottom, visibility: 'hidden' }), dot = draw('circle', { class: 'dot', r: 5, visibility: 'hidden' });
  svg.append(cross, dot);
  let at = daily.length - 1;
  const show = i => {
    at = Math.max(0, Math.min(daily.length - 1, i));
    cross.setAttribute('x1', x(at)); cross.setAttribute('x2', x(at));
    dot.setAttribute('cx', x(at)); dot.setAttribute('cy', y(daily[at].count));
    for (const e of [cross, dot]) e.setAttribute('visibility', 'visible');
    const tip = $('tip'), place = svg.getBoundingClientRect();
    tip.replaceChildren(make('b', '', many(daily[at].count, 'visite', 'visites')), make('span', 'soft', date(daily[at].day, { weekday: 'long', day: 'numeric', month: 'long' })));
    tip.hidden = false;
    const side = place.left + (x(at) / W) * place.width;
    tip.style.left = `${Math.max(8, Math.min(innerWidth - tip.offsetWidth - 8, side + 12))}px`;
    tip.style.top = `${place.top + y(daily[at].count) - 56}px`;
  };
  const hide = () => { $('tip').hidden = true; for (const e of [cross, dot]) e.setAttribute('visibility', 'hidden'); };
  svg.addEventListener('pointermove', event => {
    const place = svg.getBoundingClientRect();
    show(Math.round((((event.clientX - place.left) / place.width) * W - left) / (W - left - right) * (daily.length - 1)));
  });
  svg.addEventListener('pointerleave', hide);
  svg.addEventListener('focus', () => show(at));
  svg.addEventListener('blur', hide);
  svg.addEventListener('keydown', event => {
    const move = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (move) { event.preventDefault(); show(at + move); }
  });
  return svg;
}

function months(list) {
  const box = make('div', 'columns'), most = Math.max(1, ...list.map(m => m.count));
  for (const { month: name, count } of list) {
    const b = make('button', 'month'), plot = make('span', 'plot'), bar = make('span', 'bar');
    b.type = 'button';
    b.setAttribute('aria-pressed', name === month);
    b.setAttribute('aria-label', `${monthName(name, 'long')} : ${many(count, 'utilisateur', 'utilisateurs')}`);
    bar.style.height = count ? `${Math.max(2, (count / most) * 140)}px` : '0';
    plot.append(make('span', 'value', count ? number(count) : ''), bar);
    b.append(plot, make('span', 'name-month', monthName(name)));
    b.onclick = () => { month = name; render(); [...$('months').querySelectorAll('.month')][list.findIndex(m => m.month === name)].focus(); };
    box.append(b);
  }
  return box;
}

function issues(list) {
  const kinds = { Ouvertes: i => i.open, 'Plugins demandés': i => i.open && i.kind === 'Plugin demandé', Matériel: i => i.open && i.kind === 'Matériel', Fermées: i => !i.open };
  $('filters').replaceChildren(...Object.entries(kinds).map(([name, test]) => {
    const b = make('button', '', `${name} ${list.filter(test).length}`);
    b.type = 'button';
    b.setAttribute('aria-pressed', name === filter);
    b.onclick = () => { filter = name; render(); [...$('filters').children][Object.keys(kinds).indexOf(name)].focus(); };
    return b;
  }));
  const shown = list.filter(kinds[filter]).sort((a, b) => (b.closed ?? b.created).localeCompare(a.closed ?? a.created));
  if (!shown.length) return make('p', 'empty', 'Aucune issue ici.');
  const table = make('table', 'issues'), head = make('tr'), body = make('tbody'), top = make('thead');
  for (const [name, css] of [['Titre', 'title'], ['Type', 'extra'], ['Dépôt', 'extra'], ['Réponses', 'extra'], [filter === 'Fermées' ? 'Fermée' : 'Ouverte', '']]) {
    const cell = make('th', css, name);
    cell.scope = 'col';
    head.append(cell);
  }
  top.append(head);
  for (const issue of shown.slice(0, 50)) {
    const row = make('tr'), cell = make('td', 'title'), link = make('a', '', issue.title);
    if (issue.url.startsWith('https://github.com/')) link.href = issue.url;
    link.target = '_blank'; link.rel = 'noreferrer';
    cell.append(link, make('span', 'soft', ` #${issue.number}`));
    row.append(cell, make('td', 'extra soft', issue.kind), make('td', 'extra soft', issue.repo), make('td', 'extra soft', number(issue.comments)),
      make('td', 'soft', date(issue.closed ?? issue.created, { day: 'numeric', month: 'short', year: 'numeric' })));
    body.append(row);
  }
  table.append(top, body);
  return table;
}

function render() {
  const site = data.site.data, users = data.users.data, git = data.github.data;
  if (users && !users.months.some(m => m.month === month)) month = users.months.at(-1).month;
  const now = users?.months.at(-1);
  const total = git?.releases.reduce((n, release) => n + release.count, 0);
  const manual = git && Math.min(total, Math.round(git.releases.reduce((n, release) => n + release.manual, 0) / 10) * 10);
  const open = git?.issues.filter(i => i.open).length;
  const closed = git?.issues.filter(i => i.closed && Date.now() - Date.parse(i.closed) < days * 86_400_000).length;
  $('tiles').replaceChildren(
    tile('Utilisateurs', now?.count ?? null, now ? 'ce mois-ci, le compte continue' : 'pas encore relié'),
    tile('Visites du site', site?.visits ?? null, site ? change(site) : 'pas encore relié'),
    tile('Téléchargés à la main', git ? `≈ ${number(manual)}` : null, git ? `estimation, sans ≈ ${number(total - manual)} mises à jour automatiques. ${many(git.stars, 'étoile', 'étoiles')} sur GitHub` : 'GitHub ne répond pas'),
    tile('Issues ouvertes', open ?? null, git ? `${many(closed, 'fermée', 'fermées')} ${PERIOD[days]}` : 'GitHub ne répond pas'),
  );
  $('visits').replaceChildren(site ? curve(site.daily) : absent(data.site));
  for (const [id, empty] of [['sources', 'Aucune visite sur la période.'], ['clicks', 'Aucun clic sur la période.'], ['countries', 'Aucune visite sur la période.']]) {
    $(id).replaceChildren(site ? levels(site[id], empty) : absent(data.site));
  }
  $('months').replaceChildren(users ? months(users.months) : absent(data.users));
  $('decks').replaceChildren(users ? levels(users.months.find(m => m.month === month).decks, 'Personne n’a été compté ce mois-là.') : absent(data.users));
  $('decks-title').textContent = users ? `Decks utilisés, ${monthName(month, 'long')}` : 'Decks utilisés';
  $('releases').replaceChildren(git ? levels(git.releases.slice(0, 6), 'Aucune version.') : absent(data.github));
  if (git) $('issues').replaceChildren(issues(git.issues));
  else { $('filters').replaceChildren(); $('issues').replaceChildren(absent(data.github)); }
  $('sample').hidden = !data.site.example;
  const late = [['le site', data.site], ['les utilisateurs', data.users], ['GitHub', data.github]].filter(([, s]) => s.data && s.error)
    .map(([name, s]) => `Pour ${name}, chiffres du ${new Date(s.at).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' })} : la dernière lecture a échoué.`);
  $('foot').replaceChildren(...[...late,
    'Utilisateurs : seulement ceux qui ont laissé la case cochée, une fois par mois. Le vrai nombre est plus élevé.',
    'Téléchargés à la main : estimation. Une mise à jour lit aussi un fichier de contrôle, un clic sur « Télécharger » non. Essais et robots peuvent rester comptés.',
    'Téléchargements par version : l’installateur, mises à jour et essais compris.'].map(text => make('p', '', text)));
  for (const b of $('periods').children) b.setAttribute('aria-pressed', Number(b.dataset.days) === days);
}

async function load() {
  const turn = ++asked;
  document.body.classList.add('busy');
  try {
    const reply = await fetch(`data?days=${days}`);
    if (!reply.ok) throw Error();
    const fresh = await reply.json();
    if (turn !== asked) return;
    data = fresh;
    render();
  } catch {
    if (turn === asked) $('foot').replaceChildren(make('p', '', 'Le tableau de bord ne répond pas. Vérifie qu’il est bien lancé.'));
  } finally {
    if (turn === asked) document.body.classList.remove('busy');
  }
}
for (const b of $('periods').children) b.onclick = () => { days = Number(b.dataset.days); load(); };
let resizing;
addEventListener('resize', () => { clearTimeout(resizing); resizing = setTimeout(() => data && render(), 150); });
setInterval(load, 10 * 60_000);
load();
