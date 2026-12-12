# Changelog

## Non publié

### Ajouté
- Phases 1-5 implémentées : import de l'ancienne config .NET (12 containers, gadgets, snapshot vérifiés par test + capture), overlay egui plein écran avec containers déplaçables/redimensionnables, icônes shell en cache, drag&drop Explorer, lancement + admin, menus contextuels, curtain mode, Android Folders, snapshots, tray + autostart, gadgets horloge/système/post-it/Now Playing/radio/football, Dynamic Island dans la fenêtre overlay, présence Discord (pipe IPC), workers SMTC/radio/football hors thread UI.
- Mesures release @2560x1440 : RAM privée repos 184 Mo (budget 50 Mo non atteint, voir docs/PERF.md), CPU idle 0,005 cœur dashboard ouvert.

### Limites connues
- Écran principal uniquement (pas de multi-écran runtime), pas d'ancrage WorkerW derrière les icônes (send_to_bottom en passthrough).
- Pochette SMTC non récupérée, crests football en URL non affichés en texture, pas de menu tray, pas d'auto-organize (filtre par type seulement), Dynamic Island sans fenêtre taskbar séparée.
