# Preuve GUI installée 0.103.1

Emplacement dans le dépôt : `docs/proof/ui-0.103.1/`.

Binaire installé : `D:\Codex\KoharuBatch\koharu.exe`, SHA-256
`19c5b8e754dca22be9ef8be72231d977412014b51459c4e2f1e61c1b9ec8f7de`.
Sidecar : `D:\Codex\KoharuBatch\koharu-batch.exe`, SHA-256
`acffc08f28d524f7420cdcb1e759eea9f3c855ebe20525d78e170b0ff71a8a2c`.
Les deux répondent `0.103.1` (MCP `koharu 0.103.1`, `koharu-batch --version`).

Parcours : application installée lancée sans variable, dialogue
`Batch translate a folder`, sélecteur Windows `Sélectionner un dossier` pour
la source puis pour la sortie. Le dossier `v103` a été sélectionné dans la vue
native (UI Automation) et validé par le bouton natif `Sélectionner un dossier`.
Les deux champs affichent `C:\Users\endymion\Documents\v103` et `Start` est
actif. `Start` a été cliqué dans l’interface ; le processus batch a tourné puis
le projet s’est ouvert avec `3 / 3`.

Le chemin du dossier de test a été nettoyé après copie des preuves.
`page_test.png` a conservé son SHA-256
`d9c04796d9d41fbce9549d5a6a57adbc9fd52ad93577d4ee0eb8b8a29589c83d`.

## Sorties

- `image1.png` : 1200 × 1700, SHA-256
  `0df5b1a547cd2d25c59bc0e4d17d16cf306d95cd91830e696e4069a16cd986a9`.
- `project.khr` : SHA-256
  `0d281cbe2bcfe4d59d267261c03d0cf93b22750a7e8f95a3b4390123835fc420`.
- `report.json` / `report.txt` : **3 blocs traduits, 0 non traduit**.
  - 今日はいい天気ですね。 → Il fait beau aujourd’hui, n’est-ce pas ?
  - こんにちは! → Bonjour !
  - 翌朝、街は静かだった。 → Le lendemain matin, la ville était calme.

## Harnais

Les scripts sont dans `docs/proof/ui-0.103.1/harness/`. Chacun résout
`$ProofRoot = Split-Path -Parent $PSScriptRoot` et vérifie la présence de
`PROOF.md` dans ce dossier. Les captures sans chemin absolu sont écrites sous
`$ProofRoot` ; aucun chemin ne dépend du répertoire courant ni de l’ancien
emplacement.

## Captures

- `dialog-both-folders.png` : deux champs `...\v103` identiques, `Start` actif.
- `native-dialog.png` : dialogue Windows natif avec `v103` sélectionné.
- `source-selected.png` : champ source rempli après validation native.
- `translated-window.png` : projet traduit `3 / 3`, page 1200 × 1700 visible.

## Cause du blocage précédent

Remplir le contrôle `Edit` 1152 (`Dossier :`) par `SetWindowText`/messages ne
validait pas la navigation du dialogue Windows : le bouton natif rendait le
dossier courant `Documents`. `SendInput` n’a pas atteint le champ, faute de
focus réel. La méthode fiable a été de sélectionner l’élément `v103` dans la
vue native du dialogue (UI Automation), puis d’actionner le bouton natif
`Sélectionner un dossier`. Aucun code de l’application n’a été modifié.
