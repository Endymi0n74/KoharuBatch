# KoharuBatch 0.111.0 — preuves UI

App 0.111.0 installée dans `D:\Codex\KoharuBatch`, projet réel `mt2-live` ouvert.

- `wand-toolbar.png` : baguette magique sélectionnée (W), bouton de tolérance visible sous l’outil.
- `wand-options.png` : popover ouvert, Tolérance 32, Pixels contigus et Lissage cochés.
- `clone-stamp-toolbar.png` : tampon de duplication sélectionné (S), taille 48 et Aligné actif.

Les captures viennent du webview via CDP ; le canvas natif n’est pas dans ces images. Les comportements de sélection et de copie sont couverts par `cargo test -p koharu-canvas` (54/54), dont `the_magic_wand_marks_a_colour_through_its_lettering` et `the_clone_stamp_copies_the_page_from_its_source_onto_the_cleanup`.
