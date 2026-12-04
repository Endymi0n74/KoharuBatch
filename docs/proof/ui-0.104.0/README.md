# Preuves UI 0.104.0

Captures prises sur l’exe installé dans `D:\Codex\KoharuBatch`, lancé avec `KOHARU_REMOTE_DEBUGGING_PORT=9334` (opt-in du build release), via le protocole CDP. Aucune souris ni clavier réels.

- `canvas-settings.png` : Réglages → Zone de travail, onglet Canvas, section Arrière-plan et sélecteur Couleur (« Thème »). Les libellés français viennent des locales du fork.
- `view-zoom-menu.png` : menu Affichage avec `Ctrl+=`, `Ctrl+-`, `Ctrl+0` et `Ctrl+1`. La première capture de contrôle affichait `Ctrl+EQUAL` et `Ctrl+MINUS` ; `shortcutLabel` mappe désormais `Equal` et `Minus` vers `=` et `-`, puis l’app a été reconstruite et réinstallée avant cette capture.

Limite : le zoom lui-même n’a pas été exercé sur une page, faute de projet ouvert ; les raccourcis et le menu sont compilés, l’affichage est vérifié.
