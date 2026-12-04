# Portage amont du 4/12/2026 — `1c4d689a` → `e6c0f73d`

Frontière vérifiée après `git fetch upstream --prune` et `git fetch upstream --tags` : `upstream/main` = `e6c0f73d8f90284df4ff98739052b896d707a569`, identique à `git ls-remote upstream refs/heads/main`. Le fork et l’amont n’ont toujours aucun ancêtre commun ; le tri se fait par sujet, `git cherry` et trailers, jamais par ascendance.

21 commits séparent `1c4d689a` (dernière frontière) de `e6c0f73d` : 8 sont portés intégralement, 2 le sont pour leur documentation applicable, et 11 sont écartés. Chaque écart est documenté ci-dessous ; aucun code d’un commit écarté n’est conservé.

## Portés

| Amont | Local | Sujet et adaptation |
|---|---|---|
| `311e17ac` | `5893f172` | Garder l’ordinateur éveillé pendant un run ou un téléchargement. Crate `keepawake` et garde dans `koharu-runtime`. |
| `9c0f18a9` | `7fd99c41` | Importer une page de PDF scanné à sa taille native, sans la redimensionner à la définition du PDF. |
| `4c333eb7` | `d04f573a` + `e2199a33` | Convertir une page importée de son profil ICC vers sRGB. Le fork partage la conversion dans le nouveau crate `koharu-image`, utilisé par l’import du bureau et par `koharu-batch` ; les tests batch lisent de vrais PNG. |
| `5881c8c0` | `3a90723f` | Largeur du trait selon la pression du stylet, gomme du stylet quelle que soit l’outil, fin du trait sur le bouton qui l’a commencé. La logique fork de l’outil Remove est conservée. |
| `a74acb7d` | `c375ece8` | Zoom `Ctrl+=`, `Ctrl+-` et `Ctrl+1`, aussi dans le menu Affichage. Pas de `checkForUpdates`, de règles, de grille ni d’« afficher l’original », absents du fork. |
| `b0d8e4b3` | `61c46f66` | Couleur autour de la page, choisie dans Réglages → Canvas, avec couleur personnalisée. La galerie, la grille et l’original de ce commit ne sont pas réintroduits. |
| `cfbd43b3` | `466602f7` + `4c04dcd2` | Documentation des touches de zoom ; le second commit local aligne seulement les tableaux produits. La note sur les dispositions de clavier non-US est omise : le fork n’a pas `useKeyboard`. |
| `a10861f2` | `9599aada` | Documentation de la taille native d’un PDF scanné. |

## Écartés

| Amont | Raison |
|---|---|
| `8986abb7` | Suite directe de la distorsion/perspective de `1c4d689a`, volontairement écartée : le fork n’a ni `Mode::Distort`/`Perspective`, ni `Control::onto`, ni le format projet 1.4.0. Aucun code conservé. |
| `0949be2c` | Réécrit la traduction sur une API `rig-memory` plus récente que celle du fork (`CompactionPolicy`, profil de chapitre, annulation). Nécessiterait une réécriture architecturale du pipeline de traduction. |
| `bf2f5ed0`, `843a84f5`, `724b96d0` | Releases 0.108.0, 0.109.0 et 0.110.0 : version workspace, `Cargo.lock`, changelog et manifeste release-please amont, aucun code produit. Le fork garde sa propre ligne de version. |
| `104bac69` | Règles, grille et alignement sur la grille : 38 fichiers, 1084 lignes, et dépend du modèle `Grid`/`Ruler`, du nouveau `Draft::new(&cx, sample)`, des modificateurs de transformation et d’un panneau Canvas avec grille absents du fork. Réintroduire ce commit reviendrait à réintroduire l’architecture canvas écartée. |
| `e8630149` | Ouverture d’un `.khr` par double-clic et import par « Ouvrir avec ». Dépend du module galerie retiré, de la signature `on_relaunch(args, directory)` et de `RunEvent::Opened`, absents du runtime CEF épinglé du fork. Les associations de fichiers et le CLI de lancement ne suffisent pas sans ce runtime. |
| `b1adf6c6` | Documentation du profil couleur dans `how-it-works/projects.mdx` et `rendering.mdx`, supprimés par le fork. |
| `a122ca22` | Partiellement porté : sa phrase « garder l’éveillé » dans `guides/processing.mdx` (EN/JA/ZH) s’applique sans la page `how-it-works/runtime.mdx`, supprimée par le fork. Seule la page supprimée reste écartée. |
| `d57f93ca` | Raccourcis configurables : 23 fichiers, 634 lignes, et dépend d’un registre `useKeyboard` absent du fork. |
| `f0df99bb`, `3677efbe` | Documentation et correction de libellé de Réglages → Clavier, dont la fonctionnalité `d57f93ca` n’est pas portée. |
| `e6c0f73d` | Partiellement porté : sa section **Canvas → Background** est ajoutée à `reference/settings.mdx` (EN/JA/ZH), avec la couleur du canvas. Les règles, la grille, l’alignement et leurs réglages dépendent de `104bac69`, non porté, et restent hors du fork. |

## Vérifications

- `cargo fmt --all -- --check` : 0.
- `cargo check --workspace --all-targets` : 0.
- `cargo test -p koharu-canvas -p koharu-batch -p koharu-image` : 51/51, 23/23 et 3/3. Le test `koharu-image` insère un profil ICC Adobe RGB dans un PNG, vérifie la conversion en sRGB (`128, 0, 0` → `150, 0, 0`) et l’identité des pages sans profil ou déjà sRGB.
- `tsc --noEmit` sur `packages/koharu`, `packages/ipc` et `packages/ui` : 0.
- `bun run test` : 40/40, 13 fichiers.
- `bun run build` : exe et sidecar 0.104.1 ; exe `412a7c57…` (128 268 288 octets), sidecar `93295f5b…` (69 598 720 octets).
- App installée : `koharu 0.104.1` et `koharu-batch 0.104.1` ; zoom exercé sur le projet `mt2-live` (`56% → 67% → 100%`, puis Ctrl+-, Ctrl+1 et Ctrl+0), couleur Gris clair conservée après rechargement et visible autour de la page ; captures `docs/proof/ui-0.104.1/`.

## Défaut trouvé et corrigé pendant la vérification

Le menu Affichage affichait `Ctrl+EQUAL` et `Ctrl+MINUS`, car `shortcutLabel` mettait en majuscules le nom du code clavier. `packages/koharu/lib/shortcuts.ts` mappe maintenant `Equal` et `Minus` vers `=` et `-` ; l’exe a été reconstruit et la capture finale montre `Ctrl+=` et `Ctrl+-`. Ce correctif local n’a pas d’équivalent amont direct : l’amont nomme la touche par la disposition du clavier via son `useKeyboard`, absent du fork.

L’audit a aussi trouvé que la couleur du canvas revenait à « Thème » après rechargement. `useKoharuStore` est maintenant enveloppé dans `persist`, avec un `partialize` limité à `canvasColor` et `customCanvasColor` ; le reste du store (sélection, runs, caméra) n’est pas écrit. Vérifié sur une page réelle après `location.reload()` : Gris clair reste choisi et la fenêtre native montre le fond gris autour de la page.

## Limites

- La grille, les règles, l’ouverture par l’OS et les raccourcis configurables restent hors du fork ; ils sont écartés avec leur dépendance architecturale, pas reproduits partiellement.
- Le paquet macOS de la release précédente a échoué sur le certificat de signature (`SecKeychainItemImport: Unable to decode the provided data`), pas sur le code. Ce n’est pas corrigé ici : le certificat doit être fourni dans les secrets du dépôt.
