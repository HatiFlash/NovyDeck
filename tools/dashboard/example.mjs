// Chiffres inventés, pour voir la page avant d'avoir les clés. La page l'écrit en toutes lettres.
export function site(days, now = Date.now()) {
  const wave = i => Math.round(14 + 6 * Math.sin(i / 3.5) + 5 * Math.sin(i * 1.7) + (i * 12) / days);
  const daily = Array.from({ length: days }, (_, i) => ({
    day: new Date(now - (days - 1 - i) * 86_400_000).toISOString().slice(0, 10),
    count: wave(i),
  }));
  const visits = daily.reduce((n, day) => n + day.count, 0);
  const part = (name, share) => ({ name, count: Math.round(visits * share) });
  return {
    visits, before: Math.round(visits * 0.82), daily,
    clicks: [part('Télécharger (accueil)', 0.21), part('Lire le film', 0.16), part('Liens GitHub', 0.09), part('Télécharger (en-tête)', 0.06)],
    sources: [part('Accès direct', 0.41), part('Google', 0.24), part('github.com', 0.18), part('YouTube', 0.08)],
    countries: [part('France', 0.52), part('Belgique', 0.12), part('Canada', 0.09), part('Suisse', 0.05)],
  };
}
export function users(now = Date.now()) {
  const shares = [['FIFINE D6', 0.42], ['Elgato Stream Deck MK.2', 0.27], ['AJAZZ AKP153E', 0.16], ['Aucun deck branché', 0.09], ['Autre modèle', 0.06]];
  const date = new Date(new Date(now).toISOString().slice(0, 7) + '-01T00:00:00Z');
  const months = [96, 71, 48, 22, 0, 0, 0, 0, 0, 0, 0, 0].map(total => {
    const month = date.toISOString().slice(0, 7);
    date.setUTCMonth(date.getUTCMonth() - 1);
    const decks = total ? shares.map(([name, share]) => ({ name, count: Math.round(total * share) })) : [];
    return { month, count: decks.reduce((n, deck) => n + deck.count, 0), decks };
  });
  return { months: months.reverse() };
}
