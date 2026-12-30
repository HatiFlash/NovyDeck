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

## Demandes de plugins

Le même relais reçoit les demandes de plugins, depuis l'import de profils ou le magasin.

- Une seule demande GitHub par plugin, étiquetée `demande-plugin`, avec un compteur dans son titre. Trie par
  titre ou lis la liste dans NovyDeck (**Magasin → Demander un plugin**) pour voir les plus attendus.
- Même plugin d'origine, ou même nom aux mots courants près : la demande existante prend une voix de plus. Une
  description ajoutée ensuite arrive en commentaire.
- Un PC n'a qu'une voix par demande. NovyDeck envoie un code anonyme tiré de l'identifiant de Windows ; il ne
  change pas si NovyDeck est réinstallé. La demande publique n'en garde qu'une marque, différente à chaque
  demande et impossible à remonter sans la clé du relais. Quelqu'un qui écrirait son propre programme
  pourrait tricher : la limite d'envois par adresse IP le freine.
- Pour une idée seulement ressemblante, NovyDeck demande à l'utilisateur si c'est la même.
- Écris tes notes sous la ligne `fin de la partie automatique` : tout ce qui est au-dessus est refait à chaque
  nouvelle voix.

Répondre à une demande :

- **Le plugin est prêt** : ajoute le numéro de la demande dans son entrée du catalogue, `"requests": [123]`,
  puis signe et mets en ligne le catalogue comme d'habitude. Ceux qui ont cliqué sur « Me prévenir quand il
  sort » reçoivent une notification qui ouvre sa fiche. Ferme ensuite la demande.
- **Il est impossible à faire** : explique pourquoi, puis ferme la demande avec **Close as not planned**.
  NovyDeck le dit à ceux qui l'attendent.

## Statistiques

NovyDeck envoie, seulement si la personne est d'accord, une fois par mois : « un utilisateur de plus » et le
modèle du deck. Le relais ajoute 1 au total du mois et du modèle, et ne garde rien d'autre : ni identifiant, ni
adresse IP, ni heure, ni version. C'est NovyDeck qui retient sur le PC que le mois est déjà compté.

- **Voir les chiffres** : dans le [tableau de bord](../dashboard/README.md). L'installateur du relais affiche une
  seule fois la clé à y mettre.
- **Clé perdue ou partagée par erreur** : `node tools/report-relay/installer.mjs --cle` en crée une nouvelle et
  annule l'ancienne. Les totaux restent.
- Le vrai nombre d'utilisateurs est plus élevé : ceux qui ont décoché la case ne sont pas comptés. À l'inverse,
  quelqu'un qui écrirait son propre programme pourrait gonfler les totaux ; la limite d'envois le freine.

## Protections

- Cinq rapports par minute et par connexion, soixante par jour au total.
- Mentions, liens, images et balises neutralisés : un inconnu ne peut rien mettre en forme dans la demande.
- Quarante nouvelles demandes de plugins par jour ; au-delà, seules les voix sur une demande existante passent.
- L'application GitHub ne peut toucher qu'aux demandes de ce dépôt.
- L'adresse IP sert à limiter les envois ; le relais ne l'enregistre pas et ne la transmet pas à GitHub.

En cas d'abus : **Cloudflare → Workers → novydeck-rapports → Disable**. NovyDeck repasse à la demande préremplie.

Tests : `node tests/report-relay.mjs`, `node tests/plugin-requests.mjs` et `node tests/statistics-relay.mjs`
