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

## 2. Écrans

**Lancer le test** affiche un numéro sur chaque écran et met tes actions en pause. Indique comment tu les
vois : une image tournée ou en miroir est corrigée tout de suite.

## 3. Touches

Appuie sur la touche demandée, puis sur les écrans tactiles (S), les boutons (B), les molettes (M : appui, un
cran à gauche, un cran à droite), les leviers (L) et les glissements (G).

- **Code inconnu** : NovyDeck a reçu un signal qu'il ne sait pas lire. Confirme, et il l'associe à la touche.
- **Touches mélangées** : à la fin, **Corriger, puis revérifier** les remet dans l'ordre. Le bouton n'apparaît
  pas si deux touches envoient le même code, car aucune correction ne serait juste.
- **Elle ne répond pas** : passe à la suivante, le bilan la signalera.

## 4. Bilan

Indique si c'est réglé et décris ce que tu vois. **Préparer la demande GitHub** montre le rapport complet,
l'enregistre et ouvre une demande déjà remplie : modèle choisi, modèle détecté, appareil USB, résultat du test
et corrections. Glisse le fichier dans la demande, relis-la, puis envoie-la avec ton compte. Rien ne part tout
seul. Une correction qui marche peut ainsi être ajoutée à NovyDeck pour tout le monde.

Le rapport masque ton nom d'utilisateur, le nom du PC, les adresses e-mail et les numéros de série. Il liste
les périphériques USB branchés : relis-le avant l'envoi.

**Effacer les corrections de ce deck** (étape 1) revient à la détection automatique.
