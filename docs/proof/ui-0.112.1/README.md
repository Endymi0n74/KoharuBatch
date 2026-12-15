# KoharuBatch 0.112.1 — preuves UI

## Installation

- Binaires 0.112.0 sauvegardés dans `D:\Codex\KoharuBatch\_backup-20261215-1523-pre-0.112.1\` : `koharu.exe` (`58523663…`), `koharu-batch.exe` (`bf221b03…`), `SHA256SUMS-backup.txt` vérifié par `sha256sum -c`.
- Binaires 0.112.1 copiés depuis `dist/KoharuBatch-0.112.1-port103-windows-x64-portable/` : `koharu.exe` (`2f20d699…`, 128 732 160 octets) et `koharu-batch.exe` (`4ce0d1f2…`, 69 911 552 octets) ; hashs installés identiques au paquet, `--version` répond `0.112.1` pour les deux.
- `store/`, `projects/` et les autres fichiers du dossier n’ont pas été remplacés (`projects/` est remis vide après suppression du projet de test ; `LISEZ-MOI.txt` reste le texte 0.112.0).

## Méthode

L’app installée est lancée depuis `D:\Codex\KoharuBatch` avec `KOHARU_REMOTE_DEBUGGING_PORT=9335`. Le webview est piloté via CDP avec de vrais événements souris/clavier (`Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`). Projet de test `ui-0.112.1` : une page 1200 × 1700 importée via IPC, puis quatre calques créés par IPC (`add_layer`) pour avoir des lignes à verrouiller : « Calque libre », « Calque verrouillé », « Groupe verrouillé » et son enfant « Enfant du groupe ». Les clics sur cadenas, œil, lignes et menus passent par l’interface. Le projet de test est supprimé après fermeture de l’app.

## Réglages : menus Édition et Affichage désactivés

- `09-view-menu-editor.png` : témoin dans l’éditeur, le menu Affichage est actif (Zoom avant, Zoom arrière, Ajuster à la fenêtre, 100 %, Historique).
- `10-settings-open.png` : page Paramètres ouverte.
- `11-settings-edit-menu.png` : Édition ouvert dans Réglages ; Annuler, Rétablir, Coller, Sélectionner tous les calques et Supprimer la sélection sont désactivés (grisés). « Décharger les modèles » reste actif : il n’agit pas sur la page et le correctif amont ne le désactive pas.
- `12-settings-view-menu.png` : Affichage ouvert dans Réglages ; Zoom avant, Zoom arrière, Ajuster à la fenêtre, 100 % et Historique sont désactivés.
- DOM : les entrées concernées portent `aria-disabled="true"` / `data-disabled` dans Réglages ; elles sont actives dans l’éditeur.

## Calques verrouillés

- `01-layer-unlocked.png` : témoin, « Calque verrouillé » déverrouillé et sélectionné ; curseur d’opacité actif, bouton Supprimer présent.
- `02-layer-locked.png` : après clic sur le cadenas ; cadenas fermé (`aria-pressed="true"`), curseur d’opacité désactivé (`data-disabled`), bouton Supprimer retiré, œil toujours actif.
- `03-layer-locked-hidden.png` : clic sur l’œil ; le calque verrouillé est masqué (œil barré) et reste verrouillé ; un second clic le réaffiche.
- `04-locked-group-child.png` : groupe verrouillé ; l’enfant sélectionné garde son cadenas désactivé par le parent, son curseur d’opacité désactivé et pas de bouton Supprimer, tandis que son œil reste actif.
- `05-layers-locked.png` : vue d’ensemble (calque verrouillé direct, groupe verrouillé et enfant, calque libre).
- `06-edit-menu-locked-layer.png` : calque verrouillé sélectionné, menu Édition : Supprimer la sélection désactivé.
- `07-layer-free.png` et `08-edit-menu-free-layer.png` : témoins avec « Calque libre » sélectionné ; contrôles actifs et Supprimer la sélection actif.
- Touche Suppr sur le calque verrouillé sélectionné : les 4 calques restent présents, le calque reste verrouillé.

## Limites

- Les captures viennent du webview via CDP ; le canvas natif n’y figure pas (la zone de page apparaît blanche). Seuls les panneaux, menus et lignes de calques sont évalués.
- Les calques du projet de test sont vides (créés par IPC) : les captures valident les contrôles et l’état de la scène, pas le rendu de pixels.
- `LISEZ-MOI.txt` n’a pas été remplacé, les autres fichiers du dossier étant conservés tels quels.
