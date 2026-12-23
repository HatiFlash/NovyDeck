# Diagnostiquer un deck avec NovyDeck

Pour un deck mal reconnu, une image tournée ou une touche qui ne répond pas. Ferme d'abord Elgato Stream
Deck, Stream Dock et FIFINE Control Deck, y compris leur icône près de l'horloge, et ne branche qu'un deck.

**Réglages → Diagnostic de mon deck…**

## 1. Modèle

NovyDeck affiche le modèle détecté. S'il se trompe ou ne trouve rien, choisis le tien dans la liste
complète, vérifie l'appareil USB sélectionné, puis clique sur **Essayer comme…**. Beaucoup de marques
vendent le même deck sous un autre nom : essaie le plus proche. Si ton modèle est absent, écris sa marque et
son nom.

NovyDeck envoie alors à cet appareil les commandes du modèle choisi. Ne sélectionne que ton deck.

**Trouver mon modèle tout seul** essaie les pilotes de NovyDeck un par un sur l'appareil sélectionné : dis
simplement si tu vois des numéros. Indiquer le nombre de touches raccourcit la liste.

## 2. Écrans

Le test démarre tout seul : une mire s'affiche sur chaque écran et tes actions sont en pause. NovyDeck montre ce
que tu dois voir et pose une question à la fois. Une réponse négative déclenche la réparation, puis la question
revient. **Continuer** n'apparaît qu'une fois tous les contrôles de l'étape faits ; avant, seul **Passer cette
étape** est proposé.

| Contrôle | Réparation proposée |
| --- | --- |
| Sens des images | Images tournées ou remises à l'endroit |
| Taille des images | Réglage de la taille jusqu'à voir le cadre entier |
| Couleurs | Rouge et bleu échangés |
| Place des images | Après les touches, le deck s'allume écran par écran pour retrouver chaque place |
| Écrans annexes | Seulement si ton deck en a (S1, S2…) : le défaut est signalé |
| Luminosité | Aucune : le défaut est signalé |
| Fluidité | Envois ralentis si des images sont mélangées ; le débit est mesuré |

## 3. Touches

Le schéma montre la touche attendue. Fie-toi à sa place, pas au numéro affiché. Appuie sur elle, puis sur les écrans tactiles (S), les boutons (B), les molettes (M : appui, un
cran à gauche, un cran à droite), les leviers (L) et les glissements (G).

- **Code inconnu** : NovyDeck a reçu un signal qu'il ne sait pas lire. Confirme, et il l'associe à la touche.
- **Touches mélangées** : à la fin, **Corriger, puis revérifier** les remet dans l'ordre. Le bouton n'apparaît
  pas si deux touches envoient le même code, car aucune correction ne serait juste.
- **Elle ne répond pas** : passe à la suivante, le bilan la signalera.

## 4. Gestes

- **Molettes** (si ton deck en a) : tourne-les, la jauge doit suivre ta main dans NovyDeck et sur le deck. Si le
  sens est inversé, il est corrigé.
- **Appui long** : NovyDeck mesure le temps entre l'appui et le relâchement. Si ton deck annonce ses
  relâchements alors que son pilote ne le prévoit pas, l'appui long est activé.
- **Appuis rapides** : cinq appuis très vite, pour compter ceux qui sont perdus ou en double.
- **Deux touches à la fois** et **affichage stable** : certaines limites viennent du deck.
- **Débranchement** : NovyDeck arrête le test, puis vérifie qu'il retrouve ton deck et tes touches.

## 5. Bilan

Chaque contrôle a son résultat et peut être refait. S'il en manque, NovyDeck propose de les faire avant l'envoi. Indique si c'est réglé, décris ce que tu vois, et laisse un
pseudo si tu veux une réponse.

**Envoyer le rapport** crée une demande sur le GitHub de NovyDeck en un clic, sans compte. Elle est publique :
**Voir ce qui sera envoyé** montre le texte exact. Si l'envoi automatique n'est pas disponible, **Préparer la
demande GitHub** enregistre le rapport et ouvre une demande déjà remplie, à envoyer avec ton compte. Rien ne
part sans ton clic. Une correction qui marche peut ainsi être ajoutée à NovyDeck pour tout le monde.

Le rapport masque ton nom d'utilisateur, le nom du PC, les adresses e-mail et les numéros de série. Il liste
les périphériques USB branchés : relis-le avant l'envoi.

**Effacer les corrections de ce deck** (étape 1) revient à la détection automatique.
