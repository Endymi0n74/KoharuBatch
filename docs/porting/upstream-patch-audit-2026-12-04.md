# Portage amont du 4/12/2026 — `1c4d689a` → `8b261ab9`

Frontière vérifiée après `git fetch upstream --prune` et `git fetch upstream main --tags` : `upstream/main` = `8b261ab9`, tag amont `0.112.0`. Le fork et l’amont n’ont toujours aucun ancêtre commun ; le tri se fait par sujet, `git cherry` et trailers, jamais par ascendance.

27 commits séparent `1c4d689a` (dernière frontière) de `8b261ab9` : 14 sont portés (12 dans le tableau **Portés**, plus `a122ca22` et `e6c0f73d` portés partiellement, listés dans **Écartés** pour leurs parties non applicables), et 13 sont écartés, dont les deux commits de release. Chaque écart est documenté ci-dessous ; aucun code d’un commit écarté n’est conservé.

## Portés

| Amont      | Local                   | Sujet et adaptation                                                                                                                                                                                                                                                                                                                                                                 |
| ---------- | ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `311e17ac` | `5893f172`              | Garder l’ordinateur éveillé pendant un run ou un téléchargement. Crate `keepawake` et garde dans `koharu-runtime`.                                                                                                                                                                                                                                                                  |
| `9c0f18a9` | `7fd99c41`              | Importer une page de PDF scanné à sa taille native, sans la redimensionner à la définition du PDF.                                                                                                                                                                                                                                                                                  |
| `4c333eb7` | `d04f573a` + `e2199a33` | Convertir une page importée de son profil ICC vers sRGB. Le fork partage la conversion dans le nouveau crate `koharu-image`, utilisé par l’import du bureau et par `koharu-batch` ; les tests batch lisent de vrais PNG.                                                                                                                                                            |
| `5881c8c0` | `3a90723f`              | Largeur du trait selon la pression du stylet, gomme du stylet quelle que soit l’outil, fin du trait sur le bouton qui l’a commencé. La logique fork de l’outil Remove est conservée.                                                                                                                                                                                                |
| `a74acb7d` | `c375ece8`              | Zoom `Ctrl+=`, `Ctrl+-` et `Ctrl+1`, aussi dans le menu Affichage. Pas de `checkForUpdates`, de règles, de grille ni d’« afficher l’original », absents du fork.                                                                                                                                                                                                                    |
| `b0d8e4b3` | `61c46f66`              | Couleur autour de la page, choisie dans Réglages → Canvas, avec couleur personnalisée. La galerie, la grille et l’original de ce commit ne sont pas réintroduits.                                                                                                                                                                                                                   |
| `cfbd43b3` | `466602f7` + `4c04dcd2` | Documentation des touches de zoom ; le second commit local aligne seulement les tableaux produits. La note sur les dispositions de clavier non-US est omise : le fork n’a pas `useKeyboard`.                                                                                                                                                                                        |
| `a10861f2` | `9599aada`              | Documentation de la taille native d’un PDF scanné.                                                                                                                                                                                                                                                                                                                                  |
| `45049dac` | `755e2070`              | Baguette magique (`W`) et tampon de duplication (`S`), avec leurs options, leurs notices, le protocole IPC et `Checkbox` dans `@koharu/ui`. Le commit amont touchait aussi Grid, Block, Facing et Ruby, venus de commits déjà écartés : ces parties ne sont pas reprises. Le protocole est étendu à la main car le générateur amont supprime des types encore utilisés par le fork. |
| `65a905d9` | `0e640bd8`              | Documentation EN/JA/ZH de la baguette et du tampon et de leurs raccourcis, sans les sections grille/règles ni le raccourci Block K, absents du fork.                                                                                                                                                                                                                                |
| `d84762cc` | `015b61a8`              | En-têtes `ggml.h` et bindings `koharu-llama-sys` alignés sur llama.cpp b12973.                                                                                                                                                                                                                                                                                                      |
| `8f2d5cbd` | `34080c20`              | Qwen 4 35B A3B dans le catalogue local, avec ses variantes, ses téléchargements découpés et la documentation des modèles.                                                                                                                                                                                                                                                           |

## Écartés

| Amont                              | Raison                                                                                                                                                                                                                                                                                                                    |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `8986abb7`                         | Suite directe de la distorsion/perspective de `1c4d689a`, volontairement écartée : le fork n’a ni `Mode::Distort`/`Perspective`, ni `Control::onto`, ni le format projet 1.4.0. Aucun code conservé.                                                                                                                      |
| `0949be2c`                         | Réécrit la traduction sur une API `rig-memory` plus récente que celle du fork (`CompactionPolicy`, profil de chapitre, annulation). Nécessiterait une réécriture architecturale du pipeline de traduction.                                                                                                                |
| `bf2f5ed0`, `843a84f5`, `724b96d0` | Releases 0.108.0, 0.109.0 et 0.110.0 : version workspace, `Cargo.lock`, changelog et manifeste release-please amont, aucun code produit. Le fork garde sa propre ligne de version.                                                                                                                                        |
| `104bac69`                         | Règles, grille et alignement sur la grille : 38 fichiers, 1084 lignes, et dépend du modèle `Grid`/`Ruler`, du nouveau `Draft::new(&cx, sample)`, des modificateurs de transformation et d’un panneau Canvas avec grille absents du fork. Réintroduire ce commit reviendrait à réintroduire l’architecture canvas écartée. |
| `e8630149`                         | Ouverture d’un `.khr` par double-clic et import par « Ouvrir avec ». Dépend du module galerie retiré, de la signature `on_relaunch(args, directory)` et de `RunEvent::Opened`, absents du runtime CEF épinglé du fork. Les associations de fichiers et le CLI de lancement ne suffisent pas sans ce runtime.              |
| `b1adf6c6`                         | Documentation du profil couleur dans `how-it-works/projects.mdx` et `rendering.mdx`, supprimés par le fork.                                                                                                                                                                                                               |
| `a122ca22`                         | Partiellement porté : sa phrase « garder l’éveillé » dans `guides/processing.mdx` (EN/JA/ZH) s’applique sans la page `how-it-works/runtime.mdx`, supprimée par le fork. Seule la page supprimée reste écartée.                                                                                                            |
| `d57f93ca`                         | Raccourcis configurables : 23 fichiers, 634 lignes, et dépend d’un registre `useKeyboard` absent du fork.                                                                                                                                                                                                                 |
| `f0df99bb`, `3677efbe`             | Documentation et correction de libellé de Réglages → Clavier, dont la fonctionnalité `d57f93ca` n’est pas portée.                                                                                                                                                                                                         |
| `e6c0f73d`                         | Partiellement porté : sa section **Canvas → Background** est ajoutée à `reference/settings.mdx` (EN/JA/ZH), avec la couleur du canvas. Les règles, la grille, l’alignement et leurs réglages dépendent de `104bac69`, non porté, et restent hors du fork.                                                                 |
| `da923a45`, `8b261ab9`             | Releases 0.111.0 et 0.112.0 : numéro de version, `Cargo.lock`, changelog, manifeste release-please et notes amont, sans code produit hors les commits ci-dessus. Le fork reprend **0.112.0** dans ses propres fichiers.                                                                                                   |

## Vérifications

- `cargo fmt --all -- --check` : 0.
- `cargo check --workspace --all-targets` : 0.
- `cargo test -p koharu-canvas -p koharu-batch -p koharu-image` : 54/54, 23/23 et 3/3. Le test `koharu-image` insère un profil ICC Adobe RGB dans un PNG, vérifie la conversion en sRGB (`128, 0, 0` → `150, 0, 0`) et l’identité des pages sans profil ou déjà sRGB. Les tests canvas couvrent la baguette à travers le lettrage et le tampon, avec et sans **Aligné**.
- `tsc --noEmit` sur `packages/koharu`, `packages/ipc` et `packages/ui` : 0.
- `bun run test` : 40/40, 13 fichiers.
- `bun run build` : exe et sidecar 0.112.0 ; exe `58523663…` (128 274 432 octets), sidecar `bf221b03…` (69 576 704 octets).
- Paquet : 236 fichiers, zip `a5bf7606…` (275 220 129 octets), `dist/SHA256SUMS` 237 entrées, `sha256sum -c` OK.
- App installée : `koharu` 0.112.0 et `koharu-batch` 0.112.0 ; projet `mt2-live` ouvert, baguette et tampon sélectionnables, options visibles ; captures `docs/proof/ui-0.112.0/`.
- Persistance : tolérance de la baguette réglée à 77, app fermée proprement puis relancée, valeur retrouvée à 77 ; remise à 32 ensuite. La couleur du canvas et les options du tampon sont dans le même `partialize`.
- Releases/tags : `v0.112.0` est la seule release et le seul tag du fork ; les neuf précédents ont été supprimés après publication.

## Défauts trouvés et corrigés pendant la vérification

Le menu Affichage affichait `Ctrl+EQUAL` et `Ctrl+MINUS`, car `shortcutLabel` mettait en majuscules le nom du code clavier. `packages/koharu/lib/shortcuts.ts` mappe maintenant `Equal` et `Minus` vers `=` et `-` ; l’exe a été reconstruit et la capture finale montre `Ctrl+=` et `Ctrl+-`.

La couleur du canvas revenait à « Thème » après rechargement. `useKoharuStore` est enveloppé dans `persist`, avec un `partialize` limité aux préférences durables : `canvasColor`, `customCanvasColor`, `wand` et `stamp`. Le reste du store (sélection, runs, caméra) n’est pas écrit. Vérifié sur une page réelle après `location.reload()` pour la couleur et après redémarrage complet pour la tolérance.

## Limites

- La grille, les règles, l’ouverture par l’OS et les raccourcis configurables restent hors du fork ; ils sont écartés avec leur dépendance architecturale, pas reproduits partiellement.
- Le paquet macOS a échoué sur le certificat de signature (`SecKeychainItemImport: Unable to decode the provided data`), pas sur le code. Le job macOS a depuis été retiré de la matrice de release : sans `.p12` valide, il ne peut produire d’app signée. La matrice a réussi sur Windows, Ubuntu x86_64 et Ubuntu ARM ; `latest.json` contient Linux et Windows, sans `darwin-aarch64`.
- `weights_bytes` ne lit que la première partie d’un GGUF découpé, comportement repris de l’amont ; Qwen 4 (environ 50 Go, non utilisé pour la traduction) n’a été ni téléchargé ni chargé.

## Rattrapage postérieur à 0.112.0 (4/12/2026)

`upstream/main` = `26e2eb45`, stable après un fetch et `git ls-remote`. Aucune nouvelle release au-delà de 0.112.0.

- `e5ca373f` → `57df4516` (trailer) : les docs EN/JA/ZH disent qu’un stylet règle la largeur du pinceau par sa pression et que son extrémité gomme efface comme **Eraser**. Les trois passages sont adaptés au texte local du fork.
- `26e2eb45` **écarté** : skew, distorsion et perspective, et export PSD des textes déformés. `Mode::Distort`/`Perspective` et l’export PSD de texte déformé n’existent pas dans le fork ; ce commit documente une fonctionnalité hors périmètre. Aucun code n’est porté.

## Nouveaux commits amont du 4/12/2026 (`4361bc06`, `bda45309`)

`upstream/main` = `bda45309`, vérifié par `git ls-remote` ; deux commits après `26e2eb45`, aucune release au-delà de 0.112.0. Aucun code produit.

- `4361bc06` **partiellement porté** : `TypeBar` et `mod+v` existent déjà, donc le quickstart EN/JA/ZH renvoie à la barre affichée à côté du texte et les trois `reference/shortcuts.mdx` listent `Ctrl+V` / `Command+V`. Écartés faute de fonctionnalité : déplacement au clavier (aucune touche flèche gérée), export JPEG et WebP (`ExportFormat` = `Png`/`Psd`/`Cbz`), lien `how-it-works` (pages supprimées), reformulation sans changement de sens du paragraphe pinceau.
- `bda45309` **écarté** : correction de front matter de `how-it-works/rendering.mdx`, absente du fork ; aucune autre page du fork n’a d’apostrophe dans une description à guillemets simples.

## Fenêtre amont close (4/12/2026) — `bda45309`

`upstream/main` = `bda45309`, identique à la frontière déjà traitée et à `git ls-remote` ; `git rev-list --count bda45309..upstream/main` = 0. Aucun commit à porter ni à écarter dans cette passe. Le dernier portage est vérifié intact : les lignes de `4361bc06` sont présentes dans les six pages EN/JA/ZH, `mint validate` passe le build strict et la validation, `oxfmt --check` est propre sur les six pages et les quatre fichiers de formatage, et `bun run check` signale 25 fichiers — les 24 copies shadcn vendorisées et `packages/ipc/src/protocol.ts` généré.
