# Preuves UI 0.104.1

Captures prises sur l’exe installé dans `D:\Codex\KoharuBatch`, lancé avec `KOHARU_REMOTE_DEBUGGING_PORT=9334` (opt-in du build release), via le protocole CDP. Aucune souris ni clavier réels ; les touches passent par `Input.dispatchKeyEvent`.

## Couleur du canvas

- `canvas-settings.png` : Réglages → Zone de travail, sélecteur Couleur sur « Thème ».
- `canvas-lightgray-reloaded-native.png` : fenêtre native capturée par `PrintWindow`, après avoir choisi **Gris clair**, rechargé la page (`location.reload()`), rouvert le projet `mt2-live` et attendu le rendu. Le fond gris entoure bien la page.
- `canvas-settings-lightgray-persisted.png` : après le même rechargement, le sélecteur affiche toujours **Gris clair**.

La valeur est écrite par l’interface dans `localStorage['koharu.workspace']` (`{"state":{"canvasColor":"lightGray","customCanvasColor":"#808080"},"version":0}`) et relue par `persist` avec un `partialize` limité à ces deux champs. Une capture CDP ne montre pas le fond natif autour de la page (CEF le laisse transparent et la capture le rend noir) ; c’est pourquoi la preuve visuelle est la fenêtre native.

## Zoom

- `view-zoom-menu.png` : menu Affichage avec `Ctrl+=`, `Ctrl+-`, `Ctrl+0` et `Ctrl+1`.
- Sur le projet ouvert, `Input.dispatchKeyEvent` envoie Ctrl+= deux fois : l’indicateur passe de `56%` à `67%` puis `100%`. Ctrl+- le ramène à `67%`, Ctrl+1 à `100%`, Ctrl+0 à `56%`.

## Limite

La disposition des touches de zoom sur un clavier non-US n’est pas vérifiée : le fork n’a pas le `useKeyboard` amont qui place `Equal` et `Minus` selon la disposition.
