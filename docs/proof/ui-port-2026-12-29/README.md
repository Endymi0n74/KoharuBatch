# KoharuBatch — preuves UI du portage amont du 29/12/2026

## Méthode

- Frontend : `bun run --filter @koharu/app build` (export statique dans `packages/koharu/out`), servi sur `http://127.0.0.1:3000` par `python -m http.server`.
- App : `cargo build --release -p koharu` (sans la feature Tauri `custom-protocol`, l’exe charge l’URL de dev `http://localhost:3000`) ; exe, ressources CEF (liens durs depuis `D:\Codex\KoharuBatch`) et `libcef.dll` placés dans un dossier jetable sous `.tmp-validation/run/`, supprimé après la vérification. `KOHARU_STORE` pointait vers `.tmp-validation/ui-store`, supprimé aussi ; `KOHARU_REMOTE_DEBUGGING_PORT=9335`.
- Pilotage CDP avec de vrais événements souris/clavier (`Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`) sur le webview. Clavier français (réglages locaux existants).
- Projet de test `ui-port-20261229` : trois pages importées par IPC (`p01.png`, `p09.jpg`, `p19.png`), puis trois calques raster créés par IPC (`add_layer`) sur chaque page, et trois de plus sur la Page 1 au second passage (d’où les 6 lignes de la Page 1 sur `03-layers-context-menu.png`). Le projet vit sous le dossier d’exécution jetable et a été supprimé avec lui ; l’app et le serveur de test sont arrêtés.

## Captures

- `01-start.png` : écran Projets au démarrage (aucun projet dans le store temporaire) — la fenêtre s’affiche après le premier rendu et l’écran de préparation laisse place à l’interface (`de38f893`).
- `02-pages-context-menu.png` : deux pages sélectionnées (Page 1 + Maj-clic Page 2, « Sélection : 2 ») ; clic droit sur la Page 2 : Détecter, Reconnaître, Retoucher, Traduire, Supprimer (`c2fdec09`).
- `03-layers-context-menu.png` : Page 1 affichée, deux lignes de calques sélectionnées (clic puis Ctrl-clic, deux lignes surlignées) ; clic droit : Masquer, Verrouiller, Supprimer.
- `04-pages-delete-dialog.png` : « Supprimer » du menu des pages avec deux pages sélectionnées ouvre « Supprimer les pages sélectionnées ? Cette action supprime les 2 pages sélectionnées et leurs calques. Vous pouvez l’annuler. » (Annuler / Supprimer).

## Limites

- Les captures viennent du webview via CDP ; le canvas natif n’y figure pas (zone de page blanche). Les calques du projet de test sont vides (créés par IPC) : les captures valident les menus, la sélection multiple et la boîte de suppression, pas le rendu des pixels.
- L’affichage de la fenêtre après le premier rendu et l’écran de préparation transitoire ne sont pas visibles dans une capture du webview ; `01-start.png` montre seulement l’interface prête.
- Aucun test des entrées « Afficher »/« Déverrouiller » propre à la sélection multiple : les calques de test sont tous visibles et déverrouillés.

## Effet hors projet (pilote NVIDIA)

- Le lancement de l’exe de test a exécuté le nouveau `screen::gsync()` : le pilote NVIDIA a créé son profil « KoharuBatch » (G-SYNC forcé hors service pour `koharu.exe`, quel que soit le dossier) et modifié sa base `C:\ProgramData\NVIDIA Corporation\Drs` (`nvdrsdb0.bin`/`nvdrssel.bin`, 21:21). Ce profil a été retiré le 29/12/2026 à 21:55 (`Profiles::delete` + `save`, base du pilote mise à jour) ; après rechargement, vérification `named(KoharuBatch)=None` et `find(koharu.exe)=None`.
