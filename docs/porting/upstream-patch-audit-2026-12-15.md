# Portage amont du 15/12/2026 — `bda45309` → `d1eed28e` (0.122.5)

Frontière vérifiée : `upstream/main` = `d1eed28e47ccf3b38504f8f4ec892722af3ff974`, commit de release **0.122.5** du 15/12/2026 18:01 +0900. `git rev-list --count bda45309..upstream/main` = **215** commits. Le fork et l’amont n’ont toujours aucun ancêtre commun ; le tri se fait par sujet, code et tests dans un worktree jetable, jamais par ascendance.

Sur ces 215 commits : **40 portés** (39 cherry-picks référencés dans les trailers, plus `cac91b1e` dont seuls les tests sont adaptés dans `d9c1b4ae`), **175 écartés** (31 releases amont, 63 montées de dépendances, 3 métadonnées/CI, 78 autres). Chaque commit écarté est couvert ci-dessous ; aucun code d’un commit écarté n’est conservé. Les adaptations et compléments locaux sont regroupés dans les commits `0be737d4` (UI), `d9c1b4ae` (tests rendu), `4b35f943` (docs EN/JA/ZH), `f9f215c1` (formatage), `6efc66d3` (redraw bureau) et `82eccbd2` (rendu PSD et ordonnancement de `finish_typing`).

## Portés

| Amont | Local | Sujet et adaptation |
| --- | --- | --- |
| `2d22ab8b` | `29b104a1` | Lire et écrire les secrets sur un thread bloquant, un appel à la fois, pour qu’un trousseau OS verrouillé ne bloque plus les workers async ; adapté aux fournisseurs hébergés du fork (Grok, LM Studio, ChatGPT, OpenAI-compatible ; Copilot absent). |
| `672e0015` | `5da04d61` | Montrer et cacher un calque verrouillé comme Photoshop, et n’offrir que les contrôles permis par les verrous (scène, panneau de calques, menu Edit, suppression) ; adapté à `LayersPanel`/`TitleBar` du fork, sans la mise à jour des sources du README scène. |
| `ee924be6` | `7496c109` | Retirer `repeat_penalty` des modèles locaux généraux, qui laissaient des traductions vides. |
| `6744cd97` | `64ebd1ef` | Épingler Qwen 4 35B A3B à une révision du Hub qui existe encore. |
| `a251313f` | `25187e43` | Demander à ChatGPT les modèles de Codex 0.177.1 (GPT-6.3 Astra). |
| `fab26566`, `efbb1842` | `d258062e` | Clés zéro-paddées (`001`…), page redemandée quand un texte est vide (`Blank`/`Asked`), 1 nouvel essai hébergé et 0,4 s puis 0,8 s en local. Tests `keys`/`answers` et README pipeline adaptés au fork. |
| `f90d5027` | `56d77ae9` | Limiter une requête locale au nombre de tokens du prompt et s’arrêter si prompt + sortie dépasse le contexte. |
| `8a85cac5` | `09636b06` | Décoder les couches CPU d’un modèle local sur un thread par cœur physique, plafonné à 8 (`num_cpus` ajouté au workspace et à `koharu-llm`). |
| `e969de76` | `a115f215` | Appliquer le tone match de l’inpaint seulement hors du masque. |
| `c720fe06` | `d3ad3359` | Blunder les glyphes voisins d’une zone OCR en une passe sur les masques (médianes par histogramme). |
| `cf77a6b7` | `b4b6c074` | Ne plus paniquer en prévenant le scheduler que le runtime est arrêté. |
| `d0d19f80` | `11534829` | Attendre qu’un chargement de modèle sorte du runtime à l’arrêt (mutex `parking_lot` du fork). |
| `d72346c2` | `9899574a` | Libérer la texture canvas d’un GPU perdu et faire échouer la configuration d’une surface sur un GPU perdu. |
| `5f05cd27` | `cd8c238b` | `inpaint/write.rs` : effacer les tuiles sans décalage et rendre les pixels sans l’ancien offset ; test adapté à `Session::create(path)` et au projet possédé du fork. |
| `f446f361` | `b823b655` | Garder le fichier `.lock` d’une version supprimée, pour qu’un processus en attente et le suivant ne tiennent pas le même verrou. |
| `40f3ef1b` | `9bcca68a` | Placer un tiret sur le premier octet de sa dernière lettre (panique en vertical et justifié après une lettre de deux octets). |
| `2d696565` | `26edfe5f` | Laisser un emoji PNG couleur blanc et dessiner le reste de la page ; docs typesetting EN/JA/ZH complétées dans `4b35f943`. |
| `09151c3c` | `4b638e54` | Décoder les images jusqu’aux limites du renderer via `image_reader` (`MAX_PIXELS`, `max_alloc` à 1 Gio de RGBA) ; adapté au renderer retenu du fork et à `stages/mod.rs`. |
| `18b519d8` | `ed5a077c` | `Renderer::passing()` pour les miniatures et exports : réutilise le cache sans y ajouter les pages dessinées ; adapté à `Renderer`/`Inner` du fork. |
| `50b6c145`, `4eb5b9bd` (+ `cac91b1e`) | `42a62969` (+ `d9c1b4ae`) | Mettre debout une lettre latine isolée ou un mot de capitales et chiffres en texte vertical ; tests `itemize` ajoutés, tests `arrange`/`draw` adaptés avec un mot en minuscules car le fork n’a pas `Span.orientation`. |
| `9b155704` | `0a589b73` | Un geste s’arrête quand son propre bouton est relâché ; les autres boutons pressés pendant le geste ne changent rien. Adapté au champ `typing.dragging` du fork, test canvas ajouté. |
| `bd354166`, `b42dd7ad` | `6473e6f2` | Ignorer les fichiers `._*` de macOS à l’import et proposer les filtres de pages et CBZ dans les deux casses sous Linux ; adapté à `ordered_page_files` et au dialogue CBZ du fork. |
| `769ed4c3` | `87ee73b9` | Committer le texte en cours de saisie avant un export, une fermeture de projet, une ouverture ou la fermeture de l’app ; `Canvas::session()` et `finish_typing` asynchrone adaptés au fork. |
| `7c90600f` | `a1e4ab76` (+ `0be737d4`) | Désactiver Edit et View quand Réglages est ouvert (le fork n’a pas de lecteur) ; sélecteur `settingsOpen` ajouté. |
| `79ef844e` | `bbf79f70` | Un seul handle de presse-papiers pour copier/coller dans le canvas (X11 perdait le texte copié) ; handler `RunEvent::Exit` adapté au builder du fork. |
| `909b5ebc` | `5d25fdbb` | Encoder les pages exportées en parallèle (rayon) par lots, tout en les dessinant dans l’ordre ; adapté à l’export PNG/PSD/CBZ du fork. |
| `1e518573` | `b214812c` | Scène : ne plus lire ni décompresser les anciennes tuiles qu’un écrit remplace entièrement. |
| `bce26d1d` | `e4058d92` (+ `6efc66d3`) | Ne redessiner le canvas que pour un changement qui nomme une page affichée ou en retire une ; adapté à `settle()` mono-page du fork. |
| `8459c6dd` | `eb98e556` | Réinitialiser le zoom d’interface au chargement, pour que Chromium ne garde pas un zoom qui rétrécit le canvas. |
| `e54c1d75` | `938e36fe` | Envoyer directement au transport une enveloppe Sentry illisible plutôt que de paniquer. |
| `d418296a` | `65e0b56f` | N’envoyer le texte IME qu’au champ focalisé (plus de `、` dans un champ flou après un clic canvas). |
| `9ee491e3` | `7bb0b737` | Couper l’entrée vers le navigateur CEF en fermeture quand ses frames repassent en logiciel. |
| `ece79600` | `cd15e2ea` | Un clic hors du texte saisi ne fait que le committer, comme Photoshop. |
| `3a5f2f18` | `99a54932` | Story ne saute plus en remontant sur des pages pas encore mesurées. |
| `439fd5eb` | `16f28a1f` (+ `0be737d4`) | Story garde sa page focalisée par son id à la suppression de pages ; test adapté au `ProjectView` sans `meta` du fork. |
| `71c289e1` | `0ca619a3` | Réduire une miniature très large à la limite de largeur WebP (16 383 px) au lieu de paniquer à l’encodage. |

## Écartés

| Amont | Raison |
| --- | --- |
| 31 commits `chore(main): release 0.113.0` … `0.122.5` (dont `d1eed28e`, `03336eae`, `13e2296b`, `54e39658`, `fa9ea629`, `4bfc6517`, `d72fc4d7`, `11d7b199`, `ea3fc6b8`, `46643c03`, `e3d51bb4`, `048d0f15`) | Releases amont : version workspace, `Cargo.lock`, changelog, manifeste release-please et notes, sans code produit. Le fork garde sa propre ligne 0.112.0. Liste vérifiable : `git log --grep='chore(main): release' bda45309..upstream/main --format=%h`. |
| 63 commits `chore(deps*)` + `8a0a88c2` (sponsors) + `9003ecc7`, `ced93cad` (CI) | Montées de dépendances et métadonnées/CI amont, hors code produit du fork (le fork épingle ses propres versions). |
| `c161b78e` | FLUX.3 Klein : déjà couvert, le fork plafonne déjà ses références à `REFERENCE_AREA = 1024*1024` dans `flux3_klein/processor.rs`. |
| `5dd373c1`, `619ce143`, `49266eae`, `e66283bc`, `511aa3c1` | Ideogram 4.6, Qwen-Image 2.1 Turbo/Uncensored et leurs réglages : ces modèles et leurs inpainteurs n’existent pas dans le fork. |
| `cd75d773`, `403e219f` | PLaMo 3 Translate : modèle et plomberie absents du fork. |
| `78d354ae` | Montée de `rig` 0.48.0-rc.1 : non retenue dans cette passe. |
| `ec1c4e02` | Repli du contexte du drafter MTP et du projecteur : s’appuie sur le wrapper llama.cpp amont (`files.device` en `Device`, `with_load_mtp`, `new_context_with_ctx_other`, `Size` mutable), absent du wrapper épinglé du fork (llama.cpp b12973) ; non adaptable sans mise à jour du runtime. |
| `42f43abd` | Fournisseurs Copilot/OpenCode et connexions rig : fournisseurs absents du fork. |
| `2f2a0bd2`, `434ed306`, `ac42391c`, `9be3e866` | Montées des runtimes natifs stable-diffusion.cpp / llama.cpp / koharu-llama : synchronisation dédiée (skill `runtime`), hors cherry-pick fonctionnel. |
| `391480d5`, `5996894e`, `ef4599e3` | AVIF et JPEG XL : formats absents de l’import et de l’export du fork (PNG/JPG/WebP/PDF/archives ; PNG/PSD/CBZ). |
| `9e318994`, `efebacdd` | Long strip et galerie : fonctions absentes du fork. |
| `b4733e54`, `a6eb9734` | Export JPEG (pas de variante JPEG dans `ExportFormat`) et nommage des exports d’après les fichiers de page avec confirmation : contraire au nommage numérique et à la sortie batch du fork. |
| `be7f2755` | Page Matériel (GPU utilisés/inaptes) absente de Réglages et du rail du fork. |
| `6fa13491`, `386ee929`, `37d13fb8` | Dossiers de migrations et masques de calques/clean-up en raster : format de scène et panneau de calques du fork différents. |
| `8234d3a4`, `be2aa3b3`, `d9e62866` | Text block box et `Background.region` : structures absentes de la scène du fork. |
| `a7a99abe`, `f484a9e3`, `99c68684` | PSD via `craft-psd` : le fork utilise son propre crate `koharu-psd` sans cette dépendance. |
| `dcfc2de8` | Optimisation des rooms/placement et de la mesure haute résolution (386 insertions) : refonte lourde non retenue dans cette passe, faute de mesure avant/après sur ce poste (règle Performance d’AGENTS.md) ; à reprendre dans une passe dédiée avec benchmark. |
| `25f2d135`, `847ffa14` | Refonte de l’écrivain des réponses d’historique de traduction et mise en page « one-line » : dépend de la nouvelle grammaire de sortie locale de l’amont, absente du fork. |
| `9cc88071`, `eef03dbc`, `0076fec6`, `e9530e4f`, `5e713337`, `d8edd032`, `73a55ef2`, `9fcb0c97`, `4ea4440e`, `fd7f5ec1`, `2af1cdb7`, `52ec0b9a`, `2e5a4670`, `7eae1c18`, `f7502f45`, `ecab1454` | Nouvelles fonctions/refactors de frappe, texte et outils (rotation de vue, tabulations, tracking, leading, orientation par plage, outil Texte auto, copies/déplacements, raccourcis) : ils s’appuient sur le système de texte/outils amont plus récent que le fork (pas de `Span.orientation`/`tracking`, pas d’`Effect::Tool`, `Draft`/`Typing` différents). |
| `689dd784`, `220f497b`, `353f1dcc`, `f71a2b2e`, `c8f8f642`, `a8677ba9`, `48a52a69` | Conflits avec l’UI/store du fork, antérieure (sans lecteur, extensions, agent, `meta`/`revision`, `selectedPages` exportable, lecteur d’erreurs) ; non adaptés cette passe. |
| `09bd4dcf` | Aide de debug liée à `d8edd032` (état de glissement de frappe) absent du fork. |
| `90fda9fa`, `48c2c7ec` | Outils agent/MCP amont (`view_page`, import/export par l’agent, déchargement de modèles) : schéma d’outils et fonctions absents du fork. |
| `4932db91`, `d872b9aa`, `7ca69382` | Menu contextuel du navigateur retiré par une version du runtime Tauri épinglée par l’amont, différente de celle du fork. |
| `392cc516` | Relance via Explorer sous élévation Windows : le fork n’utilise pas l’élévation. |
| `29bdcfcd` | Chemin des fichiers de licence du packaging amont (`_up_/_up_`), différent du paquetage du fork. |
| `ae750912` | Renommage de l’application en Koharu : le fork s’appelle KoharuBatch. |
| `944e8bb3`, `5efdc979`, `b71daed1`, `1921bb51`, `ef05a537` | macOS uniquement (déclarations d’usage, macOS 26, pinch trackpad, touches Option, mémoire libtorch Mac). |
| `fab6d902` | Exemple CLI du pipeline (`--target`, polices par défaut) : hors fonctionnalité de l’application. |
| `b3663a1f`, `71c91586`, `e3d1d4d8`, `dca6e797`, `d910fc30` | Documentation de fonctions/pages absentes du fork (AVIF/JXL, galerie, lecteur, CMake/NASM, licences de modèles). |

## Vérifications

- `cargo fmt --all -- --check` : 0 (après `f9f215c1`).
- `cargo check --workspace --all-targets` : 0.
- `cargo test -p koharu-renderer` : 53 tests unitaires + 14 tests d’intégration, 0 échec.
- `cargo test -p koharu-canvas -p koharu-batch -p koharu-pipeline` : 55/55, 23/23 et 39/39.
- `cargo test -p koharu-llm hosted` : 7/7 ; `cargo test -p koharu-scene -p koharu-config` : 53 tests (13 + 1 + 2 + 17 + 6 + 7 + 3 + 4), 0 échec.
- `tsc --noEmit` sur `packages/koharu`, `packages/ui` et `packages/ipc` : 0.
- `bun run test` dans `packages/koharu` : 14 fichiers, 42 tests, 0 échec (dont le test `removableLayers`).
- `oxfmt --check` sur les fichiers TypeScript touchés : propre.
- `mint validate` dans `packages/docs` : `success build passed`, `success validation passed`.
- Limites : les changements d’interface (menus désactivés dans Réglages, contrôles des calques verrouillés) n’ont pas été vus dans une capture ; le bureau et le runtime Tauri ont été compilés et leurs fonctions pures testées, mais pas lancés dans une session graphique.
- À la fin de la passe de portage, aucun paquet ni release reconstruit : la version publiée du fork restait 0.112.0. La release **0.112.1** a été construite ensuite depuis `main` (voir `HANDOFF.md`, « Release 0.112.1 ») ; les versions amont 0.113.0 à 0.122.5 ne sont pas vendues comme publiées par le fork.

## Release 0.112.1

- Tag `v0.112.1` (`56c5c2ac`) et release GitHub `KoharuBatch 0.112.1` publiée le 15/12/2026, marquée Latest. Paquet portable Windows x64 : `koharu.exe` `2f20d699…` (128 732 160 octets), sidecar `4ce0d1f2…` (69 911 552), zip `5b254d91…` (274 533 107), 236 fichiers ; `SHA256SUMS` (237 entrées) et `SHA256SUMS-assets` vérifiés, digests GitHub identiques.
- Matrice CI : run Release `49549219362` réussi sur `ubuntu-24.04`, `ubuntu-24.04-arm` et `windows-latest` (17 assets CI : paquets Linux deb/rpm/AppImage x86-64 et ARM64, installateurs Windows MSI/NSIS et leurs `.sig`, plus `latest.json` ; 22 assets au total). `latest.json` : version `0.112.1`, 11 plateformes, notes de release ; endpoint `releases/latest/download/latest.json` vérifié.
- Signatures minisign : clé de l’updater du fork `DC1B056003E111F0` (`crates/koharu/tauri.conf.json`, Ed25519 `8ee2e061…`) ; endpoint configuré → `latest.json` 0.112.1 (SHA-256 `c3826e4d…`, identique à l’asset GitHub). Les 11 entrées de plateforme et les 8 artefacts distincts sont valides (1 808 596 863 octets : `ED` pré-haché BLAKE2b-512, identifiant de clé, signature globale, `version:0.112.1`, `file:<nom>`, `.sig` identiques à `latest.json`, SHA-256 = digests GitHub ; test négatif rejeté). Le binaire portable non empaqueté sélectionne `windows-x86_64` (MSI) ; les assets manuels exe/sidecar/zip ne sont pas dans `latest.json` et n’ont pas de signature minisign. `requireSignedVersion` est activé dans `crates/koharu/tauri.conf.json` (modification postérieure au build 0.112.1) ; vérifié après activation : les signatures des 11 entrées de plateforme et des 8 artefacts 0.112.1 portent `version:0.112.1` et restent acceptées, une signature sans version ou avec une autre version est rejetée ; test réel du plugin épinglé (mock Tauri, config du dépôt) : `Config` désérialisée à `true`, check + download + verify du MSI 0.112.1 OK, signature sans version rejetée (`MissingSignedVersion`) et version différente rejetée (`SignedVersionMismatch`).
- Correctif clippy `05ee8224` (après le tag, sans changement de comportement) : `Box<Usage>` dans `Asked::Done` et `return` retiré dans `turn.rs` ; `cargo fmt --all -- --check` 0, `cargo clippy -- -D warnings` 0, `cargo test -p koharu-pipeline` 39/39, Lint et Test verts sur `main`. Installation locale `D:\Codex\KoharuBatch` remplacée le 15/12/2026 (binaires 0.112.0 sauvegardés dans `_backup-20261215-1523-pre-0.112.1/`), puis vérification visuelle dans l’app installée (CDP) : menus Édition/Affichage désactivés dans Réglages, contrôles des calques verrouillés ; 12 captures dans `docs/proof/ui-0.112.1/` (limites : canvas natif absent des captures CDP, calques du projet de test ajoutés par IPC).
