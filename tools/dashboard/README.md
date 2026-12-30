# Tableau de bord

Une page à héberger chez toi qui réunit :

- **les visites du site** : par jour, provenance, pays, clics (GoatCounter) ;
- **les utilisateurs de NovyDeck** : par mois, avec les decks utilisés (relais des statistiques) ;
- **GitHub** : issues ouvertes et fermées des deux dépôts, téléchargements à la main (estimation) et par version, étoiles.

## Mise en route

**Sur Proxmox**, une seule commande, dans le terminal du serveur (Nœud → Shell). Elle crée un petit conteneur
Debian (256 Mo, 3 Go), demande les clés et affiche l'adresse de la page :

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/HatiFlash/NovyDeck/main/tools/dashboard/proxmox.sh)"
```

**Ailleurs**, il faut Docker, sur une machine ou un conteneur de ton choix. Depuis la racine du dépôt :

```bash
cd tools/dashboard && cp .env.example .env
```

Remplis `.env` (chaque ligne y est expliquée), puis lance :

```bash
docker compose up -d
```

La page est sur `http://<adresse de la machine>:8090`. Sans Docker, avec Node 22 ou plus récent :
`node --env-file=.env server.mjs`.

Une clé manquante ne bloque rien : la partie concernée dit laquelle ajouter. Après un changement dans `.env` :
`docker compose up -d --force-recreate`.

## Bon à savoir

- Les chiffres sont relus au plus toutes les dix minutes. Si un service tombe, les derniers chiffres restent
  affichés avec leur date.
- Les clés restent sur ta machine : la page ne les reçoit jamais.
- La page est faite pour ton réseau. Pour l'ouvrir depuis Internet, mets un mot de passe
  (`DASHBOARD_PASSWORD`) **et** du HTTPS devant, par exemple avec ton proxy inverse ou un tunnel.
- Pour voir la page avec des visites et des utilisateurs inventés : ajoute `EXAMPLE=1` dans `.env`.

Tests : `node tests/statistics-relay.mjs`
