# Validation du paquet 0.103.2 par son propre dialogue (3/12/2026)

## Objet

Prouver, sur le paquet `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` tel qu'il est livré, que :

1. le modèle choisi dans le dialogue de lot arrive au moteur — Auto annonce le modèle retenu, le budget et la raison, un choix explicite charge bien ce modèle ;
2. 20 pages hétérogènes se traduisent en moins de 5 minutes, avec un PNG par page nommé d'après sa source ;
3. l'export va dans un dossier distinct, dans une arborescence d'entrée, ou dans le dossier des sources, sans perdre de page ni toucher aux scans ;
4. l'app du paquet exécute bien le sidecar corrigé, pas une logique embarquée.

Toutes les mesures ci-dessous viennent du paquet actuel : exe `dd1407a7…` (`koharu 0.103.2`), sidecar `c85fb2f8…`, reconstruits ensemble depuis la même arborescence.

## Méthode

- Le paquet est lancé depuis son dossier avec `KOHARU_REMOTE_DEBUGGING_PORT=9333`, l'opt-in du build release (`crates/koharu-desktop/src/lib.rs`, `RemoteDebugging::Port`). Sans la variable, le build livré garde CDP éteint.
- Le harnais `run-dialog.ts` (Bun) se connecte au page target `http://tauri.localhost/` et exécute l'appel que fait le dialogue :
  `window.__TAURI_INTERNALS__.invoke("start_batch", { input, output, lang: "fr-FR", translator, onProgress: "__CHANNEL__:" + id })`, avec le canal de progression réel (`transformCallback`, messages `{index, message}`).
- `output` est le chemin que le dialogue transmet après `pick_batch_output` : le harnais passe le dossier de destination à la même commande, sans contourner le sidecar ni le dossier de travail.
- Aucune souris ni clavier réels.

## Pages du lot

20 pages **synthétiques**, pas des scans (`generate-pages.ps1`, System.Drawing, police Yu Gothic) :

- tailles 900×1300 à 1600×2400, portrait et paysage ;
- 0 à 20 bulles par page, volume de texte croissant ;
- 8 pages en couleur, 12 en noir et blanc, une page blanche (p07) ;
- extensions mélangées : `p02`, `p05`, `p09`, `p13`, `p17` en JPEG, le reste en PNG.

## Auto (traducteur `null`), destination distincte

Sortie du moteur, telle qu'elle arrive dans le canal du dialogue :

```
machine NVIDIA GeForce RTX 3070
budget 6.4 GiB of the 8.0 GiB card
translator koharu/hy-mt2-7b:Q4_K_M at 6.2 GiB; koharu/index-translate-9b:Q4_K_M is 7.3 GiB and doesn't fit
80 page stages to run
...
20 pages in 86.3s; images at D:/Codex/koharu/docs/proof/batch-0.103.2/auto-app-out
```

- entrée : `docs/proof/batch-0.103.2/pages` (20 fichiers), sortie : `docs/proof/batch-0.103.2/auto-app-out` (dossier neuf) ;
- 20 fichiers écrits : `auto-app-out/p01.png` … `p20.png`, un par page, noms des sources respectés (`p02.jpg` → `p02.png`), dimensions et format PNG identiques à leurs sources (vérifié image par image) ;
- 86,3 s pour le lot, 87,3 s pour l'invoke complet ; le dossier d'entrée contient toujours exactement ses 20 fichiers, et leurs SHA-256 sont inchangés (`sources-app-before.txt`, 28/28 sources au total) ;
- rendu relu : `auto-app-out/p01.png` et `auto-app-out/p20.png` portent le texte français dans les bulles.

### Temps par page (traduction, entre deux fins de page)

| page | s | page | s |
|---|---|---|---|
| 1 | 9,0 (chargement du modèle) | 11 | 2,7 |
| 2 | 0,9 | 12 | 5,0 |
| 3 | 1,2 | 13 | 2,0 |
| 4 | 1,4 | 14 | 5,7 |
| 5 | 1,1 | 15 | 0,4 |
| 6 | 2,6 | 16 | 4,8 |
| 7 | 0,0 (page blanche) | 17 | 4,1 |
| 8 | 3,5 | 18 | 6,2 |
| 9 | 4,3 | 19 | 5,6 |
| 10 | 2,0 | 20 | 8,3 (page la plus chargée) |

Étapes d'image : 12,1 s pour les 20 pages. La page la plus chargée (p20 : 1600×2400, 8 cases, 20 bulles) prend 8,3 s de traduction et environ 1 s d'étapes d'image.

## Export : arborescence et dossier par défaut

### 1. Entrée en sous-dossiers, destination distincte

- entrée : `tree-in/` avec `cover.png`, `ch1/001.png`, `ch1/002.jpg`, `ch2/001.png`, `ch2/002.jpg` — les mêmes noms `001`/`002` dans deux sous-dossiers ;
- sortie : `tree-out-app/` avec exactement `cover.png`, `ch1/001.png`, `ch1/002.png`, `ch2/001.png`, `ch2/002.png` ; l'arborescence est reflétée, aucun écrasement ;
- dimensions : `cover.png` 1000×1500, `ch1/001.png` 1200×1700, `ch1/002.png` 1400×2000, `ch2/001.png` 1600×1200, `ch2/002.png` 900×1300 ;
- preuve que les pages sont distinctes : `ch1/001.png` `875492c7…` ≠ `ch2/001.png` `0eb939b7…`, `ch1/002.png` `dbaf094f…` ≠ `ch2/002.png` `19342c30…` ;
- 5 pages en 24,1 s ; `tree-in` garde ses 5 fichiers et leurs SHA-256.

### 2. Même dossier que les sources

- entrée et sortie : `same-folder-app/` avec `001.png`, `002.jpg`, `003.png` ;
- écrits : `001-translated.png`, `002.png`, `003-translated.png` (un PNG dont le nom aurait remplacé son propre scan prend `-translated`) ;
- `001.png` et `003.png` sont intacts, les deux `-translated` sont les rendus ; aucun autre fichier ajouté ;
- 3 pages en 22,7 s.

### Changement de code que ces cas ont demandé

Avant cette passe, un dossier d'entrée ne livrait que ses images de premier niveau : un sous-dossier était **ignoré silencieusement**, donc des pages disparaissaient sans erreur. `source.rs` parcourt maintenant l'arborescence, chaque page porte son chemin relatif (`Page.relative`), et `export.rs` le reproduit sous la destination en créant les dossiers ; `run.rs` crée le dossier parent avant d'écrire. Les archives restent aplaties (`001.png` + suffixe en cas de collision). 23 tests passent, clippy `-D warnings` 0.

## Choix explicite (différent d'Auto)

`koharu/index-translate-9b:Q4_K_M` sur 3 pages (`p01.png`, `p09.jpg`, `p19.png`) :

```
translator koharu/index-translate-9b:Q4_K_M
12 page stages to run
...
3 pages in 46.0s; images at D:/Codex/koharu/docs/proof/batch-0.103.2/explicit-app-out
```

- le moteur annonce bien la référence choisie, pas Hy-MT2 ; 3 PNG écrits (`explicit-app-out/p01.png`, `p09.png`, `p19.png`), 47,2 s pour l'invoke ;
- ce modèle raisonne avant de répondre ; Auto ne le retient pas (7,3 GiB > budget 6,4 GiB).

## Échec trouvé et corrigé (dossier de chapitre)

Premier essai du choix explicite : le lot s'arrêtait après les étapes d'image avec
`the model couldn't describe the chapter: the run was cancelled: the answer reached the model's token limit`.

Cause : le dossier de chapitre (un appel de modèle avant la première page) est facultatif, mais son échec faisait échouer tout le lot. Correction dans `crates/koharu-pipeline/src/stages/translate/mod.rs` : un dossier manquant est journalisé (`warn!`) et la traduction continue sans dossier. Le lot 9B rejoue et finit (voir ci-dessus).

## App de `dist/` : le lot passe par le sidecar, puis rebuild

Le paquet est lancé depuis son dossier, comme l'utilisateur, et le lot est appelé par `start_batch` sur la page du paquet.

- **Délégation prouvée.** Sidecar renommé, le même appel échoue explicitement : `koharu-batch.exe was not found; build it with cargo build --release -p koharu-batch or point KOHARU_BATCH_BIN at it`. L'app ne sait pas exécuter un lot elle-même. Sidecar restauré, le même exe (celui d'avant les correctifs d'export) rend `tree-in` → `tree-out-old-exe` avec le miroir complet (`cover.png`, `ch1/001.png`, `ch1/002.png`, `ch2/001.png`, `ch2/002.png`) : les pages viennent du sidecar, pas d'une logique embarquée. Sidecar retiré de nouveau sur l'exe reconstruit : même erreur.
- **Rebuild.** `bun run build` (`cargo tauri build --no-bundle`) : `BUILD_EXIT=0`, app compilée en 2 min 54 s, sidecar préparé identique à `c85fb2f8…`. Le nouvel exe `dd1407a7…` répond `koharu 0.103.2` ; exe et sidecar sont copiés dans `dist/`, le zip est refait, puis tous les lots ci-dessus sont rejoués sur ce paquet.

## Inventaire et cohérence de `dist/`

- `dist/` contient exactement : le dossier `KoharuBatch-0.103.2-port103-windows-x64-portable/` (236 fichiers), `KoharuBatch-0.103.2-port103-windows-x64-portable.zip` et `SHA256SUMS`. Aucune autre archive ni binaire.
- `dist/SHA256SUMS` liste les 236 fichiers du dossier et le zip, soit 237 entrées ; il ne se liste pas lui-même. `sha256sum -c SHA256SUMS` passe pour les 237.
- exe et sidecar extraits du zip : `dd1407a7…` et `c85fb2f8…`, identiques à ceux du dossier.

| élément | SHA-256 |
|---|---|
| `koharu.exe` (`koharu 0.103.2`) | `dd1407a773dfa7036932334bfc16e2842f6b27c7e093b166d727205954c979a0` |
| `koharu-batch.exe` | `c85fb2f84a6f1b8cedf2f6384caa62e57fe83d0304b0683b1021402af4e45f62` |
| `.zip` | `02ca81d641849a97b2e3c9ee9773051f0218befcc4e211b36216328bb227f156` |

## Parcours souris dans l'app installée (3/12, `D:\Codex\KoharuBatch`)

L'app installée (exe `dd1407a7…`, sidecar `c85fb2f8…`) est lancée depuis son dossier et le dialogue est utilisé à la souris sur sa propre page (événements `Input.dispatchMouseEvent`), sans appel direct de `start_batch`.

- `Fichier` → `Batch translate folder` ouvre « Traduire un dossier par lot » ; `Démarrer` est désactivé et les deux champs affichent « Aucun ».
- Les deux `Choisir…` ouvrent les sélecteurs natifs (`Sélectionner un dossier`, puis `Save translated images`). La souris et le clavier système ne sont pas automatisés ici : le chemin est posé dans le champ `Dossier :` de la boîte native (`WM_SETTEXT` sur l'édition 1152) et validé par son bouton (id 1), sans `SendInput`.
- Les deux chemins apparaissent dans le dialogue et `Démarrer` s'active ; clic à la souris : le dialogue se ferme après 25 s et 5 PNG miroir sont écrits dans `dialog-app-out` (`cover.png`, `ch1/001.png`, `ch1/002.png`, `ch2/001.png`, `ch2/002.png`).
- Les sorties sont retraduites, pas recopiées : `cover.png` `582c75b4…` → `2a55b324…`, `ch2/002.jpg` `4103089b…` → `ch2/002.png` `348df9fd…`.
- Captures : `dialog-picked.png` (les deux dossiers choisis, avant `Démarrer`), `dialog-done.png` (après fermeture).

## Lot de 20 pages par le dialogue de l'app installée (3/12)

Entrée `dialog20/tree-in` : 20 pages de 1200×1700 à 1600×2400 (15 PNG, 5 JPG) réparties dans `ch01`…`ch04` et `hors série`, avec un nom à espace (`ch01/002 scan.jpg`) et un nom accentué (`hors série/épilogue.png`). Sortie : `dialog20/out-different` (dossier différent), puis `tree-in` lui-même (même dossier). Les deux fois, l'app installée (`dd1407a7…`, sidecar `c85fb2f8…`) est pilotée par de vrais clics souris : `Fichier` → `Batch translate folder`, les deux `Choisir…` (sélecteurs natifs remplis par message de fenêtre), puis `Démarrer`.

| mesure | valeur |
|---|---|
| clic `Démarrer` → fermeture du dialogue, dossier différent | **71,67 s** |
| clic `Démarrer` → fermeture du dialogue, même dossier | **72,07 s** |
| pages / sorties | 20 / 20 PNG miroir |
| modèle choisi par `Auto` | `koharu/hy-mt2-7b:Q4_K_M` (6,2 GiB pour 6,4 GiB de budget) |
| machine | RTX 3070 8 GiB, CUDA, Windows |

- Sélection automatique : `koharu-batch models` du paquet (`dialog20/models.txt`) retient hy-mt2-7b ; le run l'annonce lui-même (`dialog20/auto-announcement.txt`) : `translator koharu/hy-mt2-7b:Q4_K_M at 6.2 GiB; koharu/index-translate-9b:Q4_K_M is 7.3 GiB and doesn't fit`.
- Miroir : 20 sorties attendues, 20 présentes (`EXPECTED=20 MISSING=0`, `dialog20/mirror-check.txt`), mêmes sous-dossiers et noms ; `002 scan.jpg` → `002 scan.png`, `hors série/épilogue.png` conservé.
- Pas de recopie : chaque sortie a une empreinte différente de sa source (`dialog20/outputs-different.sha256`) ; la page `ch02/006.png` porte bien le texte français (`dialog20-sample-006.png`).
- Même dossier : 15 `-translated.png` (les 15 sources PNG) et 5 `.png` (les sources JPG), soit 20 fichiers ajoutés ; les 20 sources sont inchangées (`SOURCES_CHANGED=0`), l'arbre passe de 20 à 40 fichiers.
- Captures : `dialog20-ready.png` (les deux dossiers choisis, `Démarrer` actif), `dialog20-done.png` (après fermeture).

### Contrôle en conditions installées (après le commit)

Le même jeu de 20 pages, recopié à l'identique dans `installed-20-check/tree-in` (20 empreintes égales aux originales), est exporté vers un dossier neuf `installed-20-check/out-auto` par le dialogue de l'app installée (`dd1407a7…`), avec un clic souris sur `Démarrer` : **74,09 s** jusqu'à la fermeture du dialogue, 20 PNG miroir (`EXPECTED=20 MISSING=0`), et aucune sortie identique à sa source (ex. `ch02/006.png` `f7569863…` → `89c31d20…`). Captures `installed-20-check/dialog-ready.png` et `installed-20-check/dialog-done.png` ; le chrono est dans `installed-20-check/timing.json`.

## Ce qui reste un risque

- Les pages sont synthétiques (cases, bulles, texte japonais) et non des planches réelles : un scan bruité, tramé ou en double page n'a pas été mesuré.
- Une seule machine (RTX 3070 8 GiB, CUDA, Windows) ; les autres cartes et backends ne sont pas exercés. 20 pages en 71,7 s par le dialogue (86,3 s par `start_batch`) ici, mais un modèle plus gros ou une machine plus lente peut s'approcher des 5 minutes ; aucun run à froid n'a été mesuré sur ce rebuild.
- Le dialogue est cliqué à la souris sur les 20 pages, mais les sélecteurs natifs sont remplis par message de fenêtre plutôt qu'en parcourant l'arborescence à la main ; un dossier lent (réseau, cloud) et l'annulation d'un sélecteur ne sont pas exercés. L'interface n'a été vue qu'en français, avec le modèle `Auto`.
- Sur les pages synthétiques, le texte hors bulles (décor, titres de case) reste en japonais : seules les bulles détectées sont reconnues et traduites. Aucune planche réelle n'a été relue.
- Les sous-dossiers sont reflétés, mais une arborescence profonde ou un lien symbolique cyclique n'est pas couvert ; les archives `.cbz` restent aplaties à leurs noms de fichiers.
- La traduction française a été relue sur `p01` et `p20` seulement ; les 18 autres pages n'ont pas été relues mot à mot.
- L'inventaire décrit l'état livré : lancer l'app crée son dossier de données `projects/` dans le paquet, donc une installation utilisée ne correspond plus à `SHA256SUMS` ; `SHA256SUMS` ne peut pas se lister lui-même.
