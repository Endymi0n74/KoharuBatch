# Portage amont du 29/12/2026 — `d1eed28e` → `6a19d11d` (0.128.0)

Frontière vérifiée : `upstream/main` = `6a19d11d071256b4fb6d499467452b6880806890`, release **0.128.0** + montées de dépendances du 29/12/2026. `git rev-list --count --no-merges d1eed28e..upstream/main` = **134** commits. Le fork et l’amont n’ont toujours aucun ancêtre commun ; le tri se fait par sujet, code et tests.

Sur ces 134 commits : **8 portés** via 9 commits locaux (`630a8309`, `2fd88306`, `beb46bf2`, `8d603e4d`, `4264197b`, `af18f7af`, `31866554`, `758344cd`, `e0d53c3a`), **126 écartés** (11 releases amont, 76 montées de dépendances, 1 sponsors, 38 autres). Chaque commit écarté est couvert ci-dessous ; aucun code d’un commit écarté n’est conservé. Les commits portés portent le trailer `(cherry picked from commit …)` ; les adaptations sont notées dans le tableau.

## Portés

| Amont | Local | Sujet et adaptation |
| --- | --- | --- |
| `610c7095` | `630a8309` | Compter les octets d’un téléchargement à leur arrivée et terminer un téléchargement annulé (`Activity::arrived`/`lost`, `Drop` du `Transfer`) ; cherry-pick propre, test `a_cancelled_transfer_is_over`. |
| `b95750b2` | `2fd88306` + `beb46bf2` | Ajouter Qwen 4 35B A3B Uncensored (HauhauCS) au catalogue local et au README ; entrée replacée après `qwen3.8-27b-uncensored`, avec les modèles non censurés du fork. |
| `97865d03` | `8d603e4d` | Docs EN/JA/ZH : lister les variantes non censurées par taille ; texte adapté au catalogue du fork (pas de PLaMo 3 Translate). |
| `980757e8` | `4264197b` | Décrire `Ref` brièvement dans le schéma de l’outil `edit` de l’agent pour que les outils tiennent dans leur budget ; cherry-pick propre, test `edit_offers_the_ops_agents_send`. |
| `9a3870dd` | `af18f7af` | Garder G-SYNC désactivé pour KoharuBatch par un profil dans le pilote NVIDIA (clignotement OLED) : `nvidia-profile` 0.2.0 ajouté au workspace et au bureau, `Cargo.lock` régénéré (`nvidia-profile-sys` 0.1.0), `screen/gsync.rs` et README adaptés au nom KoharuBatch, module `cfg(windows)` dans `screen/mod.rs` et appel `spawn_blocking` dans `lib.rs`. |
| `5354d309` | `31866554` | Accepter les pilotes NVIDIA à partir de CUDA 13.0 : `MIN_DRIVER_VERSION` 13030 → 13000 dans `crates/koharu-runtime/src/hardware/cuda.rs`, commentaire amont repris ; README et docs `hardware` EN/JA/ZH alignés sur CUDA 13.0 et le pilote R580 (au lieu de 13.3/R610). |
| `de38f893` | `758344cd` | Afficher la fenêtre après le premier rendu de l’interface (`revealed`, `reveal()`, appel depuis `take_shared`, garde Wayland dans `present()`, plus de `show()`/`set_focus()` dans `paint.rs`) et garder l’écran de démarrage jusqu’à la lecture du projet (`StartupBoundary` sur `useProject(initialized).data`, `KoharuApp` sans écran « opening ») ; adapté au fork (`ActivityCenter` conservé) et aux 13 locales (`startup.opening` retiré). |
| `c2fdec09` | `e0d53c3a` | Menu contextuel agissant sur toute la sélection de pages ou de calques : `LayerActions`/`layerActions` dans `document.ts`, nouveau `LayersMenu.tsx`, `LayersPanel` (`onMenu`, `openMenu`), `PageRail` (sélection multiple, `PageActions`, `DeleteDialog`), clés `layers.actions.*` et `navigator.deleteSelected*` reprises de l’amont dans les 13 langues, test `layerActions` (14 fichiers / 45 tests) ; hunk docs `guides/processing.mdx` adapté (la page du fork n’a pas l’onglet One page) : le clic droit agit sur toutes les pages ou tous les textes sélectionnés. |

## Écartés

| Amont | Raison |
| --- | --- |
| 11 commits `chore(main): release 0.123.0` … `0.128.0` (`d381c764`, `5bf92bb7`, `5b5f20df`, `3b83dab2`, `00709800`, `8bdcd643`, `02e46fbd`, `1c0c5620`, `5fd84c36`, `86574ac2`, `fae88725`) | Releases amont : version workspace, `Cargo.lock`, changelog, manifeste release-please, sans code produit. Le fork garde sa propre ligne. |
| 76 commits `chore(deps*)` (dont `7e92a902`, groupement des montées rig) + `f624822e` (sponsors) | Montées de dépendances et métadonnées amont, hors code produit du fork (le fork épingle ses propres versions). |
| `380e6355`, `c10ee679`, `c941b12b`, `ed64131c`, `443b350e`, `6526dba2`, `218cd789`, `be233c8c` | Runtimes natifs : llama.cpp b13494/b13526/b13548/b13569, stable-diffusion.cpp master-1266/1275/1278, LibTorch 2.16 ROCm 10.2. Synchronisation dédiée (skill `runtime`), hors cherry-pick fonctionnel ; le fork garde ses runtimes épinglés. |
| `29d78c9b`, `4bbb6bfd` | Muse Glimmer 1.5 30B et sa variante non censurée HauhauCS : modèle absent du catalogue du fork. |
| `98aa38cf`, `23f4b994`, `4ec03406` | Index-Nailong 9B, Sakura 14B, Qingqiu-MT 9B, Ternary Bonsai 2.5 27B, Inkling 2 Mini et notes Sakura : modèles absents du catalogue du fork ; le retrait de LFM3 ne s’applique pas, le fork le garde. |
| `9c82ce9f` | Google Antigravity : fournisseur hébergé absent du fork. |
| `81281e9b` | Desktop pet : nouvelle fonction (crate et 46 fichiers) hors périmètre de ce portage. |
| `bae78498`, `33df1eca`, `620f99bb` | PaddleOCR-VL 1.8 (fine-tune manga) et refactor de l’étape recognize/chat template : PaddleOCR-VL absent du fork. |
| `7e5dff35` | Retrait de Baberu OCR et manga-ocr-ar : le fork n’a pas PaddleOCR-VL pour les remplacer et garde ses reconnaisseurs. |
| `6e7ed43a` | Boîte dessinée redevenant le bloc de texte : le fork n’a pas cet outil ni le flux `Effect` correspondant. |
| `f44a162d` | Réparation du calque sous le trait sans sélection : s’appuie sur la refonte inpaint/detect amont (`Effect::Inpaint` ciblant un calque, raster de réparation ajouté en bas de page) absente du fork, où `Effect::Inpaint` n’a pas de calque cible. |
| `1a997b01`, `90d2023e`, `727c7619`, `59fca157`, `5c993b19`, `311e7c03`, `8e2e3ff3`, `55a733cb`, `dfc09842` | Barre de style épinglée, recherche Ctrl+F et remplacement, styles sauvegardés, réglage par glisser (taille, interligne, interlettrage, bordure), raccourci Show Original maintenu, refactor du champ numérique et docs : s’appuient sur le système de texte/outils amont absent du fork. |
| `a4cb47a5` | Lecteur de long strip page par page : lecteur absent du fork. |
| `d18e8dbe` | Contexte trop petit pour un résumé : API `rig` 0.48 (`find_cut_point`, `may_keep_from`, `summary_request`) absente du fork (rig 0.46) ; `policy()` du fork plafonne déjà réserve et conservation au quart de la fenêtre. |
| `beb3d4f7` | Ordre de libération du brouillon MTP : wrapper `MtpSpeculative` non utilisé par le fork. |
| `ebf8f757` | Refactor de lecture locale (réponse et balisage) : sans changement de comportement, dépendant des modules de lecture amont. |
| `fc75a12c`, `d2822302`, `c142aa4f`, `fb2c17d4` | Simplifications, runtime via crates `-sys`, ordre des imports, cargo-gc : refactors/outillage sans changement fonctionnel ou liés aux modules amont. |

## Vérifications

- `cargo fmt --all -- --check` : 0.
- `cargo check --release -p koharu-runtime -p koharu-agent -p koharu-llm -p koharu-scene` : 0 ; `cargo check --release -p koharu-desktop` : 0.
- `cargo test --release -p koharu-runtime a_cancelled_transfer_is_over` : OK ; `-p koharu-llm entries_are_unique_and_complete` : OK ; `-p koharu-agent edit_offers_the_ops_agents_send` : OK.
- `bun x tsc --noEmit -p packages/koharu/tsconfig.json` : 0.
- `bun run --filter @koharu/app test` : 14 fichiers, 45 tests, 0 échec (dont le test `layerActions`).
- `bun x oxfmt --check` sur les 7 fichiers TS/TSX et les 13 locales modifiés : propre.
- `mint validate` dans `packages/docs` : `success build passed`, `success validation passed`.
- `bun run --filter @koharu/app build` : 0 ; `cargo build --release -p koharu` : 0.
- UI (CDP 9335, exe du build dans un dossier jetable, frontend bâti servi sur `localhost:3000`, store temporaire, projet `ui-port-20261229` à 3 pages, 3 calques par page plus 3 de plus sur la Page 1) : écran Projets au démarrage ; 2 pages sélectionnées (« Sélection : 2 ») → menu Détecter, Reconnaître, Retoucher, Traduire, Supprimer ; « Supprimer » → boîte « Supprimer les pages sélectionnées ? … 2 pages … » (Annuler / Supprimer) ; 2 calques sélectionnés (lignes surlignées) → menu Masquer, Verrouiller, Supprimer. 4 captures et limites dans `docs/proof/ui-port-2026-12-29/README.md`. Projet, store et dossier d’exécution supprimés, aucun processus restant.
- Effet hors projet : le lancement de l’exe de test a exécuté `screen::gsync()` et créé dans le pilote NVIDIA le profil « KoharuBatch » (G-SYNC forcé hors service pour `koharu.exe`, base `nvdrsdb0.bin`/`nvdrssel.bin` sous `C:\ProgramData\NVIDIA Corporation\Drs` modifiée à 21:21) ; profil retiré le 29/12/2026 à 21:55 (`Profiles::delete` + `save`), vérifié après rechargement : `named(KoharuBatch)=None`, `find(koharu.exe)=None`.
