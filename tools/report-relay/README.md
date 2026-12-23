# Relais des rapports de diagnostic

NovyDeck lui envoie le rapport du diagnostic ; il crée la demande sur GitHub à la place de l'utilisateur, qui
n'a pas besoin de compte. La demande t'est attribuée : GitHub te prévient par e-mail, selon tes réglages de
notifications. Le secret reste sur Cloudflare, jamais dans NovyDeck.

## Mise en ligne (une seule fois)

Il faut Node.js, un compte Cloudflare gratuit (à créer en route si besoin) et le compte GitHub du dépôt.

```bash
node tools/report-relay/installer.mjs
```

L'installateur ouvre les pages une par une : connexion à Cloudflare, création de l'application GitHub, puis
accès au seul dépôt NovyDeck. La clé privée passe de GitHub à Cloudflare en mémoire, sans être affichée ni
enregistrée. Il termine en vérifiant que le relais se connecte bien à GitHub, sans rien créer.

Le nom choisi pour `workers.dev` est public : n'y mets ni nom ni e-mail.

Pour mettre à jour le relais plus tard, relance la même commande.

Écris ensuite l'adresse affichée dans `RELAY`
(`src/hardware_report.rs`). Tant qu'elle est vide, NovyDeck propose la demande GitHub préremplie.

## Protections

- Cinq rapports par minute et par connexion, soixante par jour au total.
- Mentions, liens, images et balises neutralisés : un inconnu ne peut rien mettre en forme dans la demande.
- L'application GitHub ne peut toucher qu'aux demandes de ce dépôt.
- L'adresse IP sert à limiter les envois ; le relais ne l'enregistre pas et ne la transmet pas à GitHub.

En cas d'abus : **Cloudflare → Workers → novydeck-rapports → Disable**. NovyDeck repasse à la demande préremplie.

Tests : `node tests/report-relay.mjs`
