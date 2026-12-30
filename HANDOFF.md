> État actuel (release **0.113.1** du 30/12/2026 : release de documentation, aucun code de l’application ne change depuis 0.113.0 ; `HANDOFF.md` enregistre la release 0.113.0, la campagne de vérification OCR/traduction et le défaut traducteur Auto) : exe `697e5bba…` (128 586 240 octets), sidecar `3b70d880…` (69 683 200 octets), zip portable `6cca18da…` (274 417 063 octets, 236 fichiers) ; tag `v0.113.1` sur `00907fae` (fusion squash de la PR release-please #8), paquet `dist/KoharuBatch-0.113.1-port103-windows-x64-portable/` et 5 assets Windows vérifiés sur la release GitHub `v0.113.1` (publiée le 30/12/2026 18:31:10Z, laissée non-Latest) ; l’installation locale `D:\Codex\KoharuBatch` reste en 0.112.1. CI Release `52819141492` encore en file GitHub Actions (aucun runner attribué) : installateurs CI, signatures et `latest.json` 0.113.1 pas encore publiés ; `v0.113.0` reste Latest pour que `releases/latest/download/latest.json` continue de servir le manifeste 0.113.0.

> Les sections suivantes décrivent l’historique 0.93.0 à 0.112.1, les décisions de release et le portage amont ; la section « Release 0.113.1 » ci-dessous détaille la dernière publication (documentation seule), puis celle de 0.113.0. Le portage amont `d1eed28e` → `6a19d11d` (section du 29/12) et l’alignement OCR ont été publiés dans la 0.113.0 le 30/12/2026.

Garde-fou « Latest » — checklist release
=========================================

- [ ] Ne marquer une release Latest qu’après publication et vérification de son `latest.json` : le 30/12/2026, `v0.113.1` marquée Latest sans `latest.json` a fait répondre 404 à `https://github.com/Endymi0n74/KoharuBatch/releases/latest/download/latest.json` et cassé la mise à jour des installations 0.113.0.
- [ ] Voie release-please : la release est créée en brouillon avec son tag (`draft: true`, `force-tag-creation: true` dans `.github/release-please/config.json`) ; le workflow Release la lance sur le tag et le job `publish` vérifie `latest.json` (version = tag, 11 plateformes, URL et signatures non vides, assets présents) avant de publier le brouillon et de le marquer Latest. Un échec de build ou de vérification laisse la release en brouillon et la version précédente Latest.
- [ ] Voie manuelle : créer la release avec `make_latest=false`, vérifier que `releases/latest/download/latest.json` sert toujours la version précédente, puis la passer Latest seulement après publication et vérification de son `latest.json` et de ses `.sig`.

Release 0.113.1 — 30/12/2026
=============================

- Contenu : release de documentation uniquement ; aucun code de l’application ne change depuis 0.113.0. Commits dans le tag : `f283c025 docs: record the 0.113.0 release and verified assets`, `72762911 docs: record the 0.113.0 verification campaign and translator default`, puis `00907fae chore(main): release 0.113.1 (#8)` (fusion squash de la PR release-please #8 ; `Cargo.toml`, `Cargo.lock`, `.github/release-please/manifest.json`, `CHANGELOG.md` à 0.113.1, 4 fichiers +31/−25). Le workflow Release PR n’ayant pas tourné (file GitHub Actions bloquée), la branche release-please n’a pas été régénérée : le bullet `72762911` (campagne de vérification et défaut traducteur Auto) a été ajouté à la main dans la section 0.113.1 de `CHANGELOG.md`, sans attendre release-please.
- Build local Windows : `bun run build` (`cargo tauri build --no-bundle`) exit 0 en 4 min 02 s ; `koharu.exe --version` et `koharu-batch.exe --version` répondent `0.113.1`. Exe `697e5bba5b96622e61972afb1fee343e408e34437caf2be3929724ff5823f750` (128 586 240 octets), sidecar `3b70d88021871f7deb1f756a78ce0a8253b153ce57588de2a4bc767055c4e23b` (69 683 200 octets).
- Paquet portable : `dist/KoharuBatch-0.113.1-port103-windows-x64-portable/` (236 fichiers, `LISEZ-MOI.txt` en 0.113.1, `projects/` vide) et zip `KoharuBatch-0.113.1-port103-windows-x64-portable.zip` (274 417 063 octets, SHA-256 `6cca18da14938eb2d21383e2779467fb1680d1057a1ebff64935e0bbade03bb1`, 239 entrées : 236 fichiers + 3 dossiers, deflate niveau 9) ; `dist/SHA256SUMS` (237 entrées : zip + 236 fichiers) vérifié par `sha256sum -c` ; `SHA256SUMS-assets` vérifié (exe, sidecar, zip). Le zip est 7,4 Mo plus gros que celui de 0.113.0 (274,4 vs 267,0 Mo) : compression zlib de Python au lieu de l’outil précédent.
- Release GitHub : tag `v0.113.1` sur `00907fae`, release `KoharuBatch 0.113.1` publiée le 30/12/2026 18:31:10Z puis laissée **non-Latest** (`make_latest=false` sur la release, `v0.113.0` remise Latest) tant que `latest.json` 0.113.1 n’est pas publié : marquée Latest sans ce fichier, `releases/latest` pointait sur `v0.113.1` et `latest.json` répondait 404, ce qui cassait la vérification de mise à jour des installations 0.113.0 ; `https://github.com/Endymi0n74/KoharuBatch/releases/tag/v0.113.1` ; corps français identique à `dist/RELEASE_NOTES-0.113.1.md`. Assets manuels ajoutés et digests GitHub égaux aux locaux : zip (`6cca18da…`), `koharu.exe` (`697e5bba…`), `koharu-batch.exe` (`3b70d880…`), `SHA256SUMS` (`3c3df89a…`, 32 347 octets), `SHA256SUMS-assets` (`5c5671a3…`, 279 octets).
- Blocage GitHub Actions : la release-please PR #8 a été fusionnée à la main (pas de workflow Release PR disponible) puis la release et le tag ont été créés par `gh release create` (l’événement tag a lancé `release.yml`). Tous les workflows de `KoharuBatch` déclenchés depuis 17:30 UTC sont restés `queued` sans runner (Release PR `52802890227`, Build/Test/Lint, dispatchs `52807399578`, `52810243420`, sonde `52810825665`, Release `52813669098`), alors que GitHub Status est opérationnel et que l’incident « Delays in Actions runner group updates » du jour est clos depuis 16:21 UTC. Actions désactivé/réactivé sans effet ; dispatchs et sondes annulés. Run Release `52819141492` (workflow_dispatch sur `v0.113.1`) laissé en file : il doit produire les 8 installateurs CI + 8 `.sig` + `latest.json` (11 plateformes) et les ajouter à la release. Aucun run Lint/Test/Build post-17:30 n’a tourné.
- Limites : pas de vérification des signatures minisign ni de `latest.json` 0.113.1 tant que le run Release n’a pas tourné ; `v0.113.0` reste Latest et `releases/latest/download/latest.json` sert le manifeste 0.113.0 (HTTP 200 vérifié après le retour en Latest), donc l’updater ne propose pas encore 0.113.1 ; installation locale toujours 0.112.1 ; commits de doc après le tag attendus (release-please ouvrira une PR 0.113.2 quand la file reprendra).

Vérifications post-release 0.113.0 et configuration Auto — 30/12/2026
===================================================================

- Configuration locale du traducteur : `D:\Codex\koharu-data\.koharu\config.toml` n’a plus l’override `model = "koharu/index-translate-9b"` dans `[pipeline.translator]` (sauvegarde `config.toml.bak-pre-auto-translator-20261230`, 1361 octets) ; `target = "fr"`, `instructions = ""`, `vision = false` conservés. L’éditeur n’a pas d’entrée Auto persistante : le défaut intégré `koharu/hy-mt2-7b:Q4_K_M` s’applique dans l’éditeur et le dialogue Batch garde son entrée Auto. Vérifié : TOML valide, `KOHARU_STORE=D:/Codex/koharu/store koharu-batch.exe models` → RTX 3070 8 Go, budget 6,4 GiB, `hy-mt2-7b:Q4_K_M` 6,2 GiB `yes`, `index-translate-9b:Q4_K_M` 7,3 GiB `no`, `auto koharu/hy-mt2-7b:Q4_K_M`. Interface non relancée (écriture d’un profil NVIDIA sous `C:\ProgramData` interdite sans accord).
- Veille traducteurs (30/12/2026) : rien de plus récent qu’Hy-MT3 dans le catalogue KoharuBatch ; candidats hors catalogue non intégrés (MiniTranslator-2B, PLaMo 3 Translate, Index-Translate-omni, etc.) ; Auto garde Hy-MT2 7B Q4_K_M sur 8 Go.
- Preuves OCR/traduction 0.113.0 : dossiers locaux non versionnés (sources MangaDex sous droits, `SOURCE.md` indique « ne pas redistribuer » ; journaux et chemins machine) — ne pas les committer dans le dépôt public.
  - `docs/proof/ui-0.113.0/` : sélecteur OCR vu à l’écran dans Paramètres → Pipeline (Hayai OCR par défaut, PaddleOCR-VL sélectionnable, config restaurée à l’identique).
  - `docs/proof/ocr-inference-0.113.0/` et `ocr-inference-0.113.0-clean/` : inférence réelle sur page de test ; Hayai propre sur 4/5 blocs de la page avec chevauchement (`...って...` parasite), 5/5 pour PaddleOCR-VL ; sur la page propre sans chevauchement, 4/4 exacts NFKC pour les deux.
  - `docs/proof/ocr-real-manga-0.113.0/` : planche Wikimedia CC BY-SA 3.0 (540 × 720) ; PaddleOCR-VL 8/8 blocs exacts NFKC (CER 0 %), Hayai OCR 7/8 (CER 0,79 %).
  - `docs/proof/ocr-hires-real-manga-0.113.0/` : six planches japonaises MangaDex (4 œuvres, 800 × 1133 à 3855 × 5432) ; CER de contenu 0 % pour les deux moteurs sur 35 blocs ; égalité NFKC 33/35 chacun (Hayai perd deux `……`, Paddle rend deux `〜` en `~`) ; l’avantage de Paddle n’est pas confirmé.
  - `docs/proof/ocr-furigana-sfx-0.113.0/` : planche *MAXED OUT!* ch. 1 p. 5 ; les deux moteurs ignorent les 2 furigana (0/17 kana) ; 1 seule des 3 onomatopées est détectée, lue correctement par les deux ; 8 blocs texte : Hayai 8/8 exacts NFKC, Paddle 6/8 (ponctuation).
  - `docs/proof/ocr-timing-0.113.0/` : médianes RTX 3070, étape `recognize` à chaud Hayai 277,8 ms contre Paddle 1 145,2 ms (×4,12) ; chargement 260,6 ms contre 953,3 ms.
  - `docs/proof/ocr-pipeline-timing-0.113.0/` : pipeline complet détection + reconnaissance à chaud Hayai 1 677,6 ms contre Paddle 2 578,7 ms (×1,54) ; à froid 2 146,9 contre 3 847,7 ms (×1,79).
  - `docs/proof/ocr-translation-0.113.0/` et `ocr-translation-multi-0.113.0/` : même traducteur Hy-MT2 7B Q4_K_M (fr-FR, température 0), six planches, 33 blocs texte traduits par passage ; 18 traductions identiques, 5 écarts de ponctuation, 10 écarts de contenu (Paddle meilleur 2, Hayai 1, 7 équivalents ou imparfaits) ; le contrôle Hayai change 17/35 traductions : Paddle ne traduit pas mieux de façon nette.
  - `docs/proof/ocr-translation-hymt3-iq2-0.113.0/` : Hy-MT3 7B IQ2 tient sur 8 Go (33/33 couches GPU, 452–531 Mio libres aux pics, aucun OOM) mais ne traduit pas mieux qu’Hy-MT2 7B Q4_K_M (sur 29 blocs divergents : Hy-MT2 mieux 6, IQ2 mieux 2, 21 équivalents ou imparfaits) ; le contexte plus grand consomme le gain de poids.

Release 0.113.0 — 30/12/2026
=============================

- Commit OCR : `9fe81c12 feat(ocr): add PaddleOCR-VL and align recognizers with upstream` (52 fichiers, +2570/−2947) poussé sur `origin/main` ; correction clippy `Model::HayaiOcr(Box<HayaiOcr>)` dans `crates/koharu-pipeline/src/stages/recognize/model.rs` ; preuve OCR `docs/proof/ocr-bench-2026-12-29/` versionnée. Contrôles : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, tests `koharu-config` 14/14, `koharu-llm` 49/49, `koharu-pipeline` 45/45, `cargo check -p koharu-batch`, `tsc --noEmit` app/ipc/ui, tests app 14 fichiers / 45 tests, `git diff --check` ; CI `main` Lint `52710227101`, Test `52710227116` et Build `52710227069` verts (4 plateformes).
- Release-please : PR #7 mise à jour en 0.113.0 + `CHANGELOG.md` puis fusionnée en squash (`913bede6 chore(main): release 0.113.0 (#7)`) ; `Cargo.toml`, `Cargo.lock`, `.github/release-please/manifest.json` et `CHANGELOG.md` à 0.113.0 ; workflow Release PR `52715545249` vert ; CI `main` post-fusion Test `52715545245` et Lint `52715545171` vertes.
- Release GitHub : tag `v0.113.0` sur `913bede6`, release `KoharuBatch 0.113.0` publiée le 30/12/2026 08:52:18Z, marquée Latest, 22 assets (`https://github.com/Endymi0n74/KoharuBatch/releases/tag/v0.113.0`) ; corps français (5 613 caractères) identique à `dist/RELEASE_NOTES-0.113.0.md`.
- Build local Windows : `bun run build` (`cargo tauri build --no-bundle`) exit 0 en 4 min 30 s ; `koharu.exe --version` et `koharu-batch.exe --version` répondent `0.113.0`. Exe `b40e075b01173dda7abefdecfed72c1d531ff80462964ab4f4a37ad01998e33e` (128 587 264 octets), sidecar `482aa0e68d9d6274bed7a5a828b614532572f900f19956f409d7ade5add0936d` (69 685 248 octets).
- Paquet portable : `dist/KoharuBatch-0.113.0-port103-windows-x64-portable/` (236 fichiers, `LISEZ-MOI.txt` en 0.113.0, `projects/` vide) et zip `KoharuBatch-0.113.0-port103-windows-x64-portable.zip` (266 976 351 octets, SHA-256 `7aa524bc27d629b4021eab2f679ab27da73c16112ee83f95e5145e517d2c02f3`, 239 entrées : 236 fichiers + 3 dossiers) ; `dist/SHA256SUMS` (237 entrées : zip + 236 fichiers) vérifié par `sha256sum -c` ; `SHA256SUMS-assets` vérifié (exe, sidecar, zip). Assets manuels ajoutés à la release : zip, `koharu.exe`, `koharu-batch.exe`, `SHA256SUMS`, `SHA256SUMS-assets` ; digests GitHub identiques aux locaux (zip `7aa524bc…`, exe `b40e075b…`, sidecar `482aa0e6…`).
- CI Release : run `52715610999` vert sur ses 3 jobs (`ubuntu-24.04`, `ubuntu-24.04-arm`, `windows-latest`) ; 8 artefacts distincts (1 807 892 373 octets au total) + 8 `.sig` + `latest.json` : `koharu_0.113.0_amd64.AppImage`, `koharu_0.113.0_aarch64.AppImage`, `koharu_0.113.0_amd64.deb`, `koharu_0.113.0_arm64.deb`, `koharu-0.113.0-1.x86_64.rpm`, `koharu-0.113.0-1.aarch64.rpm`, `koharu_0.113.0_x64-setup.exe`, `koharu_0.113.0_x64_en-US.msi`.
- `latest.json` : version `0.113.0`, `pub_date` `2026-12-30T09:34:05.788Z`, 11 plateformes (Linux x86-64/ARM64 : AppImage, deb, rpm et clé de base ; Windows x86-64 : NSIS, MSI et clé de base), `notes` = corps français de la release (5 613 caractères), SHA-256 `2eaf21903965139e4bee497a40bfb04876fb4ff1472bc49f1ffaadd01bfdcffc` (12 427 octets) ; `https://github.com/Endymi0n74/KoharuBatch/releases/latest/download/latest.json` répond `0.113.0` avec 11 plateformes et un contenu identique à l’asset.
- Signatures minisign : clé publique de l’updater du fork dans `crates/koharu/tauri.conf.json` (algorithme `Ed`, identifiant `DC1B056003E111F0`, clé Ed25519 `8ee2e06195610b286b62c2334245197be981d42108f87b021d0dd8138b8d26bb`) ; les 8 artefacts (SHA-256 égaux aux digests GitHub) et les 8 `.sig` (identiques aux 11 entrées de `latest.json`) sont valides : algorithme `ED` (Ed25519 sur BLAKE2b-512 du fichier), identifiant de clé, signature du commentaire de confiance, champs signés `version:0.113.0` et `file:<nom>`. Même portée que 0.112.1 : `requireSignedVersion` actif, les assets manuels du paquet portable ne figurent pas dans `latest.json`.
- Limites : le sélecteur OCR (`PipelinePreferences` → `recognizers`) n’a pas été vu à l’écran (le lancement de l’exe crée un profil NVIDIA sous `C:\ProgramData`) ; le téléchargement initial de PaddleOCR-VL depuis un store vide n’a pas été exercé séparément ; le couple PaddleOCR-VL + traducteur 7 B auto n’a pas été mesuré sur la RTX 3070 8 Go ; l’installation locale `D:\Codex\KoharuBatch` reste en 0.112.1 ; le paquet portable et les installateurs CI n’ont pas de signature Authenticode.

Release 0.112.1 — 15/12/2026
=============================

- Fusion : `port/upstream-0.103` (`b5527a24`) avance `main` en fast-forward de 92 commits ; les 71 commits entre `v0.112.0` et `v0.112.1` (70 commits existants plus le commit de release) entrent dans la release.
- Version : `Cargo.toml`, `Cargo.lock` (23 paquets du workspace) et `.github/release-please/manifest.json` passent à **0.112.1** ; `koharu.exe --version` et `koharu-batch.exe --version` répondent `0.112.1`.
- Build : `bun run build` (`cargo tauri build --no-bundle`, Next.js + sidecar inclus) exit 0 ; compilation du sidecar en 7 min 10 s puis de l’app en 7 min 31 s (≈ 15 min au total). Exe `2f20d699a9862563eeef5e3012ef19db3a1de6b6448ffd5b10dfbf6d7b879a29` (128 732 160 octets), sidecar `4ce0d1f260f665bd8b9737ee5ae2f85b89ca23723cffa2e1701f7973a266edb7` (69 911 552 octets).
- Paquet : `dist/KoharuBatch-0.112.1-port103-windows-x64-portable/` (236 fichiers, `LISEZ-MOI.txt` en 0.112.1, `projects/` vide) et zip `KoharuBatch-0.112.1-port103-windows-x64-portable.zip` (274 533 107 octets, SHA-256 `5b254d91884d58f29df00e52d6d8296eed89d5f850fe7ae0e208576f22b720c4`) ; `dist/SHA256SUMS` (237 entrées) vérifié par `sha256sum -c` ; `SHA256SUMS-assets` vérifie l’exe, le sidecar et le zip.
- Notes de release : `dist/RELEASE_NOTES-0.112.1.md` (aussi `notes` de `latest.json` via `releaseBody`).
- Release : tag `v0.112.1` (sur `56c5c2ac`) et release GitHub `KoharuBatch 0.112.1` publiée le 15/12/2026 13:18:13Z, marquée Latest (`https://github.com/Endymi0n74/KoharuBatch/releases/tag/v0.112.1`). Assets du paquet : `KoharuBatch-0.112.1-port103-windows-x64-portable.zip` (274 533 107 octets), `koharu.exe` (128 732 160), `koharu-batch.exe` (69 911 552), `SHA256SUMS`, `SHA256SUMS-assets` ; les empreintes GitHub (`sha256:…`) correspondent à `SHA256SUMS-assets` et les deux fichiers de sommes téléchargés sont identiques aux fichiers locaux.
- Matrice CI : run Release `49549219362` réussi sur ses 3 jobs (`ubuntu-24.04`, `ubuntu-24.04-arm`, `windows-latest`) ; 17 assets CI : `koharu_0.112.1_amd64.deb`, `koharu-0.112.1-1.x86_64.rpm`, `koharu_0.112.1_amd64.AppImage`, `koharu_0.112.1_arm64.deb`, `koharu-0.112.1-1.aarch64.rpm`, `koharu_0.112.1_aarch64.AppImage`, `koharu_0.112.1_x64_en-US.msi`, `koharu_0.112.1_x64-setup.exe`, chacun avec son `.sig`, et `latest.json` (22 assets au total).
- `latest.json` : version `0.112.1`, `pub_date` `2026-12-15T14:10:44.998Z`, 11 plateformes (Linux x86-64/ARM64 : AppImage, deb, rpm et clé de base ; Windows x86-64 : NSIS, MSI et clé de base), `notes` = notes de release ; `https://github.com/Endymi0n74/KoharuBatch/releases/latest/download/latest.json` répond `0.112.1` avec 11 plateformes.
- Signatures minisign : clé publique de l’updater du fork dans `crates/koharu/tauri.conf.json` décodée (algorithme `Ed`, identifiant `DC1B056003E111F0`, clé Ed25519 `8ee2e06195610b286b62c2334245197be981d42108f87b021d0dd8138b8d26bb`) ; clé et endpoint aussi présents dans `koharu.exe` 0.112.1 installé et dans le binaire 0.112.0 sauvegardé. L’endpoint configuré renvoie `latest.json` 0.112.1 (SHA-256 `c3826e4df65eb70a37e89302bcb46682070e2622f8f86f9f9199e6e7be1fbf2f`, identique à l’asset GitHub). Les 11 entrées de plateforme et les 8 artefacts distincts (1 808 596 863 octets, téléchargés depuis les URL du manifeste avec `Accept: application/octet-stream`) sont valides : algorithme `ED` (Ed25519 sur BLAKE2b-512 du fichier), identifiant de clé, signature du commentaire de confiance, champs signés `version:0.112.1` et `file:<nom>`, SHA-256 égaux aux digests GitHub ; les 8 `.sig` publiés sont identiques aux signatures de `latest.json`. Artefacts : MSI Windows (`windows-x86_64`, `windows-x86_64-msi`), NSIS Windows (`windows-x86_64-nsis`), AppImage/deb/rpm Linux x86_64 et aarch64.
- Portée des signatures : `requireSignedVersion` est activé dans `crates/koharu/tauri.conf.json` (modification postérieure au build 0.112.1 publié) ; `version:0.112.1` figure dans chaque commentaire signé. Vérifié après activation : les 11 entrées de plateforme et les 8 artefacts 0.112.1 restent acceptés (signature complète, version signée = version annoncée). Test réel du plugin épinglé (mock Tauri, config du dépôt) : `requireSignedVersion` désérialisé à `true`, check + téléchargement + vérification du MSI 0.112.1 (266 653 696 octets) OK, signature sans version rejetée (`MissingSignedVersion`), même signature acceptée avec `requireSignedVersion: false`, version différente rejetée (`SignedVersionMismatch`). Le binaire portable non empaqueté garde le marqueur de type de paquet non remplacé et sélectionne donc `windows-x86_64` (MSI) ; les installations NSIS/MSI et Linux utilisent leurs entrées dédiées. Un test négatif (empreinte, commentaire de confiance ou clé modifiés) est rejeté comme attendu. Les assets manuels (`koharu.exe`, `koharu-batch.exe`, zip portable) ne figurent pas dans `latest.json` et n’ont pas de signature minisign.
- Correctif clippy post-tag : le run Lint sur `56c5c2ac` a échoué sur `koharu-pipeline/src/stages/translate/turn.rs` (`large_enum_variant` sur `Asked::Done`, `needless_return`) ; `05ee8224` boîte `Usage` (`Box<Usage>`) et retire le `return`, sans changement de comportement. Vérifié : `cargo fmt --all -- --check` 0, `cargo clippy -- -D warnings` 0, `cargo test -p koharu-pipeline` 39/39 ; Lint et Test verts sur `05ee8224`. Le tag et les binaires publiés précèdent ce commit ; pas de reconstruction sous le même tag.
- Installation locale et preuves UI : binaires 0.112.0 sauvegardés dans `D:\Codex\KoharuBatch\_backup-20261215-1523-pre-0.112.1/` (`SHA256SUMS-backup.txt` vérifié) ; `koharu.exe` (`2f20d699…`) et `koharu-batch.exe` (`4ce0d1f2…`) 0.112.1 installés, hashs identiques au paquet, `--version` 0.112.1 pour les deux ; `store/` et les autres fichiers laissés intacts (`LISEZ-MOI.txt` reste en 0.112.0), `projects/` remis vide après suppression du projet de test. Vérification dans l’app installée (CDP, port 9335) : dans Réglages, Édition (Annuler, Rétablir, Coller, Sélectionner tous les calques, Supprimer la sélection) et Affichage (Zoom avant/arrière, Ajuster à la fenêtre, 100 %, Historique) sont désactivés (« Décharger les modèles » reste actif, hors correctif amont) ; calque verrouillé : curseur d’opacité désactivé, bouton Supprimer retiré, œil actif (masquage/affiche), cadenas des enfants d’un groupe verrouillé désactivé, touche Suppr sans effet. Captures : `docs/proof/ui-0.112.1/README.md` (12 captures).
- Limites restantes : les captures CDP ne montrent pas le canvas natif ; le projet de test `ui-0.112.1` (calques vides ajoutés par IPC) a été supprimé après fermeture de l’app.

Nettoyage du dossier de travail et du code mort — 15/12/2026
============================================================

- `dist/` : paquet et zip `KoharuBatch-0.112.0-port103-windows-x64-portable*` supprimés (environ 863 Mo) ; seule la 0.112.1 reste (`KoharuBatch-0.112.1-port103-windows-x64-portable/`, son zip, `RELEASE_NOTES-0.112.1.md`, `SHA256SUMS`, `SHA256SUMS-assets`) ; `(cd dist && sha256sum -c SHA256SUMS)` vérifie 237/237 entrées.
- `docs/proof/batch-0.103.2/` : 260 sorties générées et journaux ignorés supprimés (environ 66 Mo : pages, dossiers de sortie, journaux) ; les fichiers suivis (CHECKLIST, RESULTS, JSON, captures, scripts) sont conservés.
- Fichiers générés supprimés : `packages/koharu/.next`, `packages/koharu/out`, `packages/koharu/next-env.d.ts`, `packages/koharu/tsconfig.tsbuildinfo`, `crates/koharu/gen` et `crates/koharu/binaries` (régénérés au prochain build) ; conservés : `target/`, `node_modules/`, `store/`, ainsi que `games/`, `.cloud-attachments/` et `.freebuff/` (hors projet ou gérés par les outils).
- Code mort retiré : import inutilisé `showError` (`packages/koharu/lib/events.ts`), import `React` inutilisé (`packages/ui/src/components/number-field.tsx`), composant `TextField` inutilisé (`packages/koharu/components/preferences/PreferenceFields.tsx`), fonction `effectiveLayerVisibility` inutilisée (`packages/koharu/lib/document.ts`), hook orphelin `use-mobile.ts` et ses entrées `hooks` (`packages/ui/package.json`, `packages/ui/components.json`), alias `hooks` sans dossier dans `packages/koharu/components.json`, attribut `#[allow(dead_code)]` redondant sur `d_ffn` (`crates/koharu-ml/src/hayai_ocr/config.rs`), script `.github/signpath.ts` qu’aucun workflow n’appelle et ses seules dépendances `@actions/artifact` et `fflate` (`package.json`, `bun.lock` mis à jour).
- Contrôles : `oxlint` app et ui 0 avertissement ; `tsc --noEmit` koharu/ui/ipc 0 ; `bun run --filter @koharu/app test` 14 fichiers / 42 tests OK ; `oxfmt --check` sur les fichiers TS/JSON modifiés propre ; `cargo check -p koharu-ml --lib` 0 ; `bun install --frozen-lockfile --ignore-scripts` 0 après mise à jour du lock.
- Non relancé : `bun run build` après suppression des sorties générées (elles se régénèrent au prochain build).

Portage amont du 29/12/2026 — `d1eed28e` → `6a19d11d` (0.128.0)
===============================================================

- Référence : `upstream/main` = `6a19d11d071256b4fb6d499467452b6880806890` (release 0.128.0 + dépendances, 29/12/2026) ; `git rev-list --count --no-merges d1eed28e..upstream/main` = **134** commits, sans ancêtre commun fork/amont : tri par sujet et code.
- Bilan : **8 commits amont portés/adaptés** via 9 commits locaux (`630a8309`, `2fd88306`, `beb46bf2`, `8d603e4d`, `4264197b`, `af18f7af`, `31866554`, `758344cd`, `e0d53c3a`) ; **126 écartés** (11 releases ; 76 montées de dépendances, dont l’adaptation rig 0.48 `30877f54` et 75 changements de manifestes/locks/config Dependabot ; 1 sponsors ; 38 autres : runtimes natifs, modèles absents (Muse Glimmer, Index-Nailong, Sakura, Qingqiu-MT, Ternary Bonsai, Inkling), Google Antigravity, desktop pet, PaddleOCR-VL/Baberu/manga-ocr-ar, boîte dessinée, réparation inpaint, fonctions éditeur/texte récentes absentes (Find, styles sauvegardés, glisser, épingle, Show Original), lecteur long strip, rig 0.48, MTP, refactor de lecture locale, refactors/outillage) — justifications et références au code du fork dans `docs/porting/upstream-patch-audit-2026-12-29.md`.
- Portés : téléchargement (octets comptés à leur arrivée, annulation terminée), Qwen 4 35B A3B Uncensored (catalogue + README), docs des modèles non censurés (EN/JA/ZH), schéma `Ref` de l’agent, G-SYNC désactivé pour KoharuBatch par profil NVIDIA (`nvidia-profile` 0.2.0), pilotes NVIDIA CUDA 13.0+, fenêtre affichée après le premier rendu et écran de démarrage unique, menu contextuel sur toute la sélection de pages/calques avec boîte de suppression multiple.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo check --release -p koharu-runtime -p koharu-agent -p koharu-llm -p koharu-scene` et `-p koharu-desktop` 0 ; tests ciblés runtime (`a_cancelled_transfer_is_over`), llm (`entries_are_unique_and_complete`), agent (`edit_offers_the_ops_agents_send`) OK ; `tsc --noEmit` app 0 ; `bun run --filter @koharu/app test` 14 fichiers / 45 tests OK ; `oxfmt --check` propre (TS/TSX + 13 locales) ; `mint validate` OK ; `bun run --filter @koharu/app build` 0 ; `cargo build --release -p koharu` 0.
- UI (29/12/2026) : app lancée depuis un dossier jetable (store temporaire, frontend bâti servi sur `localhost:3000`, CDP 9335), projet `ui-port-20261229` à 3 pages et 3 calques par page, plus 3 calques de plus sur la Page 1 au second passage (6 lignes visibles sur la capture des calques), piloté par de vrais événements souris : menu des pages sur 2 pages (« Sélection : 2 » : Détecter, Reconnaître, Retoucher, Traduire, Supprimer), boîte « Supprimer les pages sélectionnées ? … 2 pages … », menu des calques sur 2 calques (Masquer, Verrouiller, Supprimer) ; captures dans `docs/proof/ui-port-2026-12-29/README.md` (4 captures). Projet, store et dossier d’exécution supprimés, aucun processus restant. Limites : canvas natif invisible via CDP, calques de test vides, affichage de fenêtre et écran de préparation non capturables dans le webview. Effet hors projet : le lancement de l’exe de test a exécuté `screen::gsync()` et créé dans le pilote NVIDIA le profil « KoharuBatch » (G-SYNC hors service pour `koharu.exe` dans tout dossier, base `C:\ProgramData\NVIDIA Corporation\Drs` modifiée à 21:21) ; profil retiré le 29/12/2026 à 21:55, vérifié après rechargement : `named(KoharuBatch)=None`, `find(koharu.exe)=None`.
- État : commits sur `main` poussés sur `origin/main` (dernier commit `79fb615b`) ; aucun paquet ni release reconstruits, version publiée du fork toujours 0.112.1.

Alignement OCR sur l'amont — 29/12/2026
========================================

- Demande « faisons comme eux » : l'OCR du fork s'aligne sur `upstream/main` 0.128.0 — `Recognizer` = `HayaiOcr` (défaut) + `PaddleOcrVl` (id `paddleocr-vl`, PaddleOCR-VL 1.8 Manga, fine-tune sorryhyun via llama.cpp), retrait de `BaberuOcr` et `MangaOcrAr` (`koharu-ml`, benches/examples, variantes) ; une config qui nommait un modèle supprimé retombe sur Hayai OCR (`koharu-config::section`).
- Porté/adapté au fork (rig 0.46, `DynModel` non boxé, `Member::apply` sur `&Project`, `Rendering` sans `target`) : template typé par probe + `parts()`, garde image dans `engine::admit`, filtre `kind == Some(OCR)` dans `specs()`, entrée catalogue `paddleocr-vl-1.8-manga` (BF16 + mmproj, rev `38104d2…`), `icu_properties` déplacé de `koharu-ml` vers `koharu-pipeline`, `EmbeddingConfig`/`var_with_kind` retirés et embeddings simplifiés, `language: "und"` à l'écriture, lecture PaddleOCR-VL page par page annulable.
- UI/docs : `packages/ipc/src/protocol.ts` régénéré par le binaire `ipc` (le générateur trime désormais les espaces finaux ; diff brut docs/type `Recognizer`), `recognizers` = `hayai-ocr`/`paddle-ocr-vl`, README, `crates/koharu-{llm,ml,pipeline}/README.md`, docs vision/troubleshooting EN/JA/ZH alignés.
- Contrôles : `cargo check -p koharu-llm -p koharu-pipeline -p koharu-batch` 0 ; `cargo test -p koharu-llm` 49/49 (+ 6 tests template), `-p koharu-config` 13/13 + test ciblé `a_removed_recognizer_reads_as_the_default` OK, `-p koharu-pipeline` 45/45 ; `tsc --noEmit` app/ui/ipc 0 ; `bun run --filter @koharu/app test` 14 fichiers / 45 tests OK ; `mint validate` OK ; `cargo fmt --all -- --check` 0 ; `git diff --check` 0.
- UI : capture d'écran non faite — lancer l'exe modifie le profil NVIDIA sous `C:\ProgramData` (constaté lors du portage du 29/12) et les règles interdisent toute modification sous `C:\` sans accord ; le sélecteur OCR (`PipelinePreferences` → `recognizers`) n'a donc pas été vu à l'écran.
- État : modifications OCR publiées dans la release 0.113.0 (30/12/2026) ; voir la section « Release 0.113.0 » ci-dessus.

Benchmark OCR réel Hayai vs PaddleOCR-VL et nettoyage — 29/12/2026
==================================================================

- Demande : trancher par la mesure entre Hayai OCR et PaddleOCR-VL 1.8 Manga sur au moins 5 pages réelles variées de la bibliothèque de l'utilisateur (`C:\Users\endymion\Downloads\Downloads.zip`, scan VF *Ichi The Witch*, non modifié), même pipeline de traduction en aval, puis appliquer le défaut et vérifier les poids résiduels des moteurs supprimés.
- 6 pages réelles : couverture japonaise WSJ dense + furigana (ch1 p1), crédits/titre FR+EN (ch1 p2), dialogue français + SFX japonais (ch1 p7), narration en petits encadrés (ch1 p18), action/onomatopées (`オオ…`, `オキラ`) (ch1 p45), dialogue + petits SFX (`ピコーン`, `WIGL`) (ch2 p11). La bibliothèque est en français (VF) ; aucune page de dialogue japonais courant ni anglaise complète n'y existe : le japonais réel se limite à la couverture, aux SFX et au titre, l'anglais à la page de crédits/titre.
- Banc : harnais temporaire sur le vrai `Pipeline` (supprimé ensuite), release du 29/12, détecteur `koharu-layout-highres`, inpaint `lama`, même traducteur aval `koharu/hy-mt3-1.8b:Q4_K_M`, cible `fr-FR`, température 0 ; runs OCR seul (`detect,recognize`) pour le texte/justesse et runs pipeline complet à chaud pour la durée/pic mémoire. Traducteur 1,8 B choisi pour les deux pour garder une marge VRAM mesurée sur la RTX 3070 8 Go (base autres apps 1,4–1,8 Gio) ; le traducteur 7 B auto n'a pas été mesuré avec PaddleOCR-VL.
- Justesse (53 blocs textuels, contenu normalisé alphanumérique, accents/kana conservés) : sur les 53 blocs utiles, les deux remplissent 53/53 ; le 54e bloc p2 non textuel est exclu (Hayai `...`, Paddle vide). Hayai 1 447 car., 31/53 exacts (58,5 %), CER 4,32 % (précision 95,68 %), CER avec espaces 6,81 % ; Paddle 1 453 car., 36/53 exacts (67,9 %), CER 5,18 % (précision 94,82 %), CER avec espaces 5,13 %. Paddle meilleur sur le français (pages 2, 3, 4, 6 : accents, espaces, casse ; p2 3,2 % vs 7,6 %, p4 0,8 % vs 2,5 %, p6 1,2 % vs 5,9 %). Hayai très supérieur sur la couverture japonaise dense (CER 3,1 % vs 38,8 % ; 116 vs 75 car. : Paddle perd `センターカラー!!` et des contenus entre crochets). SFX japonais lus de façon équivalente.
- Durée/pages (OCR seul, 6 pages) : Hayai 7,213 s (1,20 s/page ; étage `recognize` 0,30–0,86 s, moyenne 0,63 s) vs Paddle 9,547 s (1,59 s/page ; `recognize` 1,08–4,67 s, moyenne 2,62 s). Pipeline complet à chaud : Hayai 18,184 s (3,03 s/page) vs Paddle 30,079 s (5,01 s/page), 0 échec des deux côtés. Soit 1,32× plus rapide en OCR seul, 1,65× en pipeline complet et ~4,2× sur l'étage `recognize`.
- Pics mémoire (OCR seul / pipeline complet) : RAM WorkingSet Hayai 2 217 / 3 359 Mio vs Paddle 2 633 / 5 091 Mio ; mémoire privée 4 147 / 8 153 vs 5 962 / 10 133 Mio ; VRAM delta 2 118 / 5 710 vs 3 513 / 6 014 Mio ; VRAM totale carte 3 549 / 7 090 vs 4 927 / 7 797 Mio (carte 8 192 Mio, base autres apps 1,4–1,8 Gio).
- Verdict : **Hayai OCR reste le défaut** — précision de contenu globale légèrement supérieure (surtout japonais dense), 1,32× à 1,65× plus rapide selon le périmètre (jusqu'à ~4,2× sur `recognize`), RAM/VRAM plus basses ; PaddleOCR-VL reste l'option pour la typographie du français (36/53 blocs exacts contre 31). Défauts confirmés inchangés : Rust `Recognizer` `#[default] HayaiOcr`, CLI `--ocr` défaut `hayai-ocr` (smoke CLI sans `--ocr` : `model=Hayai OCR`, `outcome=done`, code 0), UI fallback `'hayai-ocr'` et `recognizers` = `hayai-ocr`/`paddle-ocr-vl`. Interface non relancée (écriture du profil NVIDIA sous `C:\ProgramData` interdite sans accord).
- Preuves : `docs/proof/ocr-bench-2026-12-29/` (`rapport.md`, `manifest.json`, `metrics.json`, `ocr_hayai.json`, `ocr_paddle.json`, `pipeline_hayai.json`, `pipeline_paddle.json`, `accuracy_report.txt`, `accuracy.py` ; le champ `translator` des JSON OCR seul est la config du harnais, non exécutée). Réserve : run pipeline Hayai à chaud a détecté 8 blocs au lieu de 9 sur la page 5 (bloc `オキラ` manquant), possible variabilité du détecteur sous charge GPU ; la justesse utilise les runs OCR seul où les 54 blocs sont identiques pour les deux moteurs.
- Nettoyage poids résiduels : store `D:\Codex\koharu\store` = 15 dépôts du catalogue actuel uniquement (dont PaddleOCR-VL téléchargé pour le banc et Hy-MT3 1.8B), aucun nom `baberu`/`manga-ocr`/`manga_ocr`/`dinov2`/`genshiai`/`muscgab` dans le store, `D:\Codex\koharu-data`, `AppData\Local\Koharu`, `AppData\Roaming\Koharu` ni `D:\Codex\KoharuBatch` ; `koharu-batch prune` (release courant) : « the store keeps nothing it could drop » ; pas de cache HF/Torch sous le profil utilisateur ; seuls poids > 10 Mo sous `C:\Users\endymion` : rembg, whisper, cache NVIDIA GLCache, Far Cry (hors moteurs supprimés). Rien à supprimer ; Hayai et PaddleOCR-VL intacts.
- Contrôles : build release `koharu-batch` OK (2 min 37 s), smoke CLI OK (code 0), `prune` OK, harnais temporaire et fichiers de bench temporaires supprimés ; aucun code source modifié pour ce tour (seuls `HANDOFF.md` et `docs/proof/ocr-bench-2026-12-29/` ajoutés) ; défauts et tests de la passe d'alignement OCR inchangés.

Portage amont du 15/12/2026 — `bda45309` → `d1eed28e` (0.122.5)
===============================================================

- Référence : `upstream/main` = `d1eed28e47ccf3b38504f8f4ec892722af3ff974` (release amont 0.122.5, 15/12/2026), **215** commits depuis `bda45309`. Aucun ancêtre commun fork/amont : tri par sujet et code dans un worktree jetable (retiré depuis).
- Bilan : **40 commits amont portés** (39 cherry-picks référencés par trailers + `cac91b1e` adapté dans `d9c1b4ae`) via 36 commits cherry-pickés et les commits locaux d’adaptation/test/format/doc sur `port/upstream-0.103` ; **175 écartés** (31 releases amont, 63 montées de dépendances, 3 métadonnées/CI, 78 fonctions/structure) — détail et raisons commit par commit dans `docs/porting/upstream-patch-audit-2026-12-15.md`.
- Fonctionnalités portées : LLM et traduction (repeat penalty retiré, Qwen 4 épinglé, modèles ChatGPT 0.177.1, clés zéro-paddées et texte vide redemandé, limite de tokens, threads CPU, secrets sur thread bloquant sérialisés), inpaint/OCR/pipeline/runtime (tone match hors masque, blanking OCR en une passe, arrêt propre du pipeline et du chargement, texture GPU perdue, tuiles écrites, verrou `.lock` conservé), rendu (tiret vertical, emoji PNG couleur laissé blanc, décodage jusqu’aux limites du renderer, cache `passing()`, majuscules/acronymes debout en vertical et tests), bureau/canvas (geste lié à son bouton, texte saisi commité avant export/fermeture, redraw ciblé page, miniatures WebP larges, fichiers `._*`, filtres Linux, presse-papiers unique X11, export parallèle, zoom réinitialisé, entrées IME/CEF, menus désactivés dans Réglages, contrôles des calques verrouillés, Story, Sentry, clic hors texte).
- Écartés explicitement : releases 0.113.0–0.122.5 ; montées de dépendances et de runtimes natifs (llama.cpp b13171, sd.cpp master-1206/1236, rig 0.48, tauri) ; nouveaux modèles (PLaMo 3, Ideogram, Qwen-Image 2.1) ; AVIF/JXL, JPEG, long strip, galerie ; PSD craft-psd ; block box/régions et migrations de scène ; nouvelles fonctions de frappe (tracking, leading, rotation de vue, onglets, etc.) et refontes UI/agent dépendant de modules amont absents du fork ; macOS-only, renommage Koharu, élévation Windows, docs de pages absentes. `c161b78e` (FLUX.3 Klein 1 MP) est déjà couvert par le plafond `REFERENCE_AREA` du fork.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --all-targets` 0 ; `cargo test -p koharu-renderer` 53 + 14 OK ; `cargo test -p koharu-canvas -p koharu-batch -p koharu-pipeline` 55 + 23 + 39 OK ; `cargo test -p koharu-llm hosted` 7 OK ; `cargo test -p koharu-scene -p koharu-config` OK ; `tsc --noEmit` koharu/ui/ipc 0 ; `bun run test` 14 fichiers / 42 tests OK ; `oxfmt --check` propre ; `mint validate` (`success build passed`, `success validation passed`). Détails dans l’audit daté.
- À la fin de la passe de portage, aucun paquet ni release reconstruit : version publiée du fork toujours 0.112.0 ; la release 0.112.1 a été construite ensuite depuis `main` (voir « Release 0.112.1 » ci-dessus).

Fenêtre amont close (4/12/2026) — `bda45309`
============================================

- `git fetch upstream main --tags` (des tags déjà présents localement sont refusés sans écrasement, d’où une sortie 1), puis `git ls-remote upstream refs/heads/main` = `bda45309eb30b3e442f1be7a8e30ee6034f81302`, identique à la frontière déjà traitée : `git rev-list --count bda45309..upstream/main` = **0**. Aucun cherry-pick, aucun conflit, aucun fichier modifié pour ce motif.
- Dernier portage intact : les six pages de `4361bc06` contiennent leurs lignes (quickstart EN/JA/ZH, `Ctrl+V` EN/JA/ZH dans `reference/shortcuts.mdx`), et `bda45309` reste écarté faute de page `how-it-works/rendering.mdx`.
- Contrôles de la passe : `mint validate` → `success build passed` et `success validation passed` (exit 0) ; `oxfmt --check` propre sur les dix derniers fichiers touchés (six pages, `ColorSampling.tsx` et les trois modules Sentry) ; `bun run check` signale **25** fichiers, les 24 copies shadcn de `packages/ui` et `packages/ipc/src/protocol.ts` généré, conformément à la politique consignée ; arbre suivi propre, aucun fichier supprimé ; la branche est poussée à la fin de la passe.
- Aucun paquet ni release reconstruit : le tag `v0.112.0` (`40a7de7e`, 09:20) précède `141c3ac3` (tilt du lettrage droit, 11:57), `79cb4b57` (clippy) et les formatages de cette passe ; le paquet publié ne contient donc pas ces correctifs, et la version publiée reste 0.112.0 (décision et déclencheur ci-dessous).

Décision de reconstruction — 4/12/2026
======================================

- Constat : le tag `v0.112.0` (`40a7de7e`, 09:20) pointe le commit de synchronisation depuis l’arbre duquel le paquet a été construit ; les assets CI sont construits depuis ce tag. Son arbre ne contient pas `TILT_REACH` (`git show v0.112.0:crates/koharu-ml/src/koharu_layout_highres/measure.rs` n’en trouve aucun), donc le paquet publié n’a pas le correctif de tilt. `141c3ac3` (tilt) et `79cb4b57` (clippy) sont des descendants du tag, présents dans HEAD et couverts par les tests. Le run Release du tag est rouge à cause du seul job macOS (`SecKeychainItemImport`/codesign), retiré depuis ; Windows, Ubuntu x64 et Ubuntu ARM ont réussi et produit les assets publiés.
- Pas de reconstruction sous `v0.112.0` : remplacer ses assets par des binaires construits depuis HEAD ferait servir un contenu absent du tag, invaliderait les hashs publiés (`SHA256SUMS`, `SHA256SUMS-assets`) et laisserait `latest.json` en 0.112.0. L’updater du fork lit `releases/latest/download/latest.json` et compare `version` : à 0.112.0, un rebuild ne serait proposé à aucune installation. GitHub nomme d’ailleurs les assets par version (`koharu-0.112.0-*`). L’app installée `D:\Codex\KoharuBatch` porte les mêmes binaires (`58523663…`/`bf221b03…`) : elle n’a pas non plus le correctif et devra être remplacée lors de l’installation du prochain paquet.
- Pour une release visible par l’updater, un rebuild correct exige un nouveau numéro (0.112.1, que l’amont n’a pas publié) et la matrice CI Windows + Ubuntu x64/ARM, qui produit les paquets Linux de la release ; cette machine Windows ne produit que le paquet portable. Il faudrait aussi refaire le paquet portable, son zip, les deux `SHA256SUMS`, `latest.json`, l’installation locale et les preuves.
- Pourquoi attendre : le seul changement de comportement de l’application est le correctif de mesure ML (tilt du lettrage droit, colonnes courtes lues verticales) ; le reste est le passage clippy, le formatage Sentry/ColorSampling, la CI de release, le nettoyage du dépôt et la documentation, sans changement de comportement. Le correctif est ancien dans l’amont (`3745d870`, publié dans 0.100.0) et aucune release fork postérieure (0.103+) ne l’a eu : ce n’est pas une régression de 0.112.0. Les deux commits sont déjà dans la branche et partiront avec la prochaine version du fork. L’amont a publié 0.107.0 → 0.112.0 le 4/12 ; attendre évite une 0.112.1 fork que l’amont n’a pas publiée.
- Couverture : `cargo test -p koharu-ml koharu_layout_highres` → 21 passed, 0 failed, 1 ignored (le test qui télécharge le checkpoint et demande CUDA), dont `a_ragged_column_stays_upright_and_a_turned_one_turns` et `short_columns_read_down_and_short_rows_across` ; `cargo test -p koharu-batch -p koharu-pipeline` → 23/23 et 38/38, ce qui couvre les deux fichiers du passage clippy.
- Déclencheur : à la prochaine version amont (> 0.112.0), synchroniser puis reconstruire — `bun run build`, paquet portable, zip, `SHA256SUMS`, tag et release, matrice CI Windows/Ubuntu x64/ARM, `latest.json`. Une 0.112.1 n’est créée que si l’utilisateur la demande explicitement.

Portage amont du 4/12/2026 — `4361bc06` et `bda45309`
=====================================================

- Référence : `git fetch upstream main --tags` puis `git ls-remote upstream refs/heads/main` = `bda45309eb30b3e442f1be7a8e30ee6034f81302` ; deux commits après `26e2eb45`, aucune release au-delà de 0.112.0.
- `4361bc06` **partiellement porté** : le fork a déjà `TypeBar`, et `mod+v` y colle l’image du presse-papiers en nouvelle page depuis le canvas comme depuis le menu. Le quickstart EN/JA/ZH renvoie donc à la barre qui apparaît à côté du texte, et les trois `reference/shortcuts.mdx` listent `Ctrl+V` / `Command+V`.
- Parties de `4361bc06` **écartées** : déplacement au clavier (aucune touche flèche n’est gérée dans `packages/koharu`, seules des icônes lucide portent ces noms) ; export JPEG et WebP (`ExportFormat` ne connaît que `Png`, `Psd` et `Cbz`, sans PDF) ; lien vers `how-it-works` dans les guides, page supprimée par le fork ; reformulation du paragraphe pinceau de `canvas.mdx`, sans changement de sens.
- `bda45309` **écarté** : il met entre guillemets doubles la description front matter de `how-it-works/rendering.mdx`, page absente du fork. Les descriptions des 84 `.mdx` du fork ne contiennent aucune apostrophe dans une chaîne à guillemets simples ; aucun défaut équivalent.
- Aucune release ni reconstruction : documentation seule, `bun run build` non relancé.
- Contrôles : `oxfmt` sur les six pages touchées (il aligne au passage une ligne déjà non formatée de `zh/reference/shortcuts.mdx`), `git diff` limité à ces six pages, aucun fichier Rust ou TypeScript modifié.

Nettoyage du dossier de travail — 4/12/2026
===========================================

- `dist/` ne garde que le paquet publié : `KoharuBatch-0.112.0-port103-windows-x64-portable/` (236 fichiers) et son `.zip`, vérifiés par `(cd dist && sha256sum -c SHA256SUMS)` (237 entrées, 0). Les paquets 0.103.2, 0.103.3, 0.104.0, 0.104.1 et 0.111.0, dossiers et zips, sont supprimés — environ 4,3 Go ; leurs hashs restent consignés plus bas et chaque paquet se reconstruit depuis son commit. `dist/` passe de 5,1 Go à 862 Mo.
- `.tmp-validation/` (39 Mo : journaux de build, de tests et de formatage, projets `.khr` de validation, lots de pages, sorties de comparaison Hy-MT) est supprimé et désormais ignoré par `.gitignore`. Les preuves durables restent dans `docs/proof/` ; aucun fichier suivi ni code n'y était stocké.
- `docs/proof/ui-0.103.1/` (captures, harnais UI Automation, `PROOF.md`, `report.json`, `project.khr`) est versionné : c'était la dernière preuve de validation hors Git.
- `games/` (jeu `touge-densetsu`, 385 Ko) n'appartient pas au projet : il reste sur place et hors suivi via `.git/info/exclude`, qui n'est pas versionné.
- Conservés volontairement : `target/` (build incrémental), `node_modules/` et `store/` (modèles téléchargés), et les 25 fichiers non formatés restants de `bun run check` — les 24 copies vendorisées de shadcn (`packages/ui`) et `packages/ipc/src/protocol.ts` généré. Ce sont les seuls exclus : `oxfmt` a formaté au passage `zh/reference/shortcuts.mdx`, puis les quatre fichiers propres au fork (`ColorSampling.tsx` et les trois modules Sentry), ce qui ramène la dette de 30 à 25. Le protocole généré reste tel quel, la politique du fork interdisant de le reformater à la main, et la CI ne lance pas ce script.
- Les chemins `.tmp-validation/…` et les paquets `dist/KoharuBatch-*` cités dans les sections plus bas sont **historiques** : ils n’existent plus sur le disque, seules les preuves de `docs/proof/` et les hashs consignés restent.
- Le projet de validation `mt2-live` (`mt2-live.khr` et son `-wal`) et `mt3-live.khr` sont partis avec `.tmp-validation/`. `D:\Codex\KoharuBatch\projects` est vide : l’app installée ne peut plus rouvrir ce projet. Il était synthétique et se régénère ; aucune page utilisateur n’a été perdue.

Synchronisation amont — version 0.112.0
======================================

- Référence : `upstream/main` = `8b261ab9` (tag amont `0.112.0`), vérifié après `git fetch upstream main --tags`. Le fork reprend ce numéro ; les commits compatibles restent portés par patch-id, jamais par ascendance.
- Portés : `45049dac` baguette magique et tampon de duplication → `755e2070` ; docs `65a905d9` → `0e640bd8` ; `d84762cc` llama.cpp b12973 → `015b61a8` ; `8f2d5cbd` Qwen 4 35B A3B → `34080c20`. Le commit baguette/tampon ajoutait aussi Grid/Block/Facing/Ruby de commits amont déjà écartés : seules les parties baguette/tampon sont conservées, avec `Checkbox` ajouté à `@koharu/ui` et le protocole IPC étendu à la main (le générateur amont retire des types encore utilisés par le fork).
- Baguette : tolérance 0–255, contigu, lissage ; `Shift` ajoute, `Alt` retire ; la page est lue sans lettrage. Tampon : `Alt`-clic pour la source, aperçu et croix, option Aligné, peinture limitée au raster/nettoyage/bloc sélectionné.
- LLM : en-têtes et bindings `koharu-llama-sys` alignés sur llama.cpp b12973 ; catalogue local avec Qwen 4 35B A3B, ses variantes et les téléchargements découpés.
- Version : `Cargo.toml`, `Cargo.lock` et `.github/release-please/manifest.json` passent à **0.112.0**.
- Build : `bun run build` exit 0. Exe `585236639ab639c713c5746c3875b4514e27804229df77433cc0edf07dcba096` (128 274 432 octets), sidecar `bf221b034b67530c045d1e5e58e7767e218644d713ed2cb0259a1c281945e6b7` (69 576 704 octets).
- Paquet : `dist/KoharuBatch-0.112.0-port103-windows-x64-portable/` (236 fichiers) et zip `KoharuBatch-0.112.0-port103-windows-x64-portable.zip` (275 220 129 octets, SHA-256 `a5bf76069db98997ed1c5c255eb2802dac27c43c37bbab6cddcc06e38a3f7467`) ; `dist/SHA256SUMS` 237 entrées, `sha256sum -c` OK.
- Installation `D:\Codex\KoharuBatch` : binaires 0.111.0 précédents sauvegardés dans `_backup-20261204-0912-pre-0.112.0/` ; exe/sidecar 0.112.0 installés, hashs identiques au paquet, `FileVersion` 0.112.0.
- App installée : projet `mt2-live` ouvert ; captures `docs/proof/ui-0.112.0/wand-options.png` (Tolérance 32, Pixels contigus, Lissage) et `clone-stamp-toolbar.png` (tampon sélectionné, Aligné actif). La tolérance réglée à 77 est revenue à 77 après fermeture propre et redémarrage de l’app, puis a été remise à 32.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo test -p koharu-canvas -p koharu-batch -p koharu-image` 54/54 + 23/23 + 3/3 ; `tsc --noEmit` koharu/ipc/ui 0 ; `bun run test` 40/40 ; `oxfmt --check` OK sur les fichiers touchés.
- Release : `v0.112.0` (paquet portable, exe, sidecar, `SHA256SUMS` du paquet et `SHA256SUMS-assets` des fichiers téléchargés). Toutes les releases/tags antérieurs (`v0.111.0`, `v0.104.1-port103`, `v0.104.0-port103`, `v0.103.3-port103`, `v0.103.2-port103`, `v0.93.0`, `v0.89.0`, `v0.88.3`, `v0.88.2`) ont été supprimés du dépôt du fork ; seule `v0.112.0` reste publiée.
- Documentation : le README et les notes de `v0.112.0` indiquent que les releases publiées couvrent Windows et Linux ; macOS reste compilable localement mais n’est pas publié tant que le job macOS n’est pas restauré et qu’un certificat `.p12` valide n’est pas fourni. Le champ `notes` de `latest.json` reprend ce périmètre.
- Correctif de portée : `3745d870` (maintien du tilt du lettrage droit et lecture des colonnes courtes comme verticales) porté en `141c3ac3`, **après** le tag `v0.112.0` : ses six tests de mesure passent et le fichier correspond désormais à `upstream/main`, mais le paquet publié ne le contient pas (voir « Décision de reconstruction »).
- CI : `cargo clippy --workspace --all-targets -- -D warnings` 0 et `cargo test --workspace --tests` 0. Les deux avertissements clippy ont été corrigés sans `allow` dans `align.rs` (élimination de Gauss) et `source.rs` (lecture d’archive).
- Limite : le job de release macOS a été retiré de `.github/workflows/release.yml` ; le certificat `.p12` du dépôt est absent ou illisible (`SecKeychainItemImport: Unable to decode the provided data`), donc aucune release macOS utilisable ne peut être produite. `latest.json` n’a pas d’entrée `darwin-aarch64`. Le calcul de taille d’un GGUF découpé (`weights_bytes`) ne somme que la première partie, comme l’amont ; Qwen 4 n’a pas été téléchargé.

Rattrapage postérieur à 0.112.0 — 4/12/2026
==========================================

- Référence : `upstream/main` = `26e2eb45`, vérifié par `git ls-remote upstream refs/heads/main` après la passe ; deux commits après `8b261ab9`, aucune nouvelle release au-delà de 0.112.0.
- `e5ca373f` (pression du stylet pour Brush et Remove) → `57df4516` (trailer) : docs EN/JA/ZH adaptées au texte local du fork.
- `26e2eb45` **écarté** : il documente le skew, la distorsion et la perspective, ainsi que l’export PSD des textes déformés. Le fork n’a pas `Mode::Distort`/`Perspective` ni d’export PSD de texte déformé ; l’adapter reviendrait à documenter une fonctionnalité absente. Aucun code de ce commit n’est conservé.
- Aucun paquet ni release n’est reconstruit : ces commits sont documentaires, et la version publiée reste 0.112.0.

Portage amont du 4/12/2026 — version 0.104.1
============================================

- Référence : après `git fetch upstream --prune` et `git fetch upstream --tags`, `upstream/main` = `e6c0f73d8f90284df4ff98739052b896d707a569`, identique à `git ls-remote upstream refs/heads/main`. 21 commits depuis `1c4d689a` : 8 portés intégralement, 2 pour leur documentation applicable, 11 écartés avec leur dépendance documentée dans `docs/porting/upstream-patch-audit-2026-12-04.md`.
- Portés : `311e17ac` garder l’éveillé → `5893f172` ; `9c0f18a9` PDF scanné à taille native → `7fd99c41` ; `4c333eb7` profil couleur vers sRGB → `d04f573a` + crate partagé `e2199a33` ; `5881c8c0` pression stylet et gomme → `3a90723f` ; `a74acb7d` zoom → `c375ece8` ; `b0d8e4b3` couleur du canvas → `61c46f66` ; docs zoom `cfbd43b3` → `466602f7` + alignement `4c04dcd2` ; docs PDF `a10861f2` → `9599aada` ; docs « garder l’éveillé » `a122ca22` et section Canvas de `e6c0f73d` → `packages/docs/guides/processing.mdx` et `reference/settings.mdx` (EN/JA/ZH).
- Écartés : distorsion/perspective `8986abb7`, traduction `rig-memory` `0949be2c`, releases `bf2f5ed0`/`843a84f5`/`724b96d0`, grille/règles `104bac69` et la partie correspondante de `e6c0f73d`, ouverture par l’OS `e8630149`, raccourcis configurables `d57f93ca` et leurs docs `f0df99bb`/`3677efbe`, docs des pages supprimées `b1adf6c6` et partie `how-it-works` de `a122ca22`. Aucun code de ces commits n’est conservé.
- Défaut trouvé en vérifiant le menu : il affichait `Ctrl+EQUAL` et `Ctrl+MINUS`. `shortcutLabel` mappe désormais `Equal`/`Minus` vers `=`/`-` ; capture `docs/proof/ui-0.104.1/view-zoom-menu.png`.
- Défaut trouvé par l’audit : la couleur du canvas n’était pas persistée et revenait à « Thème » après rechargement. `useKoharuStore` utilise maintenant `persist` avec un `partialize` limité à `canvasColor` et `customCanvasColor` ; preuve sur une page réelle dans `docs/proof/ui-0.104.1/` (Gris clair après `location.reload()`, fond visible autour de la page).
- Version : `Cargo.toml`, `Cargo.lock` et `.github/release-please/manifest.json` passent à **0.104.1** ; `koharu.exe --version` et `koharu-batch --version` répondent 0.104.1.
- Build : `bun run build` (`cargo tauri build --no-bundle`) exit 0. Exe `412a7c57dd01a71057164b59b330bac3296432925e51d6455c2ee1aeeb593cb2` (128 268 288 octets), sidecar `93295f5b42bba0587639cf11f97b43b226ca04273bc2c4f69530b0e1a2f5e54d` (69 598 720 octets).
- Paquet : `dist/KoharuBatch-0.104.1-port103-windows-x64-portable/` (236 fichiers) et zip `KoharuBatch-0.104.1-port103-windows-x64-portable.zip` (275 190 406 octets, SHA-256 `27f117cfde08e132eb299ad7a17ce85a4d955a68c5e4df230bcaf9ac5fc5b21a`) ; `dist/SHA256SUMS` 237 entrées, `sha256sum -c` OK.
- Installation `D:\Codex\KoharuBatch` : binaires 0.103.3 sauvegardés dans `_backup-20261204-0720-pre-0.104.0-release/` avec `SHA256SUMS-backup.txt` ; exe/sidecar 0.104.1 installés, hashs identiques au paquet, `--version` 0.104.1.
- Release : `v0.104.1-port103` (paquet portable, exe, sidecar et `SHA256SUMS`) — supprimée le 4/12/2026 avec son tag, remplacée par 0.112.0.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --all-targets` 0 ; `cargo test -p koharu-canvas -p koharu-batch` 51/51 + 23/23 ; `tsc --noEmit` koharu/ipc/ui 0 ; `bun run test` 40/40 (13 fichiers) ; `oxfmt --check` OK sur les fichiers touchés ; le contrôle global signale toujours 29 fichiers déjà non formatés avant ce portage (25 après le nettoyage du 4/12/2026), hors périmètre.
- App installée : `koharu 0.104.1`, projet `mt2-live` ouvert ; zoom Ctrl+= `56%` → `67%` → `100%`, Ctrl+- `67%`, Ctrl+1 `100%`, Ctrl+0 `56%` ; couleur Gris clair conservée après rechargement et visible autour de la page ; captures `docs/proof/ui-0.104.1/`.
- Non couvert : disposition des touches de zoom sur clavier non-US (pas de `useKeyboard` dans le fork) ; grille, règles, ouverture par l’OS et raccourcis configurables restent hors du fork ; macOS de la release précédente a échoué sur le certificat de signature (`SecKeychainItemImport: Unable to decode the provided data`), pas sur le code.

Portage amont du 4/12/2026 — version 0.103.3
============================================

- Référence vérifiée : `upstream/main` = `1c4d689a516a5782e4cb4727ffb7dad61b99d449`, identique à `git ls-remote` ; trois commits après la frontière `3187dfdb`.
  - `7a07880e` → `c679e59e` (trailer) : fenêtre de contexte lue dans `/models` d’un serveur OpenAI-compatible quand aucune n’est configurée ; `Endpoint` documenté, `connect` asynchrone, `list_models` avec repli si la liste échoue. Les pages docs supprimées/réorganisées du fork (`how-it-works/translation.mdx`, settings) ne sont pas réintroduites ; les docs `providers.mdx` EN/JA/ZH sont mises à jour. `cargo check -p koharu-llm` 0.
  - `e233c711` → `e90c5fb5` (trailer) : skew d’un calque par Ctrl-glisser d’un côté ; `Mode::Skew`, poignées, aperçu, libellé d’historique et 13 locales. `cargo test -p koharu-canvas` 50/50, dont `ctrl_on_a_side_skews_along_it`.
  - `1c4d689a` **écarté** : distorsion/perspective et format projet 1.4.0. Le patch touche 53 fichiers et exige des briques amont non portées : `Meta` de projet et migration 1.2.0, `TextStyle.kernel`, `Font::faux_bold`/`growth`/`lean`/`em_centre`, `GlyphRun::turn`/`squeeze`, ruby/emphase, et les modules `placement/free.rs`/`size.rs` supprimés par le fork. Le forcer réintroduirait l’architecture 0.97–1.4 écartée ; aucun code de ce commit n’est conservé. Les conflits ont été inspectés puis annulés (`cherry-pick --abort`).
- Version : `Cargo.toml`, `Cargo.lock` et `.github/release-please/manifest.json` passent à **0.103.3** ; `koharu.exe --version` et `koharu-batch --version` répondent 0.103.3.
- Build : `bun run build` (`cargo tauri build --no-bundle`) exit 0 en 2 min 39 s. Exe `da0a040e5682e21c1796fc4c162934749c9d0141fa6aa4881c3e4e2c0489038b` (127 349 248 octets), sidecar `d1f45a93289b838183b27335435684e9f52008032e0d33161e14dbc2379980ba` (68 338 688 octets).
- Release : `v0.103.3-port103` (paquet portable, exe, sidecar et `SHA256SUMS`) — supprimée le 4/12/2026 avec son tag.
- Paquet : `dist/KoharuBatch-0.103.3-port103-windows-x64-portable/` (236 fichiers) et zip `KoharuBatch-0.103.3-port103-windows-x64-portable.zip` (SHA-256 `d3b7587b6799fd90c290ebc7d22f2007c3dc0420c56546d41a5b8256878e43e9`) ; `dist/SHA256SUMS` 237 entrées, `sha256sum -c` OK.
- Installation `D:\Codex\KoharuBatch` : binaires 0.103.2 sauvegardés dans `_backup-20261204-010151-pre-0.103.3-release/` avec `SHA256SUMS-backup.txt` ; exe/sidecar 0.103.3 installés, hashs identiques au paquet, `--version` 0.103.3.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --all-targets` 0 ; `cargo test -p koharu-llm` 47/47 ; `cargo test -p koharu-canvas` 50/50 ; `bun x tsc --noEmit` koharu/ipc/ui 0 ; `bun run test` 40/40 (13 fichiers).
- Non couvert : distorsion/perspective (écartée), interaction réelle Ctrl-glisser dans l’app (le lancement GUI et CDP ont été vérifiés, le calcul est couvert par le test canvas).

Frontière amont — vérifiée le 3/12/2026 (portage du 4/12/2026, 83164b6d → 3187dfdb)
====================================================================================

- Avant le fetch, `upstream/main` local était `3187dfdbbba76feb2818b7b1f82a436f84d40b31` ; après `git fetch upstream --prune --force`, local et `git ls-remote upstream refs/heads/main` donnent toujours `3187dfdb` : aucune réécriture observée pendant la passe. Tags `0.107.0` et `0.107.1` récupérés ; `git rev-list --count 83164b6d..upstream/main` = **9**.
- Les dates `4/12/2026` ci-dessous reprennent la date des commits amont (auteur +0900) ; la vérification locale est datée du `3/12/2026` (date de l'hôte).
- `git rev-list --count 3187dfdb..upstream/main` = **0** : aucun commit postérieur à la frontière, donc aucun cherry-pick ni conflit. Les 7 commits de `dd544a5e..upstream/main` sont exactement `094b2e6b`, `e1e4517a`, `5a6d7119`, `aa8b90ea`, `e8c4b538`, `48d3a452` (porté en `b3ecd784`) et `3187dfdb` (les six autres écartés).
- Point de reprise vérifié : `3187dfdb`.

Build et paquet de release — 3/12/2026
=====================================

- `bun run build` (`cargo tauri build --no-bundle`) : exit 0 ; `koharu.exe` et `koharu-batch.exe` répondent `0.103.2`. Exe `932c98bc4cea63a18e12a371c20d87f244be87627e7743310ce8a49a22a8f8c2`, sidecar `9ed0752338fd475cccc4b8c7e08bc13313dc661a08e7c9f4788f302a160a9c31`.
- Paquet `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` (236 fichiers) et zip `KoharuBatch-0.103.2-port103-windows-x64-portable.zip` (273 907 923 octets, SHA-256 `9ec6ba1576f40972aa5cd564c7b7f74ac828405853b12ab012249851fc09fea3`). `dist/SHA256SUMS` a 237 entrées et `sha256sum -c` passe ; les deux exécutables extraits du zip ont les hashes ci-dessus.
- Installation `D:\Codex\KoharuBatch` : anciens binaires `2ec4a600…`/`8af0845a…` sauvegardés dans `_backup-20261204-001529-pre-0.103.2-release/` (`SHA256SUMS-backup.txt`) ; nouveaux exe et sidecar installés et vérifiés.

- `dd544a5e` → `1c9310b5` : glisser-déposer de fichiers et de dossiers sur la fenêtre, collage d'une image en nouvelle page, et raccourcis de l'éditeur après fermeture d'un menu. Conflits résolus en gardant les adaptations du fork :
  - `import.rs` : `ImportSource::Paths`/`Clipboard`, `page_files` par chemin, tri par chemin complet et `add` qui rend la première page ; `open_folder` et la découpe webtoon (`strip::pages`) sont conservés, et `open_folder` trie aussi par chemin complet.
  - `protocol.ts` régénéré par `cargo run -p koharu-desktop --bin ipc` (diff 7/3), sans oxfmt : le fichier suivi est la sortie brute du générateur.
  - `usePaste` appelle `commands.show(page)`, le fork n'ayant pas le `facing` amont ; `TitleBar` garde Batch et l'export et reçoit seulement Coller ; `CanvasWorkspace` reçoit `besideMenus` et le raccourci Coller, sans `key` ni `setOriginal`, absents du fork ; les 13 locales reçoivent `menu.paste`, `navigator.emptyDescription` vient du pick et `original` n'est pas ajouté.
  - Docs `projects.mdx` EN/JA/ZH fusionnées sans conflit. Trailer `(cherry picked from commit dd544a5e…)`.
- `48d3a452` → `b3ecd784` : ouverture/fermeture et changement de page sans flash noir, spread non écrasé ou tardif, zoom non périmé. Le fork n'a pas le lecteur : `Reader.tsx` supprimé, `facing`/`alone`, `show_alone` et `Canvas::face` non introduits ; `pages::show` garde `Screen::showing`. `Lockstep` et `Pacer` ajoutés, viewport et caméra nullables, `protocol.ts` régénéré. Conflits résolus dans `pages.rs`, `screen/mod.rs`, `CanvasWorkspace.tsx`, `ContextBar.tsx`, `store.ts` et `protocol.ts` ; trailer conservé, avec la note d'omission du lecteur dans le message.
- `88e478cc` : la caméra du store est effacée quand le projet n'a plus de page, y compris si la dernière page est supprimée sans quitter l'éditeur.
- `b5c56fae` : `ordered_page_files` partage le tri par chemin complet entre l'import et `open_folder`.
- Écartés :
  - `3187dfdb` (release 0.107.1) : version workspace, `Cargo.lock`, `CHANGELOG.md` et manifeste release-please, aucun code produit ; le fork garde 0.103.2 et son packaging.
  - `094b2e6b` (release 0.107.0) : version workspace, `Cargo.lock`, manifeste release-please et changelog upstream ; le fork garde 0.103.2 et son packaging, aucun code produit.
  - `63897894` (@sentry/nextjs 11.20 → 11.21), `e1e4517a` (lucide-react 1.79 → 1.84), `5a6d7119` (windows 0.62.2 → 0.101.0), `aa8b90ea` (mint 4.3.97 → 4.3.101), `e8c4b538` (oxlint 1.95 → 1.96) : montées de dépendances sans contenu fonctionnel, comme la politique déjà consignée pour 0.104–0.106.2. Le fork reste sur son jeu de dépendances 0.103.x ; le saut majeur `windows` 0.62 → 0.101 n’a pas de code amont associé et reste hors du périmètre de ce portage, comme les autres montées.
- `a76f3a89` : reformatage rustfmt de la branche de plafond 1 MP (`processor.rs`), seule dérive du formateur restante sur la branche ; aucun changement de comportement.
- Contrôles : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --all-targets` 0 ; `cargo test -p koharu-canvas` 48/48 ; `cargo test -p koharu-ml flux3_klein` 3/3 ; `cargo test -p koharu-batch` 23/23 ; `cargo test -p koharu-pipeline` 38/38 ; `cargo test -p koharu-llm` 47/47 ; `cargo test -p koharu-desktop --all-targets` 7/7 (l'invocation sans `--all-targets` ne liste aucun test) ; `bun x tsc --noEmit -p packages/koharu/tsconfig.json`, `-p packages/ipc/tsconfig.json` et `-p packages/ui/tsconfig.json` 0 ; `bun run test` 40/40 (13 fichiers).
- Non couvert : le glisser-déposer, le collage et le comportement d'ouverture/fermeture ou de changement de page n'ont pas été exercés dans l'app (aucune souris ni presse-papiers simulés) ; le paquet installé reste celui de 0.103.2.
- Audit par patches (4/12/2026) : `git merge-base HEAD upstream/main` est vide (histoires sans ancêtre commun) ; `git cherry HEAD upstream/main` donne 2793 équivalents et 203 `+` (le port adapté `48d3a452` garde un patch-id différent, donc reste `+`). Le dernier port fonctionnel est `48d3a452` → `b3ecd784` ; les 6 autres commits postérieurs sont la release 0.107.1, la release 0.107.0 et quatre montées de dépendances, tous écartés. Détail et disposition des 196 `+` antérieurs : `docs/porting/upstream-patch-audit-2026-12-03.md`.
- Point de reprise : `3187dfdb` ; au prochain tour, `git fetch upstream --prune`, `git ls-remote upstream refs/heads/main`, puis `git cherry HEAD upstream/main` et `git log 48d3a452..upstream/main`.

Fenêtre amont close (4/12/2026)
===============================

- `git fetch upstream --prune` puis `git fetch upstream --tags` : `upstream/main` = `820fe99c420ee8f8fb863a8cecd3c35759f7e327`, identique à `git ls-remote upstream refs/heads/main`.
- `git rev-list --count 820fe99c..upstream/main` = **0** : aucun commit à porter, aucun conflit, aucun code modifié. Les trailers des picks précédents sont intacts (`0335d65f`, `e9cec9c9`, `ae2bb9c0`).
- Point de reprise inchangé : `820fe99c`.

Paquet avec feedback et llama.cpp b12939 (4/12/2026)
====================================================

- Binaires du build `bun run build` du tour précédent (exit 0, 23 s, sidecar inclus) : exe `2ec4a60053bb889d32af60d946526d58aa0468a977cf3f98033bb24e2c6daab7`, sidecar `8af0845a0eac7304e6a0e2f4053c6424618fc2b65a410c383242fd199786b6b9` (`koharu-batch 0.103.2`).
- Paquet : `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` et son `.zip` (SHA-256 `9705aeffa2bc9d0400240858a16b4476fc1a89d6799d9144e2a0555a747d293a`) ; `dist/SHA256SUMS` régénéré (237 entrées) et `sha256sum -c` passe.
- Installation : binaires précédents (`7d2dd319…`, `e2d1c0e7…`) sauvegardés dans `D:\Codex\KoharuBatch\_backup-2026-12-03-pre-feedback-b12939/` avec `SHA256SUMS-backup.txt` ; nouveaux binaires installés, hashs identiques au paquet.
- Vérifié : app installée lancée depuis `D:\Codex\KoharuBatch` (CDP prêt en 7 s), vrai dialogue `Fichier` → `Batch translate folder`, deux sélecteurs natifs sur `.tmp-validation/install-check2/in` et `…/out`, `Démarrer` cliqué → dialogue fermé en **24 542 ms** pour **3 pages**, 3 PNG miroir (`003.png`, `ch01/001.png`, `hors série/épilogue.png`), sortie différente de sa source (`582c75b4…` → `6f81be58…`), app fermée sans processus restant. Captures `docs/proof/batch-0.103.2/install-check2-ready.png` et `install-check2-done.png`.
- Non couvert : lot de 20 pages et export dans le même dossier sur ce paquet.

Release 0.106.3 écartée (4/12/2026)
==================================

- Référence : `git fetch upstream --prune` puis `git fetch upstream --tags` (tag `0.106.3` récupéré ; tags du fork déjà présents refusés, sans écrasement) ; `upstream/main` = `820fe99c420ee8f8fb863a8cecd3c35759f7e327`, identique à `git ls-remote upstream refs/heads/main`.
- Un seul commit : `820fe99c` (release 0.106.3), **écarté** : version workspace 0.106.3, `Cargo.lock`, manifeste release-please et changelog upstream, dont l’entrée cite `8ec75deb` (bindings sd.cpp 1175), depuis porté en `89da360c` (voir note ci-dessous). Le fork garde sa version 0.103.2 et son packaging ; aucun code produit par ce commit.
- Note (3/12/2026) : `8ec75deb` est porté en `89da360c` (trailer) et `koharu-diffusion-sys` expose `RELEASE = "master-1175-ca21536"` ; les mentions « reste écarté » des sections 0.106.3 et 0.106 sont historiques.
- Aucun doublon : les trailers de `0335d65f` → `8f525f92`, `e9cec9c9` → `d63fe779` et `ae2bb9c0` → `0ae1cda0` sont toujours présents.
- Contrôles : `cargo test -p koharu-batch -p koharu-pipeline -p koharu-llm` 23/23, 47/47, 38/38 ; `cargo fmt --all -- --check` OK ; `bun x tsc --noEmit` OK ; `bun run test` 40/40 (13 fichiers) ; `bun run build` `BUILD_EXIT=0` en 23 s avec sidecar.
- App : démarrage en 3 s, dialogue Batch affiche `Auto`, `Hy-MT3 7B` listé et sélectionnable ; `models` → `auto koharu/hy-mt2-7b:Q4_K_M`, run explicite Hy-MT3 7B d’une page en 13,8 s (15 s processus).
- Point de reprise : `820fe99c` ; au prochain tour, `git fetch upstream --prune` puis `git rev-list --count 820fe99c..upstream/main`.

Portage amont suivant du 4/12/2026 (ae2bb9c0 → 0335d65f)
========================================================

- Référence : `git fetch upstream --prune` puis `git fetch upstream --tags` (tags du fork déjà présents refusés, sans écrasement) ; `upstream/main` = `0335d65fd9f2456f14b45f6498b27484242b3e94`, identique à `git ls-remote upstream refs/heads/main`.
- Deux commits, aucun écarté dans cet intervalle :
  - `e9cec9c9` → `d63fe779` : llama.cpp **b12939** (headers `ggml.h`/`ggml-backend.h`, `RELEASE`) ; trailer `(cherry picked from commit e9cec9c9…)`. Pick propre.
  - `0335d65f` → `8f525f92` : README, liens vers les collections Hugging Face par famille au lieu de chaque modèle ; trailer `(cherry picked from commit 0335d65f…)`. Pick propre.
- `8ec75deb` (sd.cpp master-1175) reste écarté pour la raison de la section précédente ; il est hors de l’intervalle de ce tour.
- Contrôles : `cargo test -p koharu-batch -p koharu-pipeline -p koharu-llm` 23/23, 47/47, 38/38 ; `cargo fmt --all -- --check` OK ; `bun x tsc --noEmit` OK ; `bun run test` 40/40 (13 fichiers) ; `bun run build` `BUILD_EXIT=0` en 279 s avec sidecar.
- App : démarrage en 3 s, dialogue Batch affiche `Auto`, `Hy-MT3 7B` listé et sélectionnable ; runtime llama.cpp `b12939` téléchargé dans le store, `models` → `auto koharu/hy-mt2-7b:Q4_K_M`, run explicite Hy-MT3 7B d’une page en 13,4 s (15 s processus).
- Référence alors en tête : `0335d65f` (dépassé par la section du dessus).

Portage amont du 4/12/2026 (3a78f7be → ae2bb9c0)
================================================

- Référence : `git fetch upstream --prune` puis `git fetch upstream --tags` (tags du fork déjà présents refusés, sans écrasement) ; `upstream/main` = `ae2bb9c0d3a35352107c91dadf8775e900991725`, identique à `git ls-remote upstream refs/heads/main`.
- `8ec75deb` (sd.cpp master-1175) **écarté** : il passe `koharu-diffusion-sys` de master-1171 à master-1175 et ajoute `sd_device_memory` au header. Le fork est pinné `master-1106-532d2c1.4` et aucun port bindings 1171 n’a été intégré ; appliquer seulement le header et `RELEASE` changerait l’ABI attendue sans runtime 1175 ni consommateur, et les commits bindings 1171 restent écartés. À reprendre si le fork monte de runtime sd.cpp.
- `ae2bb9c0` → `0ae1cda0` : capture de la fenêtre déplacée de `debug` vers `canvas` (disponible en release, attachée au feedback Sentry), options capture/highlight retirées du formulaire, six clés `feedback.*` retirées des locales, `enableScreenshot: false`, touches du formulaire isolées des raccourcis.
  - Adaptation : `annotate_typing`/`RubyEdit` absents du fork, seul `capture` a été ajouté ; imports `useIsMutating`/`useMutation` inutilisés dans notre `TitleBar`, remplacés par `invoke`.
  - Locales : les 13 locales reçoivent la suppression ; le `vi` réaligné du fork est conservé.
- Contrôles : `cargo test -p koharu-batch -p koharu-pipeline -p koharu-llm` 23/23, 47/47, 38/38 ; `cargo fmt --all -- --check` OK ; `bun x tsc --noEmit` OK ; `bun run test` 40/40 ; `bun run build` `BUILD_EXIT=0` en 69 s avec sidecar.
- App : démarrage en 2 s, dialogue Batch affiche `Auto`, `Hy-MT3 7B` listé et sélectionnable, `capture` renvoie un PNG de 130 237 octets en build release ; `models` → `auto koharu/hy-mt2-7b:Q4_K_M`, run explicite Hy-MT3 7B d’une page en 15,7 s.
- Référence alors en tête : `ae2bb9c0` (dépassé par la section du dessus).

Contrôles amont du 3/12/2026 (historique)
==========================================

- `git fetch --all --prune --tags` : le fetch global s’arrête sur un conflit de tags du fork (`v0.88.2`, `v0.88.3`, `v0.89.0` déjà présents, refusés sans écrasement) ; `git fetch upstream --prune` confirme `upstream/main` = `3a78f7be` (0.106.2), identique à `git ls-remote upstream refs/heads/main`.
- Écart `3a78f7be..upstream/main` = **0 commit** : rien à cherry-picker, aucun conflit, aucun commit écarté ce tour.
- Contrôles : `cargo test -p koharu-batch -p koharu-pipeline -p koharu-llm` 23/23, 47/47, 38/38 ; `cargo fmt --all -- --check` OK ; `bun x tsc --noEmit` OK ; `bun run test` 40/40 (13 fichiers) ; `bun run build` `BUILD_EXIT=0` en 65 s, sidecar reconstruit et exe produit.
- Défaut Auto : `koharu-batch models` → `auto koharu/hy-mt2-7b:Q4_K_M` ; Hy-MT3 7B explicite : 1 page en 15,1 s (16 s processus), 1 PNG.
- App (exe du build, CDP) : démarrage en 2 s, dialogue Batch affiche `Auto`, sélecteur listant `Hy-MT2 7B` et `Hy-MT3 7B`, sélection de `Hy-MT3 7B` affichée ; instance fermée ensuite.
- Référence alors en tête : `3a78f7be` ; section conservée pour l’historique.

Paquet reconstruit avec le portage amont (3/12/2026)
====================================================

Objectif : livrer le paquet qui contient les correctifs 0.104–0.106.2 déjà commités, l’installer à la place du 0.103.2 précédent et vérifier le vrai dialogue.

- Build : `bun run build` (`cargo tauri build --no-bundle`), `BUILD_EXIT=0` en 573 s ; côté `koharu-batch`, 4 min 00 s. Nouvel exe `koharu.exe` `7d2dd319e45b9a35c5e9e8ac634539ea96a850033d61132832919665533e8860`, sidecar `koharu-batch.exe` `e2d1c0e723669cefd6ec97d1ecb4702fe2fccf263ab33adb3c20506c0e2f9609` (`koharu-batch 0.103.2`).
- Paquet : `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` et son `.zip` (273 704 995 octets, SHA-256 `9a7acbf64cc42e330f9548d9f1df64d3c23826fed8babeb9a24efa1952a28da6`) ; `dist/SHA256SUMS` régénéré (237 entrées) et `sha256sum -c` passe.
- Installation : binaires précédents (`dd1407a7…`, `c85fb2f8…`) sauvegardés dans `D:\Codex\KoharuBatch\_backup-2026-12-03-pre-0.106-port/` avec `SHA256SUMS-backup.txt` ; nouveaux binaires installés et leurs hashs vérifiés.
- Vérifié : app lancée depuis `D:\Codex\KoharuBatch` (CDP prêt en 4 s), vrai dialogue `Fichier` → `Batch translate folder`, deux sélecteurs natifs sur `.tmp-validation/install-check/in` et `…/out`, `Démarrer` cliqué → dialogue fermé en **63 033 ms** pour **3 pages**, 3 PNG miroir (`003.png`, `ch01/001.png`, `hors série/épilogue.png`), sortie différente de sa source (`582c75b4…` → `48b9b2a7…`), app fermée sans processus restant. Captures `docs/proof/batch-0.103.2/install-check-ready.png` et `install-check-done.png` ; chrono dans `.tmp-validation/install-check/timing.json`.
- Non couvert : le lot de 20 pages et l’export dans le même dossier sur ce paquet.

Comparaison Hy-MT3 7B / Hy-MT2 7B (3/12/2026)
=============================================

Objectif : choisir le traducteur que `Auto` doit prendre par défaut sur la RTX 3070 8 GiB.

- Protocole : 20 pages miroir de `installed-20-check/tree-in` (copie, sources inchangées), CLI `koharu-batch run` aux réglages par défaut (fr-FR, mêmes détecteur/OCR/inpainting), traducteurs explicites `koharu/hy-mt3-7b:Q4_K_M` puis `koharu/hy-mt2-7b:Q4_K_M`, même store, en séquence, poids déjà en cache. Chrono du processus et ligne `N pages in …s` du CLI ; textes relus dans le projet temporaire, rendu contrôlé sur les pages 12 et 20.
- Vitesse : Hy-MT3 **163,2 s** (164 s processus), Hy-MT2 **133,1 s** (134 s) ; 8,2 s/page contre 6,7 s/page. Le meilleur relevé antérieur de Hy-MT2 était 74 s : le chrono dépend du chargement et de l’état de la carte, mais Hy-MT2 reste devant dans les deux campagnes.
- Mémoire : `models` estime Hy-MT3 à **6,7 GiB** (au-dessus du budget Auto de 6,4 GiB) et Hy-MT2 à **6,2 GiB** (dans le budget). Hy-MT3 ne tourne qu’en traducteur explicite, sans marge.
- Qualité : 20/20 PNG et **179/179 blocs traduits** pour les deux, aucun bloc vide ou laissé en japonais, 19 traductions identiques. Français fluide des deux côtés ; Hy-MT2 plus idiomatique, Hy-MT3 plus littéral. Erreurs relevées : Hy-MT3 « La clé, tu devrais la garder » (pour « tu dois avoir la clé ») et « Reste ici jusqu’au mois » ; Hy-MT2 « Salut, comment ça s’est passé ? » (pour « tu allais bien ? ») et un prénom inventé (« Haru »). Aucun avantage décisif.
- Décision : **Auto garde `koharu/hy-mt2-7b:Q4_K_M`** — qualité comparable, plus rapide et dans le budget ; Hy-MT3 7B reste sélectionnable à la main. Aucun changement de `machine.rs` : `Auto` écartait déjà Hy-MT3 faute de place.
- Preuves : `docs/proof/hy-mt-compare/` (`hy-mt3-7b.md`, `hy-mt2-7b.md`, `compare.txt`, pages 20 rendues par chaque modèle). Non couvert : une seule passe par modèle, pages synthétiques, une seule carte.

Portage amont 0.104–0.106.2 (4/12/2026)
========================================

Objectif : reprendre les correctifs amont publiés depuis 0.103, sans casser le lot validé. Référence utilisée : `upstream/main` = `3a78f7be` (0.106.2).

Porté (`amont` → `local`) :

- `a2781ede` → `179c0793` : i18n vietnamienne, réalignée sur le schéma de locales du fork (25 clés ajoutées, 116 clés d’une UI plus récente retirées).
- `57dc415c` → `61ba3be6` : CLI tauri dont l’AppRun est 0755.
- `8f83e96e` → `53351b09` : contexte entier du modèle local de l’agent.
- `abe71eab` → `4ce32db1` : mots longs coupés dans les toasts.
- `e37b6fc2` → `273529d4` : llama.cpp `b12914` (runtime et bindings).
- `25d73765` → `9c695692` : tooltips longs et survol seul.
- `97d21327` → `efa0317c` : Hy-MT3 1.8B, 7B, 30B A3B au catalogue ; `machine.rs` les classe (`hy-mt3-30b-a3b` derrière Index 35B, `hy-mt3-7b` derrière Hy-MT2 7B, `hy-mt3-1.8b` derrière Hy-MT2 1.8B). Mesure sur 20 pages : Auto = `koharu/hy-mt3-7b:Q4_K_M` (5,6 GiB), 20 PNG miroir en **184,3 s** (187 s pour le processus, téléchargement du modèle compris) ; Hy-MT2 reste le défaut mesuré à 74,09 s dans l’app installée, donc Hy-MT3 reste derrière lui tant qu’aucune preuve de qualité ne le justifie.
- `b0214ae8` → `58411976` : pin wgpu `fc73f40c`, crash des anciens GPU Intel au lancement.
- `6f6ced3c` → `adb98223` : pas de vérification de mise à jour au lancement en dev (adapté à `check()` du fork).
- `cdf601e8` → `6cf6983e` : noms de modèles longs affichés entiers.
- `ed4335db` → `0687945c`, `32a8cfb9` → `d8d86fc4` : exemple CLI `prompt` et son `--temperature`.
- `8671154a` → `4e5fc4e2`, `780364e5` → `60847240`, `dae94eb9` → `0716363e` : alignement des dessins des modèles d’édition, courbes de ton, niveaux sur la luminance et ton des retraits (conflit résolu dans `inpaint/model.rs` : le wrapper `matched` disparaît, l’alignement et le ton passent par `redraw.rs`).
- `c7d6fb85` → `faf78c84` : vitesse, quantité et temps restant des téléchargements (bloc « pages en cours » retiré, il vient de la galerie non portée).
- `cec7c766` → `0d6ca391` : message d’erreur copiable depuis son toast (`showError`).
- `8aeccf50` était déjà présent (`c27095eb`, même correctif de masque LaMa) : cherry-pick vide, rien à faire.

Écarté, avec la refonte manquante à revisiter :

- `b18a8d99` (texte vertical couché centré sur l’em box) : dépend de `962de5b7`, les spans à orientation et les marques d’emphase du format 1.3.0 ; le fork n’a ni `Orientation` dans `koharu-scene` ni `em_centre` dans le renderer.
- `fdd04065` (mots vietnamiens non coupés) : dépend de la refonte du calcul de lignes qui note `inside_words` (`fit.rs`) et des fichiers `ruby.rs`/`emphasis.rs`, absents du fork ; le commit supprime d’ailleurs ces fichiers chez nous.
- `62d4de9f` (JPEG/WebP avec qualité, CBZ des deux, PNG sans canaux inutiles) : dépend de `2d882afc`, l’export PDF et le format `ExportFormat`/`ImageFormat` structuré ; le fork n’a que `"png" | "psd" | "cbz"`.
- `6403f346` (détections onomatopées/style opt-in, dilatation, seuils sous Advanced) : dépend de `7955303e`, la lecture de style par `YuzuMarkerFontDetection` ; le modèle et ses noyaux n’existent pas dans le fork.
- `b64a7e45` (sd.cpp `master-1171`), puis `ec327281` (setters chaînés), `a8856776` (journal des erreurs sd.cpp) et `b3256e16` (denoisers INT8) : dépendent des bindings sd.cpp de `master-1171`, absents de `koharu-diffusion-sys`.
- `801bdfed` (brouillon par couches MTP) : dépend de `f10adb26`, le découpage du moteur local en chargement, réutilisation de préfixe et choix de token ; le moteur du fork n’est pas découpé ainsi.
- Les releases `97e1ce1e` et `3a78f7be` et les montées de dépendances n’ont pas de contenu fonctionnel.

Contrôles : `cargo test -p koharu-pipeline -p koharu-llm` (47 + 38) et `cargo check -p koharu-llm --examples` 0 ; `cargo test -p koharu-batch` 23/23 ; `tsc --noEmit -p packages/koharu` 0 ; `vitest` 40/40 ; `oxfmt --check` passe sur les fichiers changés (le contrôle sur tout `packages` signalait 29 fichiers déjà non formatés avant ce portage, hors périmètre ; il en signale 25 depuis le nettoyage du 4/12/2026). Le paquet installé reste celui de 0.103.2 : l’app de `D:\Codex\KoharuBatch` n’a pas été reconstruite dans cette passe, et la comparaison Hy-MT3/Hy-MT2 reste à refaire.

Validation du paquet 0.103.2 par sa commande de dialogue (3/12/2026)

Validation du paquet 0.103.2 par sa commande de dialogue (3/12/2026)
====================================================================

Objectif : prouver sur le paquet lui-même, pas sur un binaire de debug, que le modèle choisi dans le dialogue arrive au moteur et que 20 pages hétérogènes tiennent sous 5 minutes. Détail et tableau par page : `docs/proof/batch-0.103.2/RESULTS.md`.

Méthode : le paquet est lancé depuis son dossier avec `KOHARU_REMOTE_DEBUGGING_PORT=9333` (opt-in du build release) ; `run-dialog.ts` (Bun, CDP) exécute `window.__TAURI_INTERNALS__.invoke("start_batch", {input, output, lang, translator, onProgress: "__CHANNEL__:<id>"})`, la commande et le canal de progression du dialogue. Aucune souris ni clavier réels.

Mesuré :

- Auto, 20 pages synthétiques : `machine NVIDIA GeForce RTX 3070`, `budget 6.4 GiB of the 8.0 GiB card`, `translator koharu/hy-mt2-7b:Q4_K_M at 6.2 GiB; koharu/index-translate-9b:Q4_K_M is 7.3 GiB and doesn't fit` ; `20 pages in 134.8s` (135,9 s pour l’invoke), 20 PNG `p01.png`…`p20.png`, noms et dimensions des sources respectés (`p02.jpg` → `p02.png`).
- Choix explicite `koharu/index-translate-9b:Q4_K_M`, 3 pages : `translator koharu/index-translate-9b:Q4_K_M`, `3 pages in 106.7s`, 3 PNG. Ce modèle raisonne (~25–35 s/page) et reste hors budget Auto.
- Pages : 900×1300 à 1600×2400, 0 à 20 bulles, couleur et N&B, une page blanche (`generate-pages.ps1`) ; traduction par page 0,0 s (blanche) à 16,1 s (p20, la plus chargée), 18,1 s pour la première (chargement du modèle), 13,8 s d’étapes d’image pour les 20.
- Export, trois lots de plus sur le même paquet : destination distincte `distinct-out` (20 pages, 256,4 s à froid puis 125,1 s, 20 PNG, sources à 20 fichiers et 20 hashs inchangés) ; arborescence `tree-in` (`cover.png`, `ch1/001.png`, `ch1/002.jpg`, `ch2/001.png`, `ch2/002.jpg`) → `tree-out` reflète `cover.png`, `ch1/001.png`, `ch1/002.png`, `ch2/001.png`, `ch2/002.png`, sans écrasement (hashs deux à deux différents), 60,3 s ; même dossier `same-folder` → `001-translated.png`, `002.png`, `003-translated.png`, scans intacts, 38,9 s.
- App et sidecar reconstruits ensemble (`bun run build`, `BUILD_EXIT=0`) : exe `dd1407a7…` (`koharu 0.103.2`), sidecar `c85fb2f8…`, zip `02ca81d6…` ; `dist/SHA256SUMS` couvre les 236 fichiers du dossier et le zip (237 entrées, hors lui-même), `sha256sum -c` passe, exe et sidecar extraits du zip identiques à ceux du dossier.
- Paquet 0.103.2 installé dans `D:\Codex\KoharuBatch` (aucun fichier du paquet manquant ; binaires précédents, `19c5b8e7…` et `24168271…`, sauvegardés dans `_backup-2026-12-03-pre-0.103.2/` avec `SHA256SUMS-backup.txt`). L’app installée démarre depuis ce dossier (fenêtre `KoharuBatch`, CDP à l’écoute) et un lot Auto de 5 pages piloté par `start_batch` y écrit ses 5 PNG miroir en 29,0 s (`docs/proof/batch-0.103.2/installed-app-out`) ; app fermée, aucun processus restant. Parcours souris refait par le vrai dialogue de l’app installée (`Fichier` → `Batch translate folder`, deux sélecteurs natifs remplis par message de fenêtre, `Démarrer` cliqué) : `tree-in` → `dialog-app-out`, 5 PNG miroir, dialogue fermé en 25 s ; captures `dialog-picked.png` et `dialog-done.png`, conducteur `drive-ui.ts`.
- Lot de 20 pages par ce même dialogue (3/12) : `dialog20/tree-in` (20 pages, 5 sous-dossiers, PNG+JPG, « 002 scan.jpg », « hors série/épilogue.png ») → `dialog20/out-different`, `Démarrer` cliqué → dialogue fermé en **71,67 s**, 20 PNG miroir ; mêmes 20 pages vers `tree-in` : **72,07 s**, 15 `-translated.png` + 5 `.png`, sources inchangées. `Auto` = `koharu/hy-mt2-7b:Q4_K_M` (6,2 GiB), annoncé par le run. Preuves, captures et checklist « à valider » dans `docs/proof/batch-0.103.2` (`CHECKLIST.md`).
- Restes d’anciennes installations supprimés de `D:\Codex\KoharuBatch` (`bootstrap.exe`, `bootstrapc.exe`, `uninstall.exe`, `koharu/` et `test_output*`, ~13 Go) ; `koharu/projects/manga.khr` (+ wal) conservé dans `_backup-2026-12-03-pre-0.103.2/projects/` avec ses hashs. 236/236 fichiers du paquet toujours présents, exe `dd1407a7…` et sidecar `c85fb2f8…` inchangés, app relancée depuis ce dossier (fenêtre `KoharuBatch`, CDP prêt en 2 s).
- Délégation prouvée sur le paquet : sidecar renommé, `start_batch` échoue avec « koharu-batch.exe was not found » ; restauré, le lot rend le miroir d’arborescence. Sur l’app reconstruite : `tree-in` → `tree-out-app` (5 pages, 24,1 s, hashs deux à deux différents), même dossier (3 pages, 22,7 s), Auto 20 pages (86,3 s, 20 PNG) ; 28/28 sources inchangées.

Corrigé : le choix explicite Index 9B chargeait puis faisait échouer tout le lot (`the model couldn’t describe the chapter: … the answer reached the model’s token limit`). Le dossier de chapitre est facultatif : `translate/mod.rs` journalise l’échec et traduit sans dossier. Le lot 9B finit ; les 20 pages Auto ont été remesurées après ce correctif.

Corrigé aussi : un dossier d’entrée ne livrait que ses images de premier niveau, donc un sous-dossier perdait ses pages sans erreur. `source.rs` parcourt l’arborescence (`Page.relative`), `export.rs` la reproduit sous la destination et `run.rs` crée les dossiers parents ; les archives restent aplaties. 23 tests, clippy 0.

Non exercé : pages synthétiques et non des scans ; une seule machine ; le dialogue n’a pas été cliqué (sa commande a été appelée) ; l’exe de l’app n’a pas été reconstruit, donc la traduction lancée depuis l’éditeur garde l’ancien comportement de dossier ; seuls `p01` et `p20` du rendu français ont été relus.

Lot repris de zéro, modèle choisi selon la machine (3/12/2026)
=============================================================

Objectif : reprendre le fonctionnement du lot, choisir le modèle de traduction selon les capacités de la machine, tenir 20 pages en moins de 5 minutes, et exporter les images traduites dans le dossier source ou dans un autre.

Changements :

- `koharu-batch` est réécrit autour de quatre modules : `machine` (sonde la carte, choisit le modèle), `source` (dossier, image ou `.cbz`, avec le nom de chaque page), `export` (un PNG par page sous le nom de sa source), `run` (orchestration). `preset.rs` disparaît : il budgétait 8 GiB sans interroger la carte.
- `auto`, devenu le défaut, demande au runtime sa carte, lit sa mémoire, et prend le meilleur modèle de traduction du catalogue dont le pic estimé tient dans 80 % de la carte. Ces 20 % gardent de la place au contexte et aux trois modèles d’image, qui restent chargés pendant tout le chapitre ; un modèle chargé à ras bord reçoit un contexte réduit et ralentit les pages. `--vram-budget` remplace ce budget ; `koharu-batch models` liste chaque candidat, son estimation et s’il tient.
- Les faits viennent du catalogue : `koharu-llm` expose `catalog_models` et `weights_bytes` (taille réelle du fichier une fois téléchargé), `koharu-runtime` expose `Repository::local_path`. L’ordre de préférence (Index-Translate 35B-A3B, 9B, Hy-MT2 7B, Index 2B, Hy-MT2 1.8B) vit dans `machine.rs`.
- Un chapitre exécute d’abord ses étapes d’image (détection, OCR, nettoyage), puis sa traduction, en deux runs du pipeline. Mesure : une traduction de page prend 1 s seule et 15 s quand les étapes d’image d’un chapitre tournent en même temps sur la même carte ; les 20 pages passaient ainsi de ~10 min à 36–41 s. Effet secondaire : le dossier du chapitre est appris une fois toutes les pages reconnues.
- `export` garde le nom de la source (`001.jpg` → `001.png`). Dans le dossier source, une page dont le PNG écraserait sa source devient `001-translated.png` ; rien d’autre n’est modifié.
- L’interface transmet enfin `--translator` (le choix du dialogue était ignoré) ; sans choix, `auto`.
- Version 0.103.2 : `Cargo.toml`, `Cargo.lock`, `.github/release-please/manifest.json`.

Mesuré (RTX 3070 8 GiB, Windows, store existant) :

- `koharu-batch models` : carte 8.0 GiB, budget 6.4 GiB (80 %) ; Index 9B estimé 7.3 GiB (non), Hy-MT2 7B 6.2 GiB (oui), auto = `koharu/hy-mt2-7b:Q4_K_M`.
- 20 pages 1200×1700 (20 copies de `docs/proof/ui-0.103.1/page_test.png`, 3 bulles) avec le sidecar du paquet 0.103.2 : 80 étapes, 20 PNG `001.png`…`020.png`, `20 pages in 41.1s`, processus 44 s. Même lot au build précédent : 36.1 s / 39 s.
- Dossier source = dossier de sortie, 2 pages (`001.png`, `002.jpg`) : `001-translated.png` et `002.png` écrits, SHA-256 des deux sources inchangés.
- Budget 1024 MiB : refus avant lecture, « the smallest, Hy-MT2 1.8B, is estimated at 2.9 GiB… », code 1.
- Contrôles : `cargo test -p koharu-batch` 20/20 ; `cargo clippy -p koharu-batch --all-targets -- -D warnings` 0 ; `cargo fmt -p koharu-batch --check` 0 ; `bun run build` `BUILD_EXIT=0` (4 min 25 s).
- Paquet de cette passe (hashs remplacés depuis par ceux de la section en tête) : `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` (596 Mo, `LISEZ-MOI.txt`, locales), zip `KoharuBatch-0.103.2-port103-windows-x64-portable.zip`, `dist/SHA256SUMS` ; exe `bac7016e47e45bd0f69b506d21fa9caec4303fc349e6e04fa3533e81321e4755`, sidecar `8dbb65215eeea9a1a036ef4fdf0add03a43ba704664e1827e10a109dec841c47`, zip `78537775476b08a9fe06f285048f89c787c6de70e7bba5eb6f9c95f60d5db740`. Les deux binaires répondent `0.103.2`.
- Démarrage du paquet : fenêtre `KoharuBatch`, MCP à l’écoute sur 7878, fermeture propre, aucun processus restant.

Non exercé :

- Le dialogue du lot n’a pas été cliqué sur ce build ; le passage de `--translator` est compilé et le paquet démarre, mais le parcours source → sortie → `Start` n’a pas été rejoué. Le sélecteur de dossier natif n’a pas été piloté.
- Autres cartes (CUDA/ROCm/MPS), traducteurs hébergés, entrée `.cbz`.
- Les 20 pages mesurées sont 20 copies d’une page de test à 3 bulles ; un chapitre réel porte plus de texte par page.

Version locale 0.103.1 (2/12/2026)
==================================

Objectif : aligner les fichiers de version locaux sur la dernière version réellement portée, puis reconstruire et vérifier le paquet avant de le déclarer prêt.

Décision : la branche `port/upstream-0.103` reprend les correctifs amont jusqu’à **0.103.1**. La release amont plus récente `0.104.0` n’est pas portée dans ce fork ; afficher `0.104.0` serait donc faux. La version locale passe de `0.93.0` à `0.103.1`.

Changements :

- `Cargo.toml` : version de l’espace de travail `0.93.0` → `0.103.1` ; `Cargo.lock` régénéré avec les paquets `koharu*` en `0.103.1`.
- `.github/release-please/manifest.json` : `0.93.0` → `0.103.1`.
- `dist/KoharuBatch-0.103.1-port103-windows-x64-portable/` et son `.zip` remplacent le paquet `0.93.0-port103` ; `LISEZ-MOI.txt` et `dist/SHA256SUMS` alignés.
- Aucun changement fonctionnel de code dans cette passe.

Build : `bun run build` (`cargo tauri build --no-bundle`) avec `$HOME/.cargo/bin` dans le `PATH`, `BUILD_EXIT=0` en 3 min 00 s. Nouvel exe `koharu.exe` 125 975 552 octets, SHA-256 `19c5b8e754dca22be9ef8be72231d977412014b51459c4e2f1e61c1b9ec8f7de` ; sidecar `koharu-batch.exe` 67 518 976 octets, SHA-256 `acffc08f28d524f7420cdcb1e759eea9f3c855ebe20525d78e170b0ff71a8a2c`. Les deux binaires installés dans `D:\Codex\KoharuBatch` ont ces hashs ; les versions `0.93.0` sont sauvegardées en `*.bak-20261202-1319`.

Vérifié :

- Nouvel exe lancé sans variable : fenêtre `KoharuBatch`, MCP `initialize` → `koharu 0.103.1`, aucun port CDP 9222.
- `koharu-batch.exe --version` → `koharu-batch 0.103.1`.
- Lot CLI `0.103.1` sur `.tmp-validation/version-0.103.1` avec `page_test.png` : `RUN_EXIT=0`, 4 étapes, `image1.png` 1200×1700 et `project.khr` écrits, `page_test.png` inchangé (`d9c04796…`), rapport 3 blocs traduits / 0 non.
- Tests : `vitest` 38/38, `cargo test -p koharu-batch` 13/13, `cargo fmt --check` OK.
- Paquet portable : `KoharuBatch-0.103.1-port103-windows-x64-portable.zip`, SHA-256 `76289f85413e4399d64caea64fa9f990571e0743b6665d7a7aefcc87b344289e`.

Parcours UI natif 0.103.1 validé :

- Application installée lancée sans variable, dialogue `Batch translate a folder`, puis sélecteur Windows `Sélectionner un dossier` pour la source et la sortie. Le dossier de test `v103` a été sélectionné dans la vue native et validé par le bouton natif `Sélectionner un dossier` ; les deux champs affichent `C:\Users\endymion\Documents\v103` et `Start` est actif (`docs/proof/ui-0.103.1/dialog-both-folders.png`).
- `Start` cliqué dans l’interface : le processus `koharu-batch` a tourné, puis le projet s’est ouvert avec `3 / 3` et le rendu visible (`docs/proof/ui-0.103.1/translated-window.png`).
- Sorties : `image1.png` 1200×1700 (SHA-256 `0df5b1a547cd2d25c59bc0e4d17d16cf306d95cd91830e696e4069a16cd986a9`), `project.khr` (SHA-256 `0d281cbe2bcfe4d59d267261c03d0cf93b22750a7e8f95a3b4390123835fc420`), source `page_test.png` inchangée (`d9c04796d9d41fbce9549d5a6a57adbc9fd52ad93577d4ee0eb8b8a29589c83d`) ; rapport `3 blocs traduits / 0 non` dans `docs/proof/ui-0.103.1/report.json`.
- Cause du blocage précédent : remplir le champ `Dossier :` (contrôle Edit 1152) par messages ne validait pas la navigation ; le bouton natif rendait `Documents`. `SendInput` n’atteignait pas le champ sans focus réel. La solution fiable a été de sélectionner l’élément `v103` dans la vue native via UI Automation, puis d’actionner le bouton natif. Aucun code de l’application n’a été modifié. Détail : `docs/proof/ui-0.103.1/PROOF.md`.
- Emplacement des preuves : `docs/proof/ui-0.103.1/`, non ignoré par git (`git check-ignore` ne retourne aucun chemin). Le harnais `docs/proof/ui-0.103.1/harness/` résout `$ProofRoot` depuis `$PSScriptRoot` et y écrit par défaut les captures.

Lot même dossier et rendus `image` (2/12/2026)
==============================================

Objectif : permettre de choisir le même dossier en entrée et en sortie du lot, sans écraser les pages sources, puis vérifier ce comportement sur le build installé.

Changement :

- `BatchDialog` n’impose plus deux dossiers distincts : les deux champs peuvent porter le même chemin et `Start` reste actif.
- `koharu-batch` écrit les rendus `image1.png`, `image2.png`, … au lieu de `page1.png`, … ; tests, docs et locales mis à jour, clé `sameFolder` retirée.
- `crates/koharu-batch/src/run.rs` documente le préfixe `image` pour le cas même dossier.

Build installé : `koharu.exe` 125 969 408 octets, SHA-256 `9b496f957ba0b609d82cf614b7a4a74edac40ee6b1983d09a376d90f74424c18` ; `koharu-batch.exe` 67 519 488 octets, SHA-256 `144537c1cbef16eb43b30ebb3867d4a79453c14800ca5c5f7cffe0520ab97e9b`. Les versions précédentes sont sauvegardées en `koharu.exe.bak-20261202-1240` (`d5fb…`) et `koharu-batch.exe.bak-20261202-1240` (`2cee…`).

Vérifié :

- CLI release, dossier `.tmp-validation/same-folder` utilisé à la fois en `--input` et `--output` : `source.png` garde son SHA-256 `d9c04796…`, `image1.png` (1200×1700) et `project.khr` sont écrits, 4 étapes, `BATCH_RUN_EXIT=0`.
- Application installée lancée **sans variable** : le vrai sélecteur Windows a été ouvert pour chaque champ, le chemin `.tmp-validation/native-same-folder` saisi dans le champ natif `Dossier :` puis validé par le bouton natif `Sélectionner un dossier`. Les deux champs affichent le même chemin et `Start` est actif.
- Le bouton `Start` de l’interface a lancé le batch ; le processus `koharu-batch` a tourné puis s’est terminé ; le projet s’est ouvert avec `3 / 3` et les textes français visibles. `source.png` garde `d9c04796…`, `image1.png` (1200×1700) et `project.khr` sont écrits dans le même dossier ; le rapport donne 3 blocs traduits et 0 non traduit.
- Preuves système : `.tmp-validation/native-same-folder-active.png` (même chemin, bouton actif), `native-running.png` (`Starting…`), `native-translated-window.png` (fenêtre native avec la page traduite), `native-folder-dialog.png` et `native-output-dialog.png` (sélecteurs natifs), `native-same-folder-image1.png`, `native-same-folder-report.json`, `native-same-folder-hashes.txt`.
- Contrôles : `vitest` 38/38, `cargo test -p koharu-batch` 13/13, `cargo fmt --check`, `oxfmt --check`, locales JSON valides.
- Les clics sur l’interface ont été adressés à la fenêtre par messages Windows parce que le curseur global n’est pas déplaçable dans cette session ; le dialogue natif, son champ `Dossier :`, son bouton `Sélectionner un dossier` et le bouton `Start` sont réels. Aucune injection dans l’état React.
- `dist` local : `koharu.exe` `9b496…`, `koharu-batch.exe` `1445…`, zip `KoharuBatch-0.93.0-port103-windows-x64-portable.zip` SHA-256 `5f4dded7ab00802036d50237517cb35420d4dcf7842050b977db6ea0791cecae` ; `dist/SHA256SUMS` mis à jour.

Après le test : instance arrêtée, dossier de test supprimé, relance par le raccourci **sans** variable : PID 31824, page Projects vide (`native-normal-projects.png`), MCP 7878, aucun port 9222/3000/4000, variable absente des environnements User et Machine.

Exe final installé : preuve GUI par opt-in (2/12/2026)
=====================================================

Objectif : prouver la traduction depuis l'interface d'un exe release installé, pas sur un build temporaire. L'exe `c9611a84…` ne pouvait pas être piloté (CDP désactivé en release) ; sur accord explicite, le flag `KOHARU_REMOTE_DEBUGGING_PORT` a été ajouté, le build release reconstruit et installé.

Build installé : `koharu.exe` 125 969 408 octets, SHA-256 `d5fb6b5f1bc06b9d586acc85028d308b57e90601228bcad22112bf2958cba747`, reconstruit par `bun run build` (`cargo tauri build --no-bundle`) avec le flag opt-in. L'exe précédent (`c9611a84…`) est sauvegardé en `koharu.exe.bak-20261202-120754` ; la sauvegarde d'origine `fcf5cab1…` reste intacte.

Vérifié :

- Lancement de test par le raccourci, avec `KOHARU_REMOTE_DEBUGGING_PORT=9222` seulement pour cette instance : CDP sur 127.0.0.1:9222, page `http://tauri.localhost/`, MCP sur 7878.
- Projet `projects/Proof.khr` (page 1200×1700, 0/3) ouvert dans la fenêtre par `open_project_path` via CDP ; l'interface affiche `0 / 3` puis `3 / 3`.
- Pipeline `translate` lancé via MCP : `ended`/`done`, 3/3 ; textes relus par `get_page` : « Aujourd'hui, le temps est magnifique. », « Bonjour ! », « Le lendemain matin, la ville était silencieuse. » (`.tmp-validation/final-release-texts.json`).
- Preuves visuelles : `.tmp-validation/final-release-window.png` (fenêtre native, page traduite et calques), `final-release-view.png` (rendu de la page), `final-release-ui.png` (capture CDP).
- MCP 127.0.0.1:7878 : `initialize` → `koharu 0.93.0` ; `tools/list` → `get_project`, `get_page`, `get_layer`, `edit`, `run`, `wait`, `stop`, `view_page`.
- Traduction exécutée par le sidecar du paquet installé, `D:\Codex\KoharuBatch\koharu-batch.exe` (même version/dist) : copie de `Proof.khr` dans `.tmp-validation/final-proof/`, `run --overwrite --output … --stages translate --target fr-FR --deterministic` ; `texts=3`, `outcome=done`, `EXIT=0` (`.tmp-validation/final-exe-sidecar.log`).
- Sortie relue depuis le projet : `report --project …` → 3 blocs traduits, 0 non ; « Il fait beau aujourd'hui, n'est-ce pas ? », « Bonjour ! », « Le lendemain matin, la ville était silencieuse. » (`final-exe-report.json`) ; page rendue `.tmp-validation/final-exe-page1.png` avec ces textes.

Le pilotage a été rendu possible sans affaiblir le lancement normal :

- `crates/koharu-desktop/src/lib.rs` lit `KOHARU_REMOTE_DEBUGGING_PORT` uniquement dans le build release et n'active CDP que si la variable est présente, sur le profil `cef-debug` ; variable absente, le comportement release d'origine est conservé.
- `crates/koharu/src/main.rs` garde `struct Cli {}` : aucun argument n'est accepté, la variable d'environnement est le seul canal.
- Le build de test précédent avec `debug_assertions` n'est pas utilisé ; la preuve ci-dessus est celle de l'exe installé `d5fb6b5f…`.

Limite de la preuve : l'ouverture du projet a été faite par la commande `open_project_path` via CDP, pas par un clic dans la liste ; le pipeline a été lancé par MCP, pas par le bouton « Lancer ». Ces canaux passent par le même backend et la même session que l'interface, et la fenêtre montre le résultat 3/3 ; un clic humain n'a pas été rejoué.

Après la preuve : l'instance de test a été arrêtée, `projects/Proof.khr` supprimé (`projects/` vide), puis l'app relancée une fois par le raccourci **sans** variable : page Projects (`No projects yet`, `.tmp-validation/final-clean-ui.png`), MCP 7878, aucun port 9222. Aucune variable n'est persistée ; le flag opt-in ne s'active que si on le passe explicitement.

Installation finale : `koharu.exe` = `d5fb6b5f…` (125 969 408 octets) ; `koharu.exe.bak-20261202-120754` = `c9611a84…` (ancien exe final) ; `koharu.exe.bak-20261202-111226` = `fcf5cab1…` (sauvegarde d'origine) intacte. Aucun serveur de dev ; seul 7878 écoute. Le dossier `dist/` a été mis à jour localement (exe portable et zip port103, SHA-256 `2ff4eb4c5993600d6a4640df190ed2fb0127873df00f228598d9db5085c9024a`), sans livraison git.

Version de validation 0.103 (2/12/2026)
=======================================

Construite depuis `port/upstream-0.103` (35 commits d'avance sur `main`), version affichée inchangée : 0.93.0.

Correctif de paquet : l'exe livré le 2/12 à 10:15 avait été compilé par `cargo build --release`, qui laisse Tauri en mode dev et charge `http://localhost:3000` (`ERR_CONNECTION_REFUSED`). Reconstruit par `bun run build` (`cargo tauri build --no-bundle`) : interface embarquée, `koharu.exe` 125 893 120 octets, SHA-256 `c9611a84a1d2f58fd31f903548f8833d51e308dea3056d600381ea9cbca52f87`. Le zip et `dist/SHA256SUMS` ont été refaits. Remplacé le 2/12 à 12:07 par le build opt-in `d5fb6b5f1bc06b9d586acc85028d308b57e90601228bcad22112bf2958cba747` (125 969 408 octets, voir la section en tête) ; l'exe `c9611a84…` est conservé en sauvegarde.

Vérifié :

- Démarrage depuis le dossier dist, sans argument : fenêtre « KoharuBatch », Responding=True, page Projects affichée, MCP à l'écoute sur 127.0.0.1:7878.
- Chemin principal, sidecar du paquet dist avec `KOHARU_STORE=D:/Codex/koharu/store` : page de test 1200×1700 → détection, OCR (3 crops), nettoyage, traduction fr-FR des 3 textes, `BATCH_EXIT=0` ; sortie `page1.png` lisible (« Bonjour ! », « Il fait beau aujourd'hui, n'est-ce pas ? », « Le lendemain matin… »).
- Rendu > 4096 px : page 5200×2300 traitée et rendue en 5200×2300 ; ouverte dans l'éditeur et affichée à 10 %.
- UI (build debug, CDP 4000, Next 3000) : projet ouvert par `open_project_path`, canvas rendu, 3/3 traduits ; sélection d'une bulle puis `Delete` retire la bulle et son texte en une fois (3→2 blocs), sans erreur ; `Ctrl+Z` restaure (3 blocs).
- Zip `dist/KoharuBatch-0.93.0-port103-windows-x64-portable.zip` : SHA-256 `a495f59697ff2cfaf252986b07ffe02f9ca2ebdaa12b4c9958747ffc9aa38949`.

Non exercé : `Ctrl+X` au caret (la saisie du canvas passe par la couche native CEF, hors de portée de CDP sans input OS), chemins GPU autres que CUDA, lot complet.

Installation `D:\Codex\KoharuBatch` (2/12/2026)
---------------------------------------------

L'exe utilisé par les raccourcis portait l'ancien build défectueux (erreur `localhost`). Sauvegardé en `D:\Codex\KoharuBatch\koharu.exe.bak-20261202-111226` (108 601 344 octets, SHA-256 `fcf5cab1efc6cb1041f1744d693fb0e37ebc41f5f2eb44f55ed8f11ddb7d9c0c`), puis remplacé par l'exe corrigé du paquet dist : 125 893 120 octets, SHA-256 `c9611a84a1d2f58fd31f903548f8833d51e308dea3056d600381ea9cbca52f87`. Remplacé le 2/12 à 12:07 par le build opt-in `d5fb6b5f1bc06b9d586acc85028d308b57e90601228bcad22112bf2958cba747` (125 969 408 octets), après sauvegarde de l'exe `c9611a84…` en `koharu.exe.bak-20261202-120754`.

Raccourcis Bureau et Menu Démarrer relus : cible `D:\Codex\KoharuBatch\koharu.exe`, dossier de travail `D:\Codex\KoharuBatch`, aucun argument. Un lien de dossier `D:\Codex\KoharuBatch\store` pointe vers `D:\Codex\koharu\store`, pour que les modèles se résolvent sans variable d'environnement.

Vérifié :

- Lancement par le raccourci, tous serveurs de dev arrêtés (rien n'écoute sur 3000 ni 4000) : page Projects affichée, aucune erreur `localhost`/`ERR_CONNECTION_REFUSED` ; MCP `initialize` et `tools/list` répondent sur 127.0.0.1:7878 (serveur `koharu 0.93.0`).
- Chemin principal dans l'instance installée : l'ancienne preuve GUI utilisait un build release temporaire `debug_assertions` (CDP 4000) et le projet `projects/Validation.khr` ; elle est remplacée par la preuve sur l'exe installé `d5fb6b5f…` décrite en tête (« Exe final installé »), avec le flag opt-in. L'exe `c9611a84…` est conservé en `koharu.exe.bak-20261202-120754`.
- Preuves dans `.tmp-validation/` : `installed-open.png`, `installed-translated.png`, `installed-view-0.png`, `installed-translated.khr`, `installed-final-clean.png`, journaux de build et de run.
- Aucun autre fichier de l'installation modifié : DLL, paks, locales, `koharu-batch.exe`, `uninstall.exe` et `LISEZ-MOI.txt` gardent leurs dates antérieures.

Non exercé : `Ctrl+X` au caret (saisie canvas native hors de portée de CDP sans input OS), GPU autres que CUDA, lot multi-pages.

Portage amont 0.103 (2/12/2026)
================================

Décision : reprendre de koharu-rs/koharu les correctifs de 0.93.0→0.103.1 qui servent ce fork (branche locale `port/upstream-0.103`), sans les fonctions dont les dépendances n'existent pas ici. 32 commits amont repris avec `cherry-pick -x` ; deux ont été retirés après essai, le reste est écarté ci-dessous.

Repris : rendu (calques > 4096 px, upload unique par raster, bords d'une image réduite, vignettes ×2), pipeline (cache libtorch vidé au déchargement, blocs verrouillés laissés tels quels, tone de l'édition, masques LaMa, ancres de bulle, lecture d'un JSON entouré de prose + relance, masque de lettrage), ML (padding MPS de LaMa, hull exact d'une bulle déplacée, glyphes repris par les masques, lettrage contouré mesuré par ses glyphes), LLM local (réponse coupée à la limite de tokens), runtime (reprise d'un téléchargement Hugging Face interrompu, tours CUDA/ROCm entre llama.cpp, sd.cpp et libtorch), desktop (pages PDF en parallèle, touches d'un IME laissées au champ, clé des cookies dans le keychain propre), UI (Ctrl+X au caret, calques supprimés/déplacés une fois, type bar par cadre, préférences après échec, survol sans pointeur, commandes sans réseau), agent (propriétés vides), builds debug (tables de lignes seules).

Retirés après essai :

- `5369aa1e` (demander aux fournisseurs de ne pas stocker les réponses) et `596db8cd` (nom affiché sur la page de connexion ChatGPT) : leur API n'existe qu'avec rig 0.47, le fork épingle 0.46.
- `d06891e6` est gardé, mais `json_in_text` est réécrit dans `koharu-llm` (rig 0.46 ne l'a pas) et `AssistantContent::concat_text` est remplacé par la concaténation des parties texte.

Écartés, avec raison :

- chaîne rig 0.47 (`dc74e90a`, `2870c37b`, `78c71514`, `3cf6b964`, `8d5b7cbe`, `eef34b09`, `b99856a9`) : l'API de conversation et de relance diffère en 0.46 ;
- galerie / Kindle / reader (`4d261936`, `ed745a23`, `547fc5db`, `db9de2cd`) : absents du fork ;
- format de projet 1.1/1.3 et typographie (ruby, gras/italique, vertical, styles de noyau, vietnamien) : `62d0ac25`, `962de5b7`, `e9243541`, `7955303e`, `e1011543`, `c784a404`, `83cd4d96`, `fdd04065` ;
- export PDF/JPEG/WebP (`2d882afc`, `62d4de9f`) : dépend de `koharu-extensions`/`krilla` et de l'`ExportRequest` 0.103 ;
- UI liée au store 0.103 (`78d1c38c`, `3ff8214b`, `ceafd09f`), dialogue de mise à jour (`f723e798`), veille Linux (`3210ba9d`), vitesse de téléchargement (`c7d6fb85`) et locale vi (`a2781ede`), depuis portées en 0.104–0.106.2 ;
- docs, CI, dépendances et releases : hors périmètre du fork.

Vérifié :

- `cargo check` : koharu-scene, renderer, canvas, llm, runtime, ml, pipeline, agent, desktop ; 0. Ninja manquait du PATH pour `cef-dll-sys` (CMake l'exige) ; ajouté depuis `%TEMP%` uniquement pour cette vérification.
- `cargo test -p koharu-pipeline --lib stages::translate::turn` : 3 passés, dont la réponse en bloc de code.
- `cargo clippy --lib -- -D warnings` sur les mêmes crates : 0. `--all-targets` échoue sur les exemples de `koharu-ml` qui exigent des features absentes (`koharu_llama`, `llguidance`, `encoding_rs`), avant ce portage.
- `cargo fmt --all -- --check` : 0. `tsc -p packages/koharu/tsconfig.json --noEmit` : 0.

Non exercé :

- lancement de l'application et parcours UI ; comportements GPU (CUDA/ROCm/MPS).
- aucun test de sortie modèle : les correctifs ML ne sont couverts que par compilation, et le pipeline par ses tests unitaires existants.
- branche non poussée.

Ménage code + branches (26/11/2026)
===================================

Décisions : prune du store puis suppression du legacy 60 Go, suppression des 33 branches distantes, target et bench-profile nettoyés, dist conservé, doc commitée, HANDOFF/CLAUDE/.agents conservés.

Vérifié :

- 12 locales réécrites par PowerShell (indentation 4 espaces, échappements \u003c/\u003e/\u0027) remises au format du projet par oxfmt ; contenu identique (hash JSON comparé avant/après), diff vs 059238f0^ réduit aux ajouts batch du fork.
- packages/bridge supprimé (wasm généré, plus référencé).
- Commits locaux aaf962eb (docs fork fr/ja/zh) et a268d646 (style locales), sans Co-Authored-By ; non poussés.
- Fichiers générés supprimés : node_modules/.old_modules-*, packages/koharu/.next, packages/koharu/out, tsconfig.tsbuildinfo, next-env.d.ts, crates/koharu/binaries, crates/koharu/gen, .cloud-attachments, .freebuff.
- koharu-batch prune --delete : 9 anciennes versions CUDA, 1,9 Gio.
- store/hugging-face supprimé (60 Go) : le runtime ne lit que huggingface/<kind>/<repo>/snapshots/<commit> (crates/koharu-runtime/src/huggingface.rs).
- target/ supprimé (59 Go) ; bench-profile/ déplacé vers D:\codex\koharu-data\bench-profile-2026-11-26 (307 Mo) ; dist/ conservé.
- git fetch --prune upstream (17 refs disparues), tag local merge-upstream-main supprimé, main suit désormais origin/main.
- 33 branches supprimées sur origin (17 miroirs upstream, 14 dependabot, port/upstream-0.92, qwen-image-2.1) ; origin ne garde que main. Bundle de sauvegarde de qwen-image-2.1 dans D:\codex\koharu-data\backups (97 Mo).

Non exercé :

- aucun build complet après suppression de target (aucun code Rust/TS modifié) ; prochaine compilation ~5-6 min.
- modèles du legacy absents du root courant : re-téléchargés au premier usage.
- push de main non fait (2 commits locaux).
- oxlint racine était cassé avant le ménage ; bun install non relancé.

Bundle installé déplacé hors du dépôt (25/11/2026)
=====================================================

Le bundle installé (koharu.exe, DLL CEF, paks, locales, uninstall.exe) a été déplacé de la racine du dépôt vers D:\Codex\KoharuBatch.
Les raccourcis Bureau et Menu Démarrer ont été mis à jour pour pointer vers D:\Codex\KoharuBatch\koharu.exe avec workdir D:\Codex\KoharuBatch.
La clé registry de désinstallation HCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\koharu a été mise à jour pour rester cohérente (InstallLocation, UninstallString, DisplayIcon).
.git/info/exclude a été nettoyé du bloc d'exclusion du bundle.
Le commit local 30b5d6d1 documente ce déplacement dans HANDOFF.md sans Co-Authored-By.

Vérification de clôture (raccourci bureau, 25/11/2026)
---------------------------------------------------------

Ce qui a été vérifié :

- déplacement du bundle vers D:\Codex\KoharuBatch
- mise à jour des raccourcis (Bureau et Menu Démarrer) avec relire après écriture
- lancement de l'app via le raccourci bureau (fenêtre KoharuBatch ouverte puis fermée)
- point registry cohérent avec le nouveau chemin
  Ce qui reste non exercé :
- désinstallation réelle via uninstall.exe non lancée

Résumé vérifié / non vérifié — déplacement du bundle (25/11/2026)
------------------------------------------------------------------

Vérifié :

- bundle déplacé vers D:\Codex\KoharuBatch (koharu.exe, DLL CEF, paks, locales, uninstall.exe, bootstrap.exe, bootstrapc.exe, CREDITS.html)
- raccourcis Bureau et Menu Démarrer mis à jour et relus après écriture
- lancement via raccourci bureau (fenêtre ouverte puis fermée)
- clé registry Uninstall cohérente avec le nouveau chemin
- .git/info/exclude sans le bloc bundle, git status propre
- build release reconstruit depuis la source et app lancée depuis target/release avant le déplacement
  Non vérifié dans ce tour :
- désinstallation réelle via uninstall.exe non lancée
- raccourci du menu Démarrer testé de manière symétrique au bureau
- confirmation que la prochaine distribution portable/installeur n'attend plus un runtime à la racine du dépôt

Temp — scripts temporaires sous Windows (25/11/2026)
----------------------------------------------------

Décision :

- exclude.bak conservé dans %TEMP% sans le déplacer : sauvegarde hors dépôt, non suivie, issue d'une opération précédente ; la version actuelle de .git/info/exclude est déjà sans le bloc bundle, donc la sauvegarde n'a plus de valeur opérationnelle immédiate et peut être supprimée sans impact sur le dépôt. Conservé pour l'instant car non destructif et hors du périmètre du dépôt.
- les scripts temporaires récents (%TEMP%/*.ps1, *.bat, *.cmd) ont été scannés pour des restes de commandes avant nettoyage : aucun .ps1/.bat/.cmd présent dans %TEMP% après le nettoyage ciblé déjà effectué cette session ; les fichiers .tmp et journaux Windows présents ne sont pas des scripts exécutables de cette session.
  Suppression des scripts temporaires sous Windows (%TEMP%) — 25/11/2026
- script de lecture des raccourcis (read-lnk.ps1) supprimé
- script de lancement du raccourci bureau (launch-koharu-lnk.bat) supprimé
- script d'ajout au HANDOFF.md (append-handoff.ps1) supprimé
- dossier temporaire du lancement codebuff-process-wjzy4p supprimé
- anciens répertoires temporaires codebuff-process-* de plus de 48 h supprimés (liste non exhaustive conservée dans un premier temps)
- pas de .ps1/.bat/.cmd restant dans %TEMP% après nettoyage (vérifié par recherche find)
- désormais aucun script créé dans cette session ne semble rester dans %TEMP%

Notes de la session (25/11/2026)
--------------------------------

- Ménage limité aux fichiers ignorés/non suivis jetables ; caches target/debug, target/release, .fingerprint conservés.
- Bundle déplacé vers D:\Codex\KoharuBatch (dossier choisi comme « dédié hors du dépôt »).
- bootstrap.exe, bootstrapc.exe et CREDITS.html déplacés avec le bundle car visés par les mêmes règles d'exclusion à retirer.
- Registre de désinstallation mis à jour pour rester cohérent (pas de suppression de clé).
- Aucun commit créé pendant la phase de déplacement : seul HANDOFF.md est modifié (non commité puis commité dans la foulée).
- Raccourcis mis à jour (cible/workdir/icône D:\Codex\KoharuBatch\koharu.exe) : %APPDATA%\Microsoft\Windows\Start Menu\Programs\koharu.lnk et %USERPROFILE%\Desktop\koharu.lnk — relus après écriture, corrects.
- Bloc « Application Koharu installee dans le dossier du depot » retiré de .git/info/exclude (suppression par sed, sauvegarde /tmp/exclude.bak) ; git status propre après retrait.
- Commit local créé pour HANDOFF.md avec message `Journal : bundle installé déplacé hors du dépôt (25/11)` et sans Co-Authored-By.
- Nettoyage des scripts temporaires dans %TEMP% ciblé : les fichiers .ps1/.bat/.cmd créés dans cette session, plus le dossier codebuff-process-wjzy4p.

Nettoyage effectué avant ce tour (fin de la session précédente)
--------------------------------------------------------------

- Ménage racine : suppression de ipc.exe/.pdb/.d, koharu.pdb, koharu-batch.d, koharu.d, koharu_batch.pdb, libkoharu.rlib/.d, libkoharu_desktop.rlib/.d, libcef.lib, llguidance.h, CMakeLists.txt, archive.json, _up_/, .cargo-*-lock, debug.log, launch-release.log.
- Nettoyage target/ (fichiers maxdepth 1 : logs, scripts, dumps, copies de bundles portable-test/, zip-check/, cli-check/, tmp/, restes CEF dupliqués).
- dist/ : suppression de l'ancien paquet KoharuBatch-0.93.0-fork-windows-x64-portable/ et .zip ; paquet 0.93.0 + SHA256SUMS conservés.
- Build release vérifié : cargo build --release -p koharu → exit 0, Finished release profile in 5m 23s, avec cef-dll-sys reconfiguré et recompilé depuis la source (preuve que CMakeLists.txt, libcef.lib, llguidance.h racine étaient inutiles).
- App lancée depuis target/release : fenêtre « KoharuBatch », Responding: True, 5 sous-processus CEF, log CEF's frames: shared textures on NVIDIA GeForce RTX 3070 (vulkan).
- Bundle déplacé vers D:\Codex\KoharuBatch : 19 fichiers + locales\ (220 .pak) ; racine sans aucun fichier d'app.
- Raccourcis relus après écriture : cible D:\Codex\KoharuBatch\koharu.exe, workdir D:\Codex\KoharuBatch, icône D:\Codex\KoharuBatch\koharu.exe,0 ; lus via WScript.Shell dans un script PS1 puis supprimé.
- HCKU\Software\Microsoft\Windows\CurrentVersion\Uninstall\koharu : InstallLocation="D:\Codex\KoharuBatch", UninstallString="D:\Codex\KoharuBatch\uninstall.exe", DisplayIcon="D:\Codex\KoharuBatch\koharu.exe".
- .git/info/exclude : bloc d'exclusion du bundle supprimé ; git status propre.
- App relancée depuis D:\Codex\KoharuBatch : Path confirmé par Get-Process, fenêtre « KoharuBatch » répondante, 5 processus CEF ; instance fermée ensuite (aucun koharu restant).
- HANDOFF.md : nouvelle section en tête « Bundle installé déplacé hors du dépôt (25/11) » ; puis ajout d'une sous-section « Vérification de clôture (raccourci bureau, 25/11) » listant déplacement, raccourcis, lancement par raccourci bureau, point registry, et le point non exercé : désinstallation réelle (uninstall.exe) non lancée.
- Commit local 30b5d6d1 sur port/upstream-0.92 : 1 file changed, 26 insertions, auteur/commiteur Endymion <stephane.rivoire74@gmail.com>, pas de Co-Authored-By.
- Lancement via raccourci bureau (via start "" "%USERPROFILE%\Desktop\koharu.lnk") : fenêtre « KoharuBatch » ouverte puis fermée.
- Nettoyage %TEMP% : supprimé read-lnk.ps1, launch-koharu-lnk.bat, append-handoff.ps1, et codebuff-process-wjzy4p (stdout/stderr de ce lancement). Nettoyage des répertoires temporaires codebuff-process-* de plus de 48 h.

Dernières vérifications (fin de session précédente)
----------------------------------------------------

- confirmer que la prochaine distribution portable/installeur n'attend plus un runtime à la racine du dépôt : non vérifié dans ce tour
- retester le raccourci du menu Démarrer de manière symétrique au bureau : non vérifié dans ce tour
- confirmer que le lancement via raccourci bureau est stable : vérifié pour le lancement (fenêtre ouverte puis fermée)
- valider l'uninstall réelle via uninstall.exe : non exercé (consigné comme non exercé)

État des vérifications (avant ce tour)
---------------------------------------

### Vérifié

- déplacement du bundle hors du dépôt
- mise à jour des raccourcis (Bureau et Menu Démarrer)
- lancement via raccourci bureau

### Non exercé

- désinstallation réelle via uninstall.exe
- retest du raccourci du menu Démarrer de manière symétrique
- vérification que la prochaine distribution portable/installeur n'attend plus un runtime à la racine du dépôt
