# Changelog

## Non publié

### Ajouté
- Phases 1-5 implémentées : import de l'ancienne config .NET (12 containers, gadgets, snapshot vérifiés par test + capture), overlay egui plein écran avec containers déplaçables/redimensionnables, icônes shell en cache, drag&drop Explorer, lancement + admin, menus contextuels, curtain mode, Android Folders, snapshots, tray + autostart, gadgets horloge/système/post-it/Now Playing/radio/football, Dynamic Island dans la fenêtre overlay, présence Discord (pipe IPC), workers SMTC/radio/football hors thread UI.
- Mesures release @2560x1440 : RAM privée repos 184 Mo (budget 50 Mo non atteint, voir docs/PERF.md), CPU idle 0,005 cœur dashboard ouvert.

### Design/bureau alignés sur le .NET (2026-12-12)
- Containers au design d'origine : header 34px (hamburger/recherche/titre centré/chevron vectoriels), dégradés header/body, bordure hover, grille à cellules fixes, opacité idle/active, écran verrouillé PBKDF2 dé compatible .NET, recherche inline, édition du titre au double-clic, menus hamburger/options fidèles au XAML, raccourcis clavier (Delete, Ctrl+C/X/V/Z).
- Fenêtre overlay bureau-only (TOOLWINDOW bas de z-order, ADR-010) : cachée derrière les apps, visible sur le bureau, clics conteneurs fonctionnels (vérifié).
- Dashboard Arctic Shelter : sidebar 220px (Dashboard/Containers/Defaults/Desk Settings/Snapshots/Themes/Plugins/Dynamic Island/App Settings), cartes containers, panneau Widget Customization, thèmes exacts du .NET (8 presets + 10 island).
- Gadgets redesignés : horloge FR, sysmon EN, post-it jaune, Now Playing avec pochette SMTC + barre taskbar, football avec crests ESPN, favoris radio persistés, portails dossier vivants.
- Icônes raccourcis en haute résolution : IShellItemImageFactory 256px (résolution .lnk vers la cible), downscale 128px, fallback SHGetFileInfo.

### Limites connues
- Écran principal uniquement (pas de multi-écran runtime), pas d'ancrage WorkerW derrière les icônes (send_to_bottom en passthrough).
- Pochette SMTC non récupérée, crests football en URL non affichés en texture, pas de menu tray, pas d'auto-organize (filtre par type seulement), Dynamic Island sans fenêtre taskbar séparée.
