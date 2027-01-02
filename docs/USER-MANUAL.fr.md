<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lecteur vidéo : guide

## Ouvrir un film

- Appuyez sur un film dans Fichiers, ou déposez-le sur la fenêtre.
- Ou lancez Lecteur vidéo et choisissez-en un. La page d’accueil montre jusqu’à trois films à reprendre, et les quatre plus récents de votre dossier Vidéos.
- Ou appuyez sur Ctrl+O. Le menu a la même ligne.

Sur Beonux, vous pouvez partout utiliser Super à la place de Ctrl.

## Pendant la lecture

Bougez la souris, touchez le film ou appuyez sur une touche, et les commandes apparaissent. Elles disparaissent quand le film continue.

| Touche | Ce qu’elle fait |
| :--- | :--- |
| Espace ou K | Lire ou mettre en pause |
| Gauche, Droite | Reculer ou avancer de 10 secondes |
| Début | Aller au début |
| Haut, Bas | Plus fort ou moins fort |
| M | Couper ou rétablir le son |
| > et < | Plus vite ou moins vite, de la moitié au double de la vitesse |
| F, F11 ou Ctrl+F | Plein écran |
| I | Petit lecteur |
| Échap | Quitter le plein écran ou le petit lecteur |
| F10 | Menu |
| Ctrl+O | Ouvrir un film |
| Ctrl+W | Fermer la fenêtre |
| Ctrl+Q | Fermer toutes les fenêtres |
| F1 | Ce guide |

Les touches multimédias de votre clavier fonctionnent aussi, ainsi que les commandes de l’écran de verrouillage.

## Sous-titres et autres sons

Quand un film a plusieurs sons, ou des sous-titres, un bouton apparaît dans la barre. Le menu a la même liste. Aucun sous-titre ne s’affiche avant que vous n’en choisissiez un.

Vous pouvez apporter les vôtres. Placez un fichier `.srt` ou `.vtt` du même nom à côté du film. Pour `Vacances.mp4`, c’est `Vacances.srt` ou `Vacances.fr.srt`. Le lecteur en propose jusqu’à huit.

## Reprendre où vous en étiez

Ouvrez de nouveau le film, et il reprend au même endroit, même si vous l’avez renommé ou déplacé. Lecteur vidéo retient les 100 derniers films, sans leurs noms. Il oublie les films de moins de cinq minutes, et ceux que vous aviez presque terminés.

**Effacer les positions de lecture**, dans le menu, vide la liste. Fermez d’abord le film.

## Couleurs

**Couleurs**, dans le menu, propose Beonux, Ambre, Papier et Prairie. Beonux suit votre bureau, clair ou sombre.

## Quand quelque chose ne marche pas

| Ce que vous lisez | Ce que cela veut dire |
| :--- | :--- |
| Ce film est endommagé | Une partie du fichier est abîmée. Appuyez sur un endroit plus loin pour continuer. |
| Ce type de film ne peut pas être lu | Votre ordinateur n’a rien qui sache le lire. Les fichiers Windows Media (`.wmv`) ne sont jamais lus. |
| Ce film est protégé | Son éditeur ne permet pas à d’autres lecteurs de le lire. |
| Les images de ce film sont trop grandes | Elles dépassent la 8K. |
| Cet ordinateur ne peut pas ouvrir de films en toute sécurité | Lecteur vidéo a besoin de Linux 6.2 ou plus récent. Il ne lit aucun film sur un système plus ancien. |

Lecteur vidéo n’envoie rien sur Internet et n’en lit aucun film.

## Où il garde ses données

`~/.local/share/beonux-video` contient deux petits fichiers : `places`, où vous vous êtes arrêté, et `colours`, votre choix. Supprimez le dossier pour repartir de zéro.
