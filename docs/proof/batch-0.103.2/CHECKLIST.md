# À valider — KoharuBatch 0.103.2, lot de 20 pages

## Lancer

1. Ouvrir `D:\Codex\KoharuBatch\koharu.exe` (le paquet de `dist/KoharuBatch-0.103.2-port103-windows-x64-portable/` est installé là).
2. `Fichier` → `Batch translate folder` : le dialogue « Traduire un dossier par lot » s'ouvre.
3. `Choisir…` pour le dossier source, puis pour le dossier de sortie (le même dossier est accepté).
4. Laisser la langue sur `français` et le modèle sur `Auto`, puis cliquer `Démarrer`.

## Vérifier

- Le dialogue se ferme en **moins de 5 minutes** pour 20 pages et la sortie contient **20 PNG miroir** : mêmes sous-dossiers et noms, extension `.png` (`002 scan.jpg` → `002 scan.png`).
- Les pages sont **traduites, pas recopiées** : comparer une sortie à sa source (le texte des bulles est en français).
- En choisissant **le dossier source comme sortie**, les sources PNG donnent `…-translated.png`, les sources JPG `….png`, et **aucune source n'est modifiée**.
- Sur une carte de 8 GiB, `Auto` doit choisir `koharu/hy-mt2-7b:Q4_K_M` (`koharu-batch.exe models`).

## Preuves

- `RESULTS.md` : chiffres du run de 20 pages et protocole.
- `dialog20-ready.png` (les deux dossiers choisis, `Démarrer` actif), `dialog20-done.png` (après fermeture), `dialog20-sample-006.png` (page traduite).
- `dialog20/timing-different.json` (71,67 s), `dialog20/timing-same-folder.json` (72,07 s), `dialog20/models.txt`, `dialog20/auto-announcement.txt`, `dialog20/mirror-check.txt`, `dialog20/outputs-different.sha256`.
- `dialog20/out-different/` : les 20 sorties du run chronométré (dossier local, non versionné).

## Connu

- Les pages d'entrée sont synthétiques (aucune planche réelle) ; le texte hors bulles (décor, titres de case) n'est ni reconnu ni nettoyé.
- Le run n'est pas à froid : le modèle était déjà dans le store, mais chaque lot recharge le modèle (~9 s).
- Une seule machine (RTX 3070 8 GiB, CUDA, Windows) ; les cartes plus petites et les autres backends ne sont pas couverts.
