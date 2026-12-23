# Relais des rapports de diagnostic

NovyDeck lui envoie le rapport du diagnostic ; il crée la demande sur GitHub à la place de l'utilisateur, qui
n'a pas besoin de compte. La demande t'est attribuée : GitHub te prévient par e-mail, selon tes réglages de
notifications. Le secret reste sur Cloudflare, jamais dans NovyDeck.

## Mise en ligne (une seule fois)

### 1. L'application GitHub

GitHub → **Settings → Developer settings → GitHub Apps → New GitHub App**

- Nom : `NovyDeck rapports` ; Homepage : l'adresse du dépôt.
- **Webhook → Active** : décoché.
- **Repository permissions → Issues** : *Read and write*. Rien d'autre.
- **Only on this account**, puis **Create GitHub App**.

Note l'**App ID**, clique sur **Generate a private key** (un fichier `.pem` est téléchargé), puis
**Install App** → *Only select repositories* → `NovyDeck`.

### 2. Cloudflare

Avec un compte Cloudflare, depuis ce dossier :

```bash
npx wrangler deploy
```

```bash
npx wrangler secret put GITHUB_APP_ID
```

```bash
npx wrangler secret put GITHUB_APP_KEY
```

La dernière commande attend le contenu du fichier `.pem`. Ne le mets jamais dans le dépôt ni dans une
discussion, et supprime-le du PC ensuite.

### 3. NovyDeck

Écris l'adresse affichée par `wrangler deploy`, suivie de `/report`, dans `RELAY`
(`src/hardware_report.rs`). Tant qu'elle est vide, NovyDeck propose la demande GitHub préremplie.

## Protections

- Cinq rapports par minute et par connexion, soixante par jour au total.
- Mentions, liens, images et balises neutralisés : un inconnu ne peut rien mettre en forme dans la demande.
- L'application GitHub ne peut toucher qu'aux demandes de ce dépôt.
- L'adresse IP sert à limiter les envois ; le relais ne l'enregistre pas et ne la transmet pas à GitHub.

En cas d'abus : **Cloudflare → Workers → novydeck-rapports → Disable**. NovyDeck repasse à la demande préremplie.

Tests : `node tests/report-relay.mjs`
