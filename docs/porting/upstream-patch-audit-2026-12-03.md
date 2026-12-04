# Audit de frontière par patches — 3/12/2026
Vérification du 3/12/2026 (date locale de l’hôte) : avant le fetch, `upstream/main` était `3187dfdb` ; après `git fetch upstream --prune --force`, local et `git ls-remote upstream refs/heads/main` donnent `3187dfdb`, sans réécriture observée. `git rev-list --count 3187dfdb..upstream/main` = **0**, aucun commit postérieur. Le port reste `b3ecd784` et la frontière `3187dfdb`. Les dates `4/12/2026` des sections historiques sont celles des commits amont (auteur +0900).
## Constat
`upstream/main` et `git ls-remote upstream refs/heads/main` donnent tous deux `3187dfdbbba76feb2818b7b1f82a436f84d40b31`. Le fork et l’amont n’ont **aucun ancêtre commun** : `git merge-base HEAD upstream/main` ne rend rien. Au commit de port `b3ecd784`, `git rev-list --left-right --count b3ecd784...upstream/main` = `2931 3004` mesure la divergence de deux histoires réécrites, pas 3004 commits manquants.
```text
$ git merge-base HEAD upstream/main
(aucune sortie)
$ git rev-list --left-right --count b3ecd784...upstream/main
2931    3004
$ git cherry HEAD upstream/main | cut -c1 | sort | uniq -c
   2793 -
    203 +
```
`git cherry` compare les **patch-id** : 2793 commits amont ont un patch équivalent dans HEAD ; 203 n’en ont pas d’identique. Un `+` n’est pas synonyme de manque : un cherry-pick résolu change le patch-id. Le port `48d3a452` → `b3ecd784` est ainsi dans les 203 (`393114ad…` contre `66d3fba6…`), tout en portant son trailer `(cherry picked from commit 48d3a452…)`.
## Frontière : dernier commit porté
Le port fonctionnel le plus récent est `48d3a452` (`b3ecd784`, trailer). `git log --oneline dd544a5e..upstream/main` rend exactement sept commits :
```text
3187dfdb chore(main): release 0.107.1 (#1714)
48d3a452 fix: switch between reading and editing, open, and close a project without black flashes, a squeezed or late spread, or a stale zoom
e8c4b538 chore(deps-dev): bump oxlint from 1.95.0 to 1.96.0 (#1711)
aa8b90ea chore(deps-dev): bump mint from 4.3.97 to 4.3.101 (#1710)
5a6d7119 chore(deps): bump windows from 0.62.2 to 0.101.0 (#1712)
e1e4517a chore(deps): bump lucide-react from 1.79.0 to 1.84.0 (#1709)
094b2e6b chore(main): release 0.107.0 (#1713)
```
| Commit | Sort | Raison |
|---|---|---|
| `3187dfdb` | écarté | release 0.107.1 : version, `Cargo.lock`, `CHANGELOG.md` et manifeste release-please, aucun code produit ; le fork garde 0.103.2 et son packaging. |
| `48d3a452` | porté → `b3ecd784` (trailer) | ouverture/fermeture et changement de page sans flash noir, sans spread écrasé ou tardif, et zoom non périmé. Les hunks propres au lecteur sont omis : `Reader.tsx` et le mode `facing`/`alone` n’existent pas dans le fork. Le port adapté garde `Lockstep`, `Pacer`, le viewport nullable et la caméra nullable. |
| `e8c4b538` | écarté | oxlint 1.95 → 1.96, sans contenu fonctionnel. |
| `aa8b90ea` | écarté | mint 4.3.97 → 4.3.101, sans contenu fonctionnel. |
| `5a6d7119` | écarté | windows 0.62.2 → 0.101.0, sans code amont associé ; saut majeur hors périmètre, comme les autres montées. |
| `e1e4517a` | écarté | lucide-react 1.79 → 1.84, sans contenu fonctionnel. |
| `094b2e6b` | écarté | release 0.107.0 : version, `Cargo.lock`, manifeste release-please et changelog, aucun code produit. |

Les conflits du port `48d3a452` ont été résolus en conservant l’architecture du fork : `Reader.tsx` supprimé, `show_alone`/`Canvas::face` et le paramètre `facing` non introduits, `pages::show` garde `Screen::showing` pour tenir la frame pendant le changement de page, `Canvas::placement` et la caméra du store deviennent optionnels, et `protocol.ts` est régénéré par `cargo run -p koharu-desktop --bin ipc`. Ces adaptations sont aussi dans `HANDOFF.md`, section « Frontière amont — vérifiée le 3/12/2026 ». Aucun commit fonctionnel postérieur à `48d3a452` n’est sans disposition.
## Les 196 `+` antérieurs ou égaux à la frontière
Le tableau ci-dessous donne un sort à **chacun** des 196 `+` antérieurs ou égaux à la frontière `dd544a5e`. Les 7 postérieurs ci-dessus complètent les 203.
| Sort | Nombre |
|---|---:|
| PORTÉ | 21 |
| HORS CODE | 121 |
| ÉCARTÉ DOC. | 34 |
| ÉCARTÉ PRÉ-BASE | 20 |
| **Total** | **196** |

Les 8 ports à sujet identique sont ceux du cycle 0.104–0.106.2 : `6f6ced3c`, `c7d6fb85`, `cec7c766`, `ed4335db`, `8671154a`, `dae94eb9`, `b0214ae8`, `cdf601e8` (mapping dans la section « Portage amont 0.104–0.106.2 »). Les 13 trailers sont la preuve directe du port.
| # | Commit | Classe | Sort | Sujet / preuve |
|---:|---|---|---|---|
| 1 | `1cc47386c7` | FEAT | écarté — pré-0.103.1 : galerie/reader absents du fork ; aucune surface pour ce commit | feat: read manga sites in a gallery, with a two-page reader |
| 2 | `fcad5682a1` | TEST | écarté — docs/CI/test/chore sans code | test(ui): answer getReading in the fake desktop |
| 3 | `147bed4136` | RELEASE | écarté — release sans code | chore(main): release 0.93.0 |
| 4 | `db9de2cdde` | DOCS | écarté — docs/CI/test/chore sans code | docs: add gallery and reader guides |
| 5 | `4d26193615` | REFACTOR | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | refactor(gallery): keep the shelf and chapter readings in the interface |
| 6 | `78d1c38c74` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(ui): keep the tool, brush, processing choices, and start tab between runs |
| 7 | `ce51f553bd` | RELEASE | écarté — release sans code | chore(main): release 0.94.0 (#1483) |
| 8 | `b4e87c006e` | CHORE | écarté — docs/CI/test/chore sans code | chore: remove standalone Kindle script |
| 9 | `1a7906b2d8` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump oxfmt from 0.78.0 to 0.79.0 (#1505) |
| 10 | `c075913ad3` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump recharts from 3.10.1 to 3.11.0 (#1504) |
| 11 | `1f0026cdf7` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @types/bun from 1.4.4 to 1.4.5 (#1508) |
| 12 | `d5877f8e6b` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump x11rb from 0.13.2 to 0.14.0 (#1510) |
| 13 | `ffe2b5c103` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump bytes from 1.12.1 to 1.12.2 (#1512) |
| 14 | `f26a2ca7f9` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rars from 0.12.4 to 0.13.0 (#1509) |
| 15 | `9148e008e2` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @testing-library/user-event from 14.6.12 to 14.6.13 (#1507) |
| 16 | `df6a9b3d49` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @vitest/ui from 5.1.0 to 5.1.1 (#1506) |
| 17 | `20657c7af0` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump fast_image_resize from 6.1.0 to 6.2.0 (#1513) |
| 18 | `25ccf33c16` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump harfrust from 0.16.0 to 0.16.1 (#1511) |
| 19 | `ed745a238c` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(gallery): keep a long chapter's project name within Linux's 255-byte file names, cutting the series first (fixes #1516) |
| 20 | `b17d0657b5` | CHORE | écarté — docs/CI/test/chore sans code | chore: update sponsors (#1312) |
| 21 | `6c51328e70` | FIX | écarté — pré-0.103.1 : PageRail local ; le rafraîchissement des vignettes de ce commit n’est pas rejoué | fix(ui): refresh the thumbnail of each page a change names, not the shown page's (#1496) |
| 22 | `e58b9c6387` | FIX | porté → `0c3e4d78d5aafb651b830e9097e95e62134a7f5d` (trailer) | fix(scene): count a block as translated only when its translation has visible text (#1500) |
| 23 | `3dbef8ce31` | FIX | porté → `ef09d304143f0673fd1c63f1cf749806be8a35bc` (trailer) | fix(pipeline): leave a locked text block as it is on a rerun, so no stage fails its page (#1503) |
| 24 | `294e319bf1` | FIX | écarté — pré-0.103.1 : placement local (stages/translate/placement) ; le placement de ce commit n’est pas rejoué | fix(scene): start a block's first translation in its source's place, whichever panel adds it (#1494) |
| 25 | `a089cfc646` | RELEASE | écarté — release sans code | chore(main): release 0.94.1 (#1490) |
| 26 | `3c2ea40ac7` | FEAT | écarté — pré-0.103.1 : StoryPanel local existe ; l’extension Remove stroke de #1517 n’est pas rejouée | feat(canvas): put a Remove stroke on the selected raster or clean-up, or on one new raster that stays selected for the next (part of #1517) |
| 27 | `2d882afcf5` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(desktop): export to PDF, and export only the selected pages |
| 28 | `23fe4901ec` | FEAT | écarté — pré-0.103.1 : StoryPanel local existe ; l’extension draw-text-block/Story de #1517 n’est pas rejouée | feat(canvas): draw a text block over text detection missed, and read or clean up one block from Story (part of #1517) |
| 29 | `387b954bbc` | FEAT | écarté — pré-0.103.1 : Show Original absent (pas de setOriginal, cf. dd544a5e) | feat(canvas): show a page's scan alone with Show Original, changing nothing in the project (part of #1517) |
| 30 | `dc74e90a6a` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(llm): update rig to 0.47, whose catalog has Claude Fable 5.2, GPT-6.2 and Gemini 4, and compact conversations its way, during an agent's run too |
| 31 | `2870c37be7` | FIX | écarté — pré-0.103.1 : rig 0.46 ; la chaîne 0.47 est écartée (HANDOFF) | fix(llm): wait as long as a reply or its rate-limit headers ask, up to two minutes, send a request again whose connection was lost, and never one whose quota is spent |
| 32 | `d06891e68c` | FIX | porté → `2328f7d1edd0c27662b97656bb7e741feb6de60a` (trailer) | fix(llm,pipeline): read a translation in a code fence or prose, and ask once more for one that doesn't fit its page |
| 33 | `5369aa1e76` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(llm): ask OpenAI and xAI not to store replies |
| 34 | `596db8cdd3` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(llm): name Koharu on ChatGPT's sign-in page |
| 35 | `3ff8214bde` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(ui): switch between Layers and Story with F7, each scrolled to what's selected, saving a field's edit as it goes (part of #1517) |
| 36 | `6d61cb8195` | FEAT | écarté — pré-0.103.1 : view_page local ; le mode scan seul de ce commit n’est pas rejoué | feat(agent): let view_page show a page's scan alone, and a region of it enlarged (part of #1517) |
| 37 | `d4d4490d9b` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @tanstack/react-query from 5.108.0 to 5.108.2 (#1519) |
| 38 | `f7a8718aac` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump lucide-react from 1.73.0 to 1.77.0 (#1520) |
| 39 | `ceafd09fd4` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(ui): keep the agent's conversation and the message being written through Settings and Read, until the project closes |
| 40 | `f2f01e4321` | CI | écarté — docs/CI/test/chore sans code | ci: cancel the earlier Build, Lint and Test runs of a branch or pull request when a newer one starts |
| 41 | `d40ea2385c` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump react-resizable-panels from 4.23.0 to 4.24.1 (#1523) |
| 42 | `dc336099d7` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump i18next from 27.1.1 to 27.2.3 (#1522) |
| 43 | `8723110926` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @testing-library/jest-dom from 7.0.1 to 8.0.0 (#1521) |
| 44 | `614c90a766` | RELEASE | écarté — release sans code | chore(main): release 0.95.0 (#1518) |
| 45 | `544090168f` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump toml_edit from 0.25.19+spec-1.1.0 to 0.25.20+spec-1.1.0 (#1525) |
| 46 | `cc423aad73` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump url from 2.5.8 to 2.5.9 (#1524) |
| 47 | `31c80900ae` | DOCS | écarté — docs/CI/test/chore sans code | docs: say where the log file is in troubleshooting, and keep RUST_LOG for more detailed logs |
| 48 | `204f60cf21` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump toml from 1.2.1+spec-1.1.0 to 1.2.2+spec-1.1.0 (#1526) |
| 49 | `547fc5dba0` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(gallery): show a signed-in Kindle account without its name, as Amazon's store page it was read from can be a robot check instead |
| 50 | `c0cf536981` | RELEASE | écarté — release sans code | chore(main): release 0.95.1 (#1531) |
| 51 | `93050f69e8` | PERF | porté → `85aa4b973eef07b76e2007e5b313585ec7a234b2` (trailer) | perf(renderer): upload an image once for all of a raster's pieces, and read each piece straight into place |
| 52 | `81ee36aa89` | RELEASE | écarté — release sans code | chore(main): release 0.95.2 (#1533) |
| 53 | `432fbb981a` | FIX | porté → `32e0fe707317309bea99bb9094af1cba6d45e2c7` (trailer) | fix(agent): send an empty properties object for tools without arguments, which LM Studio refuses a request without |
| 54 | `5bdbc0f33b` | RELEASE | écarté — release sans code | chore(main): release 0.95.3 (#1536) |
| 55 | `83af5a28b8` | FIX | porté → `51e39ba13a13d807ee58668605a0584c2ad193d9` (trailer) | fix(runtime): run llama.cpp and stable-diffusion.cpp in turns on CUDA, and libtorch too on ROCm, where one spoiled the other's graph capture and ggml aborted the app |
| 56 | `420c2c378d` | RELEASE | écarté — release sans code | chore(main): release 0.95.4 (#1537) |
| 57 | `3210ba9d56` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(desktop): let an idle app rest on Linux, where a GLib source CEF's pump leaves behind kept the main thread at a whole CPU core |
| 58 | `6140809dc7` | FEAT | écarté — pré-0.103.1 : pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué | feat(pipeline): bring a translation smaller than its page's up to it, by its balloon's margin or a wider frame outside one, outline text outside balloons, and hyphenate a long word where that keeps it a good deal larger (for #465) |
| 59 | `4b55dffaf9` | FIX | écarté — pré-0.103.1 : agent local (koharu-agent) ; le schéma/contexte de ce commit n’est pas rejoué | fix(agent): keep a local model's first request inside its context, with a layer's schema naming each type once, a project outline and get_page without what get_layer has, and Gemma's sliding window kept at its own length, where it was cached as long as the whole context |
| 60 | `ec73a05896` | FIX | écarté — pré-0.103.1 : pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué | fix(pipeline): widen a small sound effect's frame to its source's size, and try every margin and frame in whole words before hyphenating (for #465) |
| 61 | `50bbb5a277` | FIX | écarté — pré-0.103.1 : pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué | fix(pipeline): letter a page at what its texts' rooms hold, even past its sources' size, which kept small text smaller (for #465) |
| 62 | `51284c66d7` | RELEASE | écarté — release sans code | chore(main): release 0.96.0 (#1538) |
| 63 | `2018db4165` | TEST | écarté — docs/CI/test/chore sans code | test(renderer): size the long word's boxes by its own width, which a fixed 300 px is under three quarters of in CI's wider font for Arial, so it hyphenated |
| 64 | `b99856a924` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline): stop a translation while it summarizes its conversation |
| 65 | `78c71514a2` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(llm): wait for a provider's reply as long as it takes, which rig failed after five minutes of silence, as while a slow server read the agent's prompt |
| 66 | `a5f9a68e70` | RELEASE | écarté — release sans code | chore(main): release 0.96.1 (#1541) |
| 67 | `e1d7fbd19e` | FIX | écarté — pré-0.103.1 : IME Windows local (screen/keys.rs, screen/paint.rs) ; ce correctif n’a pas de patch exact | fix(desktop): release winit's window state before calling Windows' input method, where a message it caused hung the app as its window first took focus (for #1542) |
| 68 | `f9ebbf49cd` | RELEASE | écarté — release sans code | chore(main): release 0.96.2 (#1543) |
| 69 | `f67226aab9` | DOCS | écarté — docs/CI/test/chore sans code | docs: give the MCP address in the agent setup page, which the Agent panel no longer shows |
| 70 | `64621ea5ea` | FEAT | écarté — pré-0.103.1 : TypeBar local ; la mise en une ligne de ce commit n’est pas rejouée | feat(ui): keep the type bar on one row, running past the canvas when the canvas is narrower |
| 71 | `62d0ac2571` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat: set ruby over part of a text, and let the agent style and annotate parts of one, in project format 1.1.0 |
| 72 | `242a23e217` | RELEASE | écarté — release sans code | chore(main): release 0.97.0 (#1544) |
| 73 | `6aa42451ee` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump vitest from 5.1.0 to 5.1.1 (#1547) |
| 74 | `e92435418b` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat: set bold and italic in any font, faking a face it lacks, from the type bar and its shortcuts and into PSD |
| 75 | `7f8f256d53` | RELEASE | écarté — release sans code | chore(main): release 0.98.0 (#1555) |
| 76 | `219dc7deb5` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump i18next from 27.2.3 to 27.2.4 (#1548) |
| 77 | `fa1abdcc70` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @sentry/nextjs from 11.14.0 to 11.16.0 (#1550) |
| 78 | `4dbd80594c` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump smallvec from 1.16.5 to 1.16.6 (#1554) |
| 79 | `b1370f7fcc` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump serde_with from 3.24.0 to 3.25.0 (#1551) |
| 80 | `3cf6b96460` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline,llm): go past a page whose translation fails, which ended the whole run, and first ask again for one whose answer repeats itself or is blocked |
| 81 | `8d5b7cbe07` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(agent): run without a limit on model calls, fix corrections at two, and send a call to an unknown tool back to the model |
| 82 | `58af0aaa56` | CI | écarté — docs/CI/test/chore sans code | ci: install LLVM for Windows bindings with the action rust-bindgen's CI uses, since choco passed without installing it while its feed was down |
| 83 | `fec11b13cd` | RELEASE | écarté — release sans code | chore(main): release 0.98.1 (#1556) |
| 84 | `f723e7988d` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(ui): check for updates from Help, answered in the update dialog, which is more compact and no longer focuses a link in its notes |
| 85 | `7b47f92bea` | FIX | écarté — pré-0.103.1 : TitleBar local ; l’alignement de ce commit n’est pas rejoué | fix(ui): center the title bar's logo on the menus' words |
| 86 | `10e7a08e4f` | FIX | porté → `20333a86ce2763b5b9909cf1d409f76303ec4ba2` (trailer) | fix(runtime): download a Hugging Face file again when it breaks off, and wait longer before hf-hub gives up on a request |
| 87 | `eef34b092c` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline,llm): log why a run or page fails, drop the older half of a full history, ask an overloaded provider up to nine times, and leave the page image out for a model that reads none |
| 88 | `ed4534dfe7` | RELEASE | écarté — release sans code | chore(main): release 0.99.0 (#1557) |
| 89 | `ec4c3dc6ae` | CI | écarté — docs/CI/test/chore sans code | ci: save Rust caches from main only, give Test a cache apart from Lint's, build macOS for the release's target, and drop the bun caches |
| 90 | `4016358006` | FIX | écarté — pré-0.103.1 : le fork garde son pin react-colorful (package.json) ; la version npm ne s’applique pas | fix(ui): take react-colorful 5.8.2 from npm in place of the fork pin |
| 91 | `45afa38260` | CI | écarté — docs/CI/test/chore sans code | ci: build macOS without an explicit target again |
| 92 | `a9b0389a3d` | CHORE | écarté — docs/CI/test/chore sans code | chore(docs): upgrade mint to 4.3.94, whose preview switches language |
| 93 | `2ae5dcecf7` | DOCS | écarté — docs/CI/test/chore sans code | docs: split the site into Guides, How it works, Reference, and Develop tabs with a How it works page on each stage, restyle it after Mintlify's own docs, fix what no longer matched the app, and give WinGet's package id |
| 94 | `32a421a127` | DOCS | écarté — docs/CI/test/chore sans code | docs: show the homepage's illustrations on the published site, where Mintlify rewrote the cards' image prop into a CDN address |
| 95 | `f6d493546b` | DOCS | écarté — docs/CI/test/chore sans code | docs: fold the top tabs into one flat sidebar of sections, with Reference last, as Mintlify's own docs have no tabs |
| 96 | `95532f83aa` | DOCS | écarté — docs/CI/test/chore sans code | docs: show the current editor in the README's screenshot, its window cut out with rounded, transparent corners |
| 97 | `123d5b6fbc` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump oxlint from 1.93.0 to 1.94.0 (#1549) |
| 98 | `3745d87029` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(ml): keep upright lettering upright by re-averaging its tilt over the edges near it, and read a block of short columns wider than tall as vertical |
| 99 | `ede5017471` | FIX | écarté — pré-0.103.1 : IME Linux local via tauri-winit-gtk4 ; ce correctif n’a pas de patch exact | fix: type accents and input-method text on Linux, on a winit-gtk4 pin that gives its GTK 4 backend an input method |
| 100 | `e1011543a0` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline): keep small text at its page's size, hyphenated from nine tenths of it and past its balloon where no hyphen lifts it, and shrink sound effects, free text, and overflow off other texts' letters |
| 101 | `c784a40421` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline): grow a text its balloon would leave empty toward its source's size, break drawn-out sounds in their runs, overflow past a balloon's top and foot rather than its sides, outline every text, and cap outlines at an eighth of its size |
| 102 | `7955303e33` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat: letter each translation in its source's kernel style, with styles the project keeps and Settings seeds, steadier font readings, and Chinese lines breaking around quotation marks |
| 103 | `4a2839ab32` | RELEASE | écarté — release sans code | chore(main): release 0.100.0 (#1558) |
| 104 | `8dc3b93f47` | TEST | écarté — docs/CI/test/chore sans code | test(renderer): set a kernel style's test text in an installed sans-serif, which CI's Linux runner has in place of Arial |
| 105 | `f2249e4807` | FIX | écarté — pré-0.103.1 : PipelinePreferences local ; la composition IME de ce commit n’est pas rejouée | fix(ui): keep what's typed in the Pipeline settings' text boxes, so an input method's composition no longer leaves each step behind |
| 106 | `93d8b56dc3` | RELEASE | écarté — release sans code | chore(main): release 0.100.1 (#1560) |
| 107 | `6f8e979f1b` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump tailwind-merge from 3.7.0 to 3.7.1 (#1561) |
| 108 | `4041d94a79` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @tanstack/react-query from 5.108.2 to 5.108.4 (#1562) |
| 109 | `8bd377099e` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump react-i18next from 18.0.1 to 18.0.3 (#1563) |
| 110 | `d28d4c054b` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump globset from 0.4.21 to 0.4.22 (#1567) |
| 111 | `a42bff0fe7` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump anyhow from 1.0.104 to 1.0.105 (#1566) |
| 112 | `0ddbbc8af0` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump lucide-react from 1.77.0 to 1.78.0 (#1565) |
| 113 | `b6137295d0` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @sentry/nextjs from 11.16.0 to 11.17.0 (#1564) |
| 114 | `0033be99e0` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump zip from 9.7.3 to 9.8.2 (#1568) |
| 115 | `83cd4d9659` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix: centre vertical text in its balloon share, which reaches past the lines splitting a balloon, size a page by its balloon texts, set a balloon's like texts at one size, keep margins to three quarters, never letter in grey, and set ellipses, middle dots and AAT fonts' brackets right in vertical text |
| 116 | `f15bb4e621` | RELEASE | écarté — release sans code | chore(main): release 0.100.2 (#1570) |
| 117 | `c3137bcec0` | FIX | écarté — pré-0.103.1 : Show Original absent (setOriginal), pré-0.103.1 | fix: take Show Original on the key a layout gives US \'s virtual key, º on a Spanish keyboard, which the View menu now names, and Fit on the 0 key wherever a layout puts it |
| 118 | `f26a0cf4e2` | FIX | écarté — pré-0.103.1 : updater/NSIS local ; le mode passif MSI de ce commit ne s’applique pas | fix(updater): install Windows updates in passive mode, whose msiexec can ask for the admin rights an MSI install needs |
| 119 | `8affd38aa5` | TEST | écarté — docs/CI/test/chore sans code | test: expect a balloon text's room past its split and a margin narrowed at the page's size, and set a fuller sentence in the ellipse that shrinks it |
| 120 | `9b02b2d523` | RELEASE | écarté — release sans code | chore(main): release 0.100.3 (#1571) |
| 121 | `962de5b731` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat: stand selected characters of a column upright, sideways, or in one cell, and set emphasis marks beside them, in project format 1.3.0 |
| 122 | `f368baf4c0` | RELEASE | écarté — release sans code | chore(main): release 0.101.0 (#1573) |
| 123 | `e1d22aed23` | FIX | porté → `342e5d3bd16ab6a27986b6cc39de82fed6ec133e` (trailer) | fix(ml): grow a text's box over the glyphs it cuts, whose rest clean-up left when the box ended inside a line (#1572) |
| 124 | `24fd1d9a37` | RELEASE | écarté — release sans code | chore(main): release 0.101.1 (#1574) |
| 125 | `b18a8d99f3` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(renderer): centre sideways text in a column on its font's em box, and a bracket turned among upright characters on its ink (#1576) |
| 126 | `8e5b572c69` | RELEASE | écarté — release sans code | chore(main): release 0.101.2 (#1577) |
| 127 | `6f6ced3c92` | FIX | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | fix(ui): don't check for updates at launch in a dev build |
| 128 | `16ee751922` | CHORE | porté → `dc3ca6629f12a26afe2f6e109f80eaa8c249edde` (trailer) | chore: keep only line tables in debug builds, whose full debug information made every link rewrite a 1.3 GB PDB |
| 129 | `62d4de9f3e` | FEAT | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | feat(export): JPEG and WebP at the quality the export asks for, CBZs of either, and PNGs in only the channels a page needs (#932) |
| 130 | `34db92e070` | RELEASE | écarté — release sans code | chore(main): release 0.102.0 (#1578) |
| 131 | `2fc61cb037` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @formatjs/intl-displaynames from 8.0.3 to 8.0.4 (#1583) |
| 132 | `926ac8506e` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump lucide-react from 1.78.0 to 1.79.0 (#1581) |
| 133 | `4acad1bfa8` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @tanstack/react-virtual from 3.14.26 to 3.14.28 (#1584) |
| 134 | `1b887af3e1` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump oxlint from 1.94.0 to 1.95.0 (#1585) |
| 135 | `6a795908cb` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump i18next from 27.2.4 to 27.2.7 (#1582) |
| 136 | `fdd040658a` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(renderer): keep Vietnamese words on one line where they fit (#1586) |
| 137 | `af5a927471` | RELEASE | écarté — release sans code | chore(main): release 0.102.1 (#1587) |
| 138 | `1b6b6e246e` | RELEASE | écarté — release sans code | chore(main): release 0.102.2 (#1588) |
| 139 | `9200e26b9c` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump react-resizable-panels from 4.24.1 to 4.25.1 (#1613) |
| 140 | `a4da0ba6dd` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @vitest/ui from 5.1.1 to 5.1.2 (#1614) |
| 141 | `2ab069e214` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @types/react from 19.3.0 to 19.3.3 (#1615) |
| 142 | `e5a1677cd8` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rig-reqwest from 0.47.0 to 0.47.1 (#1620) |
| 143 | `08c9d32358` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump toml from 1.2.2+spec-1.1.0 to 1.2.3+spec-1.1.0 (#1619) |
| 144 | `d99825a226` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @sentry/nextjs from 11.17.0 to 11.20.0 (#1617) |
| 145 | `a22465f883` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @formatjs/intl-displaynames from 8.0.4 to 8.0.5 (#1616) |
| 146 | `857bcf7df7` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump toml_edit from 0.25.20+spec-1.1.0 to 0.25.21+spec-1.1.0 (#1622) |
| 147 | `c5652dbfb7` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rig-core from 0.47.0 to 0.47.1 (#1621) |
| 148 | `565f163d56` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rmcp from 3.11.0 to 3.12.0 (#1618) |
| 149 | `ffa82d8aac` | RELEASE | écarté — release sans code | chore(main): release 0.103.0 (#1629) |
| 150 | `ec64191331` | RELEASE | écarté — release sans code | chore(main): release 0.103.1 (#1633) |
| 151 | `213c38c5aa` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump react-resizable-panels from 4.25.1 to 4.27.0 (#1635) |
| 152 | `adf189e857` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump vitest from 5.1.1 to 5.1.2 (#1639) |
| 153 | `27eaa92fe8` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump oxfmt from 0.79.0 to 0.80.0 (#1636) |
| 154 | `fa2c92b5b1` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rig-memory from 0.47.0 to 0.47.1 (#1640) |
| 155 | `59f1dfcdbb` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump clap from 4.6.9 to 4.6.10 (#1641) |
| 156 | `4f93674d7a` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rars from 0.13.0 to 0.13.1 (#1643) |
| 157 | `131a2afb64` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump harfrust from 0.16.1 to 0.16.2 (#1642) |
| 158 | `6966e2e334` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump zip from 9.8.2 to 9.9.0 (#1644) |
| 159 | `e7415d4cf5` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump recharts from 3.11.0 to 3.11.2 (#1637) |
| 160 | `3b07b6d50c` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump cookie from 0.18.2 to 0.18.3 (#1646) |
| 161 | `2ddbcd6a4b` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump @types/node from 26.6.6 to 26.6.11 (#1638) |
| 162 | `c7d6fb85e3` | FEAT | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | feat(ui): show download speed, amount done and time left under the progress bar (#1645) |
| 163 | `ceaab32f3b` | RELEASE | écarté — release sans code | chore(main): release 0.104.0 (#1648) |
| 164 | `cec7c7662b` | FEAT | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | feat(ui): copy an error toast's message |
| 165 | `ec327281ef` | REFACTOR | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | refactor(diffusion): set sd.cpp's options by chained setters and generate on a shared model |
| 166 | `a88567761a` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(diffusion): show what stable-diffusion.cpp logged when a generation fails |
| 167 | `b64a7e45a8` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(diffusion): load stable-diffusion.cpp master-1171 |
| 168 | `b3256e16a1` | PERF | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | perf(diffusion): run FLUX.3 Klein's and Qwen-Image's denoisers in INT8 |
| 169 | `ed4335dbd3` | CHORE | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | chore(llm): add a CLI example that prompts a model |
| 170 | `801bdfeda2` | PERF | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | perf(llm): draft local replies with a model's multi-token-prediction layers |
| 171 | `a0f5683240` | RELEASE | écarté — release sans code | chore(main): release 0.105.0 (#1650) |
| 172 | `39feb4d9a4` | DEPS | écarté — montée de dépendance sans code | chore(deps): pin the tauri fork rebased onto Tauri's v3 branch, which now carries the CEF 156 bump |
| 173 | `5812c67545` | DEPS | écarté — montée de dépendance sans code | chore(deps): pin the tauri plugins to plugins-workspace's v3 head |
| 174 | `8671154ae0` | FIX | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | fix(inpaint): align edit models' drawings to their window and match its levels with tone curves (#1651) |
| 175 | `8de9838731` | RELEASE | écarté — release sans code | chore(main): release 0.105.1 (#1652) |
| 176 | `dae94eb908` | FIX | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | fix(inpaint): match a removal's tone under the mask and the drawing's colour, carrying local corrections across lettering |
| 177 | `6403f34665` | FIX | écarté — déjà documenté dans HANDOFF (sections 0.103–0.106.2) | fix(pipeline): make onomatopoeia and style detection opt-in, with mask dilation and the lettering thresholds under Advanced |
| 178 | `bb26c09c28` | RELEASE | écarté — release sans code | chore(main): release 0.105.2 (#1653) |
| 179 | `3676f8189d` | RELEASE | écarté — release sans code | chore(main): release 0.106.0 (#1654) |
| 180 | `5d63730488` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump i18next from 27.2.7 to 27.2.10 (#1661) |
| 181 | `7131d8c998` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump shadcn from 4.23.0 to 4.23.1 (#1665) |
| 182 | `421733ed73` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @tanstack/react-virtual from 3.14.28 to 3.14.29 (#1662) |
| 183 | `30b9a6b690` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump rig-agent from 0.47.0 to 0.47.1 (#1660) |
| 184 | `129e3e62e0` | DEPS | écarté — montée de dépendance sans code | chore(deps-dev): bump mint from 4.3.94 to 4.3.97 (#1663) |
| 185 | `2216d21c44` | CI | écarté — docs/CI/test/chore sans code | ci: retry a failed release build or asset upload once |
| 186 | `79713fdd71` | DEPS | écarté — montée de dépendance sans code | chore(deps): pin the tauri fork with the AppRun mode folded into its CEF AppImage change |
| 187 | `b0214ae86e` | FIX | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | fix: stop the launch crash on older Intel GPUs on Windows, on a wgpu pin with the fix for gfx-rs/wgpu#9845 |
| 188 | `97e1ce1e8f` | RELEASE | écarté — release sans code | chore(main): release 0.106.1 (#1666) |
| 189 | `cdf601e8d9` | FIX | porté — mapping HANDOFF 0.104–0.106.2, sujet local identique | fix: show long model names whole in the model list and the translator setting |
| 190 | `3a78f7beff` | RELEASE | écarté — release sans code | chore(main): release 0.106.2 (#1696) |
| 191 | `8ec75deb55` | FIX | porté → `89da360c8ff270ea14e4ac6e32de7449e26faac5` (trailer) | fix(diffusion): load stable-diffusion.cpp master-1175, which moves text-encoder weights to RAM instead of rereading them |
| 192 | `ae2bb9c0d3` | FIX | porté → `0ae1cda0e9a0df34b47e3f25748a74d02e87b542` (trailer) | fix(feedback): attach the window, canvas included, and keep typed keys from the editor's shortcuts |
| 193 | `820fe99c42` | RELEASE | écarté — release sans code | chore(main): release 0.106.3 (#1704) |
| 194 | `83164b6d8f` | FEAT | porté → `ff1bddddf3ff9888ea16d4a220f4964bfac9aead` (trailer) | feat: cut webtoon strips into pages at their gutters, for vertical gallery chapters and long imported images |
| 195 | `6389789496` | DEPS | écarté — montée de dépendance sans code | chore(deps): bump @sentry/nextjs from 11.20.0 to 11.21.0 (#1708) |
| 196 | `dd544a5e02` | FEAT | porté → `1c9310b5a08e1c91c7c6794a3e0187e9282ec6d1` (trailer) | feat: add pages by dropping files and folders on the window or pasting an image, and keep the editor's shortcuts working after a menu closes |

## Les 20 fonctionnels pré-0.103.1 non repris
Ces commits précèdent la base 0.103.1 du fork et restent hors de la fenêtre 0.104–0.107 ; le cycle 0.103 a repris 32 commits et écarté le reste. Les raisons ci-dessous précisent le sous-système concerné ; le détail nomme ceux qui n’étaient pas déjà couverts par une ligne de `HANDOFF.md`.
| Commit | Sujet | Raison précise |
|---|---|---|
| `1cc47386c7` | feat: read manga sites in a gallery, with a two-page reader | galerie/reader absents du fork ; aucune surface pour ce commit |
| `6c51328e70` | fix(ui): refresh the thumbnail of each page a change names, not the shown page's (#1496) | PageRail local ; le rafraîchissement des vignettes de ce commit n’est pas rejoué |
| `294e319bf1` | fix(scene): start a block's first translation in its source's place, whichever panel adds it (#1494) | placement local (stages/translate/placement) ; le placement de ce commit n’est pas rejoué |
| `3c2ea40ac7` | feat(canvas): put a Remove stroke on the selected raster or clean-up, or on one new raster that stays selected for the next (part of #1517) | StoryPanel local existe ; l’extension Remove stroke de #1517 n’est pas rejouée |
| `23fe4901ec` | feat(canvas): draw a text block over text detection missed, and read or clean up one block from Story (part of #1517) | StoryPanel local existe ; l’extension draw-text-block/Story de #1517 n’est pas rejouée |
| `387b954bbc` | feat(canvas): show a page's scan alone with Show Original, changing nothing in the project (part of #1517) | Show Original absent (pas de setOriginal, cf. dd544a5e) |
| `2870c37be7` | fix(llm): wait as long as a reply or its rate-limit headers ask, up to two minutes, send a request again whose connection was lost, and never one whose quota is spent | rig 0.46 ; la chaîne 0.47 est écartée (HANDOFF) |
| `6d61cb8195` | feat(agent): let view_page show a page's scan alone, and a region of it enlarged (part of #1517) | view_page local ; le mode scan seul de ce commit n’est pas rejoué |
| `6140809dc7` | feat(pipeline): bring a translation smaller than its page's up to it, by its balloon's margin or a wider frame outside one, outline text outside balloons, and hyphenate a long word where that keeps it a good deal larger (for #465) | pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué |
| `4b55dffaf9` | fix(agent): keep a local model's first request inside its context, with a layer's schema naming each type once, a project outline and get_page without what get_layer has, and Gemma's sliding window kept at its own length, where it was cached as long as the whole context | agent local (koharu-agent) ; le schéma/contexte de ce commit n’est pas rejoué |
| `ec73a05896` | fix(pipeline): widen a small sound effect's frame to its source's size, and try every margin and frame in whole words before hyphenating (for #465) | pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué |
| `50bbb5a277` | fix(pipeline): letter a page at what its texts' rooms hold, even past its sources' size, which kept small text smaller (for #465) | pipeline local (stages/translate/placement) ; le calcul de texte de ce commit n’est pas rejoué |
| `e1d7fbd19e` | fix(desktop): release winit's window state before calling Windows' input method, where a message it caused hung the app as its window first took focus (for #1542) | IME Windows local (screen/keys.rs, screen/paint.rs) ; ce correctif n’a pas de patch exact |
| `64621ea5ea` | feat(ui): keep the type bar on one row, running past the canvas when the canvas is narrower | TypeBar local ; la mise en une ligne de ce commit n’est pas rejouée |
| `7b47f92bea` | fix(ui): center the title bar's logo on the menus' words | TitleBar local ; l’alignement de ce commit n’est pas rejoué |
| `4016358006` | fix(ui): take react-colorful 5.8.2 from npm in place of the fork pin | le fork garde son pin react-colorful (package.json) ; la version npm ne s’applique pas |
| `ede5017471` | fix: type accents and input-method text on Linux, on a winit-gtk4 pin that gives its GTK 4 backend an input method | IME Linux local via tauri-winit-gtk4 ; ce correctif n’a pas de patch exact |
| `f2249e4807` | fix(ui): keep what's typed in the Pipeline settings' text boxes, so an input method's composition no longer leaves each step behind | PipelinePreferences local ; la composition IME de ce commit n’est pas rejouée |
| `c3137bcec0` | fix: take Show Original on the key a layout gives US \'s virtual key, º on a Spanish keyboard, which the View menu now names, and Fit on the 0 key wherever a layout puts it | Show Original absent (setOriginal), pré-0.103.1 |
| `f26a0cf4e2` | fix(updater): install Windows updates in passive mode, whose msiexec can ask for the admin rights an MSI install needs | updater/NSIS local ; le mode passif MSI de ce commit ne s’applique pas |

## Conclusion
La frontière défendable est `48d3a452` (porté en `b3ecd784`, trailer), sous le sommet `3187dfdb` (release 0.107.1 écartée). Les 196 `+` antérieurs ou égaux à `dd544a5e` sont soit des ports adaptés (21 : 13 trailers + 8 sujets identiques), soit des écarts sans code (121), soit des écarts déjà documentés (34), soit les 20 fonctionnels pré-base listés ci-dessus. Les 7 `+` postérieurs à `dd544a5e` sont le port adapté `48d3a452`, la release 0.107.1 et les cinq releases/montées déjà écartées. Aucun commit fonctionnel postérieur à `48d3a452` n’est sans disposition documentée.

## Nouvelle frontière : 1c4d689a — 4/12/2026
`git fetch upstream --prune --force` a amené `upstream/main` de `3187dfdb` à `1c4d689a516a5782e4cb4727ffb7dad61b99d449` (`git ls-remote` identique). Trois commits fonctionnels suivent la frontière :

| Commit | Sort | Détail |
|---|---|---|
| `7a07880e` | porté → `c679e59e` (trailer) | Fenêtre de contexte d’un serveur OpenAI-compatible lue dans `/models` quand le réglage est absent ; repli si la liste échoue. Docs de settings supprimées par le fork non réintroduites, docs providers mises à jour. `cargo check -p koharu-llm` 0. |
| `e233c711` | porté → `e90c5fb5` (trailer) | Skew d’un calque par Ctrl-glisser d’un côté ; canvas et 13 locales. `cargo test -p koharu-canvas` 50/50. |
| `1c4d689a` | **écarté** | Distorsion/perspective, format projet 1.4.0. 53 fichiers, mais dépend de `Meta`/migration 1.2.0, `TextStyle.kernel`, faux-bold (`Font::faux_bold`, `growth`, `lean`, `em_centre`), ruby/emphase, `GlyphRun::turn`/`squeeze` et des modules placement supprimés par le fork. Le forcer réintroduirait l’architecture 0.97–1.4 non portée ; aucun code conservé, cherry-pick annulé. |

La version locale passe à `0.103.3` (`Cargo.toml`, `Cargo.lock`, `.github/release-please/manifest.json`). Build release `bun run build` exit 0 ; exe `da0a040e…`, sidecar `d1f45a93…` ; paquet portable 236 fichiers, zip `d3b7587b…`, 237 empreintes vérifiées. La release 0.103.2 déjà publiée reste séparée ; la nouvelle release porte `v0.103.3-port103`.
