# Benchmark OCR réel — Hayai OCR vs PaddleOCR-VL 1.8 Manga (29/12/2026)

Machine : Windows, NVIDIA GeForce RTX 3070 (8 192 Mio), build release courant du fork
(`koharu-batch` et harnais compilés le 29/12). Bibliothèque : `Ichi The Witch Scan VF`
(`C:\Users\endymion\Downloads\Downloads.zip`, 110 CBZ, non modifié).

## Pages réelles utilisées (6)

| # | Fichier source | Contenu |
|---|---|---|
| 1 | `ch1/000.webp` | Couverture japonaise Weekly Shonen Jump : texte japonais dense + furigana (`魔男のイチ`, lignes « centre couleur ») |
| 2 | `ch1/001.webp` | Page de crédits / titre : français + anglais (`MADAN NO ICHI`, `BLUE SOLO`, `UNNAMED ERA`, `CREDITS`, URL) |
| 3 | `ch1/006.webp` | Dialogue courant français + onomatopées japonaises (`ザ`, `ワハハハハ`, `ガラララ…`) |
| 4 | `ch1/017.webp` | Narration en petits encadrés (petits textes français) |
| 5 | `ch1/044.webp` | Page d'action : dialogues courts + grandes onomatopées japonaises (`オオ…`, `オキラ`) |
| 6 | `ch2/010.webp` | Dialogue courant + petits SFX (`ピコーン`, `WIGL`) |

Limites de la bibliothèque : c'est un scan **VF français** ; il n'y a ni page de dialogue
japonais courant ni page de dialogue anglais complète. Le japonais réel se limite à la
couverture, aux onomatopées/SFX et au titre ; l'anglais disponible est la page de crédits/titre.
Les deux OCR ne déclarent pas le français dans leurs langues officielles, mais les deux le lisent.

## Protocole

- Même pipeline réel Koharu (`Pipeline`), mêmes 6 pages, même détecteur
  (`koharu-layout-highres`), même inpaint (`lama`), même traducteur aval
  (`koharu/hy-mt3-1.8b:Q4_K_M`, cible `fr-FR`, température 0), même ordre de pages.
- Deux passes par moteur :
  - **OCR seul** (`detect,recognize`) : texte reconnu par bloc et durée OCR pure ;
  - **pipeline complet à chaud** (`detect,recognize,inpaint,translate`) : durée par page
    et pic mémoire d'usage réel avec la traduction en aval. Les poids étaient déjà en cache
    (le run Hayai à froid, qui inclut le téléchargement du traducteur, est exclu des durées).
- Traducteur 1,8 B choisi pour les deux moteurs plutôt que le 7 B `auto` : sur cette RTX 3070
  8 Go avec les autres applications qui occupent 1,4–1,8 Gio, le 1,8 B garde une marge VRAM
  mesurée (pic total ≤ 7 797 Mio avec PaddleOCR-VL). Le traducteur 7 B n'a pas été mesuré avec
  PaddleOCR-VL ; le comportement du couple Paddle + 7 B sur cette carte n'est pas conclu.
  Le même traducteur 1,8 B est utilisé pour les deux, donc la comparaison des OCR reste juste.
- Mesure mémoire : RAM = pic `WorkingSet64` (et `PrivateMemorySize64`) échantillonné toutes
  ~120 ms ; VRAM = max `nvidia-smi memory.used` pendant le run (delta = max − base avant run).
- Justesse : transcriptions de référence des blocs détectés (53 blocs textuels ; le bloc 1
  de la page 2, filigrane/icône non textuel, est compté dans les blocs détectés mais exclu
  de la justesse). CER contenu = distance d'édition / caractères de référence sur les
  caractères alphanumériques (casse, espaces et ponctuation ignorées ; accents, chiffres et
  kana/kanji conservés). « Exact » = contenu normalisé identique. CER avec espaces =
  même calcul en conservant les espaces entre mots (casse/ponctuation ignorées).
- Le harnais temporaire utilisait `temperature: 0.0` pour rendre la traduction aval déterministe.

## Résultats — texte reconnu et justesse (OCR seul)

| Page | Blocs | Hayai reconnus | Hayai chars | Hayai CER | Paddle reconnus | Paddle chars | Paddle CER |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 couverture JP/furigana | 6 | 6/6 | 116 | 3,1 % | 6/6 | 75 | 38,8 % |
| 2 crédits FR/EN | 5 | 5/5 | 180 | 7,6 % | 4/5 | 187 | 3,2 % |
| 3 dialogue + SFX | 15 | 15/15 | 406 | 2,8 % | 15/15 | 429 | 2,2 % |
| 4 petits textes | 10 | 10/10 | 308 | 2,5 % | 10/10 | 308 | 0,8 % |
| 5 action/onomatopées | 9 | 9/9 | 127 | 5,6 % | 9/9 | 130 | 5,6 % |
| 6 dialogue + petits SFX | 9 | 9/9 | 310 | 5,9 % | 9/9 | 324 | 1,2 % |
| **Total** | **54** | **54/54 (100 %)** | **1 447** | **4,32 %** | **53/54 (98,1 %)** | **1 453** | **5,18 %** |

- Blocs utiles : sur les 53 blocs textuels, les deux OCR remplissent **53/53** blocs. Le
  54e bloc (page 2) est non textuel (filigrane/icône) : Hayai rend `...`, Paddle laisse vide ;
  il est exclu de la justesse et ne compte pas comme un avantage de couverture.
- Blocs exacts (contenu normalisé identique) : **Hayai 31/53 (58,5 %)**,
  **Paddle 36/53 (67,9 %)**.
- Précision contenu (1 − CER) : **Hayai 95,68 %**, **Paddle 94,82 %**.
- CER avec espaces (mise en forme des mots) : **Hayai 6,81 %**, **Paddle 5,13 %**.
- Sur les pages 2 à 6 (hors couverture japonaise dense), CER contenu :
  Hayai 4,43 % (47/1 060) contre Paddle 2,08 % (22/1 060). Paddle est meilleur sur le
  français : accents, espaces, casse, majuscules et 36 blocs exacts contre 31.
  Hayai concatène souvent les mots (`AVECGA, ONVAPOUVOIR TRANQUILE-MENT...`,
  `SAM'AJUSTEPRISSIXHEURES!`) et perd des accents, mais garde les bonnes lettres.
- Sur la couverture japonaise dense, Hayai est très supérieur : il lit les trois lignes
  promotionnelles complètes (116 caractères, CER 3,1 %) ; Paddle n'en garde que des
  fragments (75 caractères, CER 38,8 %, perte de `センターカラー!!` et de contenus entre
  crochets). Les SFX japonais des pages 3, 5 et 6 sont lus de façon équivalente
  (`ザ`, `ワハハハハ`, `ガラララ…`, `オオ…`, `オキラ`, `ピコーン`).
- Exemples de texte Hayai : `AVECGA, ONVAPOUVOIR TRANQUILE-MENTGRAVIR LAMONTAGNE!`,
  `SAM'AJUSTEPRISSIXHEURES!`, `MAIS... I L EST PASSÉ Ó...?`,
  `QU'LLE POUVAIT TRIS BIEN...`.
- Exemples de texte Paddle : `AVEC GA, ON VA POLUVOIR TRANQUILLE- MENT GRAVIR LA MONTAGNE!`,
  `GA M'A JUSTE PRIS SIX HEURES!`, `MAIS... IL EST PASSÉ Où...?`, `QU'ELLE POUVAIT TRÈS BEN...`,
  `000H?` (au lieu de `OOOH ?`), `OLUAH ! C'EST RESSOR TI !!`.
- Le texte intégral reconnu bloc par bloc est dans `ocr_hayai.json` et `ocr_paddle.json`.
  Le champ `translator` de ces deux JSON est la valeur de config du harnais (le traducteur
  n'a pas tourné en OCR seul) ; provenance dans `manifest.json`.

## Résultats — durée par page et pics mémoire

| Mesure | Hayai OCR | PaddleOCR-VL |
|---|---:|---:|
| OCR seul : total 6 pages | 7,213 s | 9,547 s |
| OCR seul : moyenne par page (total/6) | **1,20 s** | **1,59 s** |
| OCR seul : durée étage `recognize` par page (min–max, moyenne) | 0,30–0,86 s (0,63 s) | 1,08–4,67 s (2,62 s) |
| Pipeline complet : total 6 pages | 18,184 s | 30,079 s |
| Pipeline complet : moyenne par page (total/6) | **3,03 s** | **5,01 s** |
| Pipeline complet : échecs | 0 | 0 |
| Pic RAM WorkingSet (OCR seul / pipeline complet) | 2 217 / **3 359 Mio** | 2 633 / **5 091 Mio** |
| Pic mémoire privée (OCR seul / pipeline complet) | 4 147 / **8 153 Mio** | 5 962 / **10 133 Mio** |
| Pic VRAM delta (OCR seul / pipeline complet) | **2 118 / 5 710 Mio** | **3 513 / 6 014 Mio** |
| Pic VRAM total carte (OCR seul / pipeline complet) | **3 549 / 7 090 Mio** | **4 927 / 7 797 Mio** |

- La carte fait 8 192 Mio ; la base des autres applications était 1,4–1,8 Gio.
  PaddleOCR-VL pic à 7 797 Mio en pipeline complet, soit ~0,4 Gio libres seulement,
  contre 7 090 Mio pour Hayai (~1,1 Gio libres).
- Durées `recognize` OCR seul (par page, Hayai / Paddle) : p1 0,38 / 2,29 s,
  p2 0,86 / 2,70 s, p3 0,77 / 4,67 s, p4 0,77 / 2,65 s, p5 0,30 / 2,34 s,
  p6 0,70 / 1,08 s.
- Dans le pipeline complet à chaud, la durée `recognize` de Paddle monte (2,1 à 13,5 s/page)
  car la charge GPU est partagée avec la traduction ; le total reste 30,1 s contre 18,2 s.
- Réserve : lors du run pipeline Hayai à chaud, le détecteur a produit 8 blocs au lieu
  de 9 sur la page 5 (bloc `オキラ` manquant) ; le run OCR seul et le run à froid Hayai en
  avaient 9, comme Paddle. Cela peut indiquer une variabilité du détecteur sous charge GPU.
  La justesse utilise les runs OCR seul, où les 54 blocs sont identiques pour les deux moteurs.

## Verdict

**Hayai OCR reste le moteur par défaut pour notre usage.**

1. Précision de contenu globale légèrement supérieure : 95,68 % contre 94,82 %, grâce
   surtout au texte japonais dense de la couverture (CER 3,1 % contre 38,8 % ; 116 contre
   75 caractères). Sur les 53 blocs textuels utiles, les deux remplissent 53/53 blocs ;
   Paddle obtient plus de blocs exacts (36/53 contre 31/53) et une meilleure mise en forme.
2. Plus rapide : **1,32×** en OCR seul (7,213 contre 9,547 s), **1,65×** en pipeline complet
   (18,184 contre 30,079 s), jusqu'à **4,2×** sur l'étage `recognize` (0,63 contre
   2,62 s/page en moyenne ; 1,20 contre 1,59 s/page au total OCR seul et 3,03 contre
   5,01 s/page en pipeline complet).
3. Plus léger : en OCR seul, 2 118 contre 3 513 Mio de VRAM delta (−1,4 Go) et 2 217 contre
   2 633 Mio de RAM ; en pipeline complet, 3 359 contre 5 091 Mio de RAM (privée 8 153 contre
   10 133 Mio), 7 090 contre 7 797 Mio de VRAM totale (delta 5 710 contre 6 014 Mio).
   Sur une RTX 3070 8 Go, PaddleOCR-VL pic à 7 797 Mio (~0,4 Gio libres) contre 7 090 Mio
   pour Hayai (~1,1 Gio libres) ; le couple avec le traducteur 7 B auto n'a pas été mesuré.
4. PaddleOCR-VL garde un avantage réel sur le français/les crédits : accentuation, espaces,
   casse, 36 blocs exacts contre 31, CER avec espaces 5,13 % contre 6,81 %, meilleur sur les
   pages 2, 3, 4 et 6. Il reste sélectionnable dans Réglages et en CLI (`--ocr paddle-ocr-vl`)
   pour les pages où la propreté typographique du français importe plus que vitesse/mémoire.

Ce verdict porte sur les 6 pages réelles disponibles (bibliothèque VF + couverture japonaise
et SFX) ; il n'a pas pu être mesuré sur des bulles de dialogue japonais courant, absentes de
la bibliothèque.

## Défauts appliqués

Hayai était déjà le défaut, confirmé inchangé :
- Rust : `Recognizer` `#[default] HayaiOcr` (`crates/koharu-pipeline/src/stages/recognize/model.rs`) ;
- CLI : `--ocr` `default_value = "hayai-ocr"` (`crates/koharu-batch/src/cli.rs:55`), smoke test
  CLI sans `--ocr` : chargement `model=Hayai OCR`, `outcome="done"`, code 0 ;
- UI : `value.recognizer?.model ?? 'hayai-ocr'` (`PipelinePreferences.tsx:91`),
  `recognizers` = `hayai-ocr` et `paddle-ocr-vl` (`packages/koharu/lib/models.ts`).
- Interface non relancée (lancer l'exe modifie le profil NVIDIA sous `C:\ProgramData`,
  interdit sans accord) ; le code UI et le type IPC ont été relus.

## Poids résiduels des moteurs supprimés

- `D:\Codex\koharu\store` (symlink `D:\Codex\KoharuBatch\store`) ne contient que des dépôts
  du catalogue actuel : Hayai OCR, PaddleOCR-VL 1.8 Manga (téléchargé pour ce benchmark),
  Koharu Layout HighRes, LaMa, traducteurs et modèles génératifs conservés.
- Aucun dossier/fichier `baberu`, `manga-ocr`, `manga_ocr`, `dinov2`, `genshiai`, `muscgab`
  dans le store, `D:\Codex\koharu-data`, `C:\Users\endymion\AppData\Local\Koharu`,
  `C:\Users\endymion\AppData\Roaming\Koharu`, `D:\Codex\KoharuBatch`.
- `koharu-batch prune` (binaire release courant) : « the store keeps nothing it could drop ».
- Pas de cache Hugging Face sous `C:\Users\endymion\.cache` (vide, seulement `opencode`),
  ni `AppData/Local/huggingface`, `AppData/Local/torch`, `AppData/Roaming/huggingface`.
- Fichiers de poids > 10 Mo trouvés sous `C:\Users\endymion` : uniquement des modèles
  d'autres applications (rembg, whisper, cache NVIDIA GLCache, jeu Far Cry), aucun moteur OCR
  supprimé. **Rien à supprimer** ; les deux moteurs conservés et leurs poids sont intacts.
