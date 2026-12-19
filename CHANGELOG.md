# Changelog

## Non publié

### Fluidité curseur/animations, aimant fidèle .NET, icônes bureau (2026-12-19)
- **Fluidité** : hook souris `WH_MOUSE_LL` déplacé sur un thread dédié qui poste un message non bloquant à l'overlay (avant, le hook s'exécutait sur le thread UI et chaque mouvement attendait la fin du rendu) ; `PALISADES_FRAMESTATS=1` confirmé ~96-110 fps. Vsync coupé par défaut sur l'overlay layered (`glow_options.vsync = false`, réactivable via `PALISADES_VSYNC=1`) : le swap synchronisé bloquait 3-4 vblanks par frame (16-20 fps mesurés).
- **Drag / aimant** : port fidèle de `ApplySnap` .NET (`overlay::snap_position`) : bords ET centres du container aimantés aux bords/centres de l'écran et des autres containers visibles, seuil 25 px, hystérésis 35 px une fois accroché, Alt désactive, guides bleus. La position proposée est recalculée depuis l'origine du drag (container + curseur au clic) pour que l'aimant ne décale jamais durablement le container du curseur. Anti-collision et clamp 40 px appliqués une seule fois au relâchement (comme `ResolveCollisions` au MouseUp .NET). Plus de sauvegarde JSON par frame pendant drag/resize.
- **Icônes du bureau** : `desktop::hide_icons()` appelé au démarrage, `show_icons()` au quit/fermeture de l'app, à la sortie de boucle eframe et en Suspend (réactivé en reprenant).

### CI GitHub Actions (2026-12-19)
- Workflow `.github/workflows/ci.yml` (`windows-latest`) : `cargo check --locked --all-targets` puis `cargo test --locked` sur push `rust_dev`, PR et lancement manuel, cache Cargo, annotations `::error` sur les erreurs de compilation. Run verte 50492940879 (commit `31dec03`). Validation runtime Windows (overlay, hooks, hotkeys, auto-hide, island, etc.) toujours à faire sur la machine locale.

### Parties 17-24 partielles (2026-12-19, codé sans build ni test)
- **Dynamic Island (17)** : 7 placements (`island_placement`), offsets X/Y, opacité, rayon de coins, liste ordonnée de widgets activables (`island_widgets` : NowPlaying/Clock/System/Radio/Football/PostIt/Portal) et hauteur étendue par widget (`island_widget_heights`). `IslandState::viewport_sized` calcule taille/position ; le panneau étendu et la pilule repliée parcourent la liste dynamique ; widgets Post-it et Portail (lancement des items du premier container) ajoutés dans l'île.
- **Now Playing (18)** : 5 layouts (`Default`, `Compact`, `Minimal`, `Card`, `Bar`) dans `gadgets/nowplaying.rs` (`draw_styled`, wrapper `draw` conservé), barre de progression avec libellés temps `mm:ss`, couleurs bg/texte/accent configurables (gadget + barre + île), source épinglée persistée (`nowplaying_pinned_source`, renvoyée au worker au démarrage, bouton Unpin).
- **Radio (20)** : pause/reprise (`RadioCmd::TogglePause` → `Player::pause/play`), en plus des ajouts précédents.
- **Discord (21 partiel)** : champs `show_elapsed`, `show_app`, `buttons_enabled` + 2 boutons label/URL dans `DiscordSettings` ; `DiscordUpdate` et `write_activity` envoient `buttons` et `timestamps` conditionnels ; UI dans App Settings.
- **Football (22 partiel)** : `FootballState::favorite_leagues`, filtre de ligues, sections ★ Favorites / Other matches, styles `Default`/`Cards`/`Compact` (`draw_styled`), toggle crests, auto-refresh `football_refresh_minutes` (envoi `FootballCmd::Refresh` dans `poll_channels`), réglages Desk Settings.
- **Thèmes / DB (23 partiel)** : `theme::themes_dir`, `create_xaml_theme`, `delete_custom_theme` ; dashboard : create theme from selected container, open Themes folder, bouton supprimer sur les thèmes XAML, bouton « Reset database ».
- **Divers (24 partiel)** : réglage `language` persisté (English/Français), tooltip tray « Palisades (suspended) », champs GUI `gui_accent/gui_bg/gui_text` ajoutés au modèle.

### Parties 11-16 + fixes Post-it/Radio (2026-12-19, codé sans build ni test)
- **Auto-hide réel** : `update_auto_hide` replie un container `auto_hide` après `auto_hide_delay_ms` (défaut 1000 ms si 0) et le rouvre au survol, avec l'animation de hauteur existante et repaint programmé à l'échéance.
- **Private Box** : auto-lock après `settings.private_box_auto_lock_seconds` (0 = off, défaut 300 s, compteur remis à zéro au survol), bouton « Lock now » dans les réglages container ; `crypto::random_bytes` passe par `BCryptGenRandom` (CSPRNG Windows, feature `Win32_Security_Cryptography`) et `verify_password` compare les hashes à temps constant.
- **Snap / anti-collision / clamp** : pendant le drag, aimantation à 25 px aux bords d'écran et des autres containers (`overlay::snap_position`, désactivable via `settings.snap_enabled` ou Alt), guides bleus dessinés, anti-collision (`overlay::resolve_collision`), clamp avec 40 px visibles ; resize arrondi aux multiples de la cellule d'icônes. 3 tests unitaires ajoutés dans `window/overlay.rs`.
- **Hotkeys globaux** : `platform/hotkeys.rs` (parse « Ctrl+Alt+K », « Win+Shift+1 », F1-F24, touches nommées) + `RegisterHotKey` sur l'overlay ; les `WM_HOTKEY` sont captés par le sous-classement WndProc et lancent le raccourci correspondant. Ré-enregistrement automatique si la config ou le hwnd overlay change. 1 test de parsing.
- **Auto-backup / instance unique / crash.log** : copie des `*.json` vers `backups/` toutes les 5 min et au démarrage, purge aux 20 derniers fichiers ; mutex global `Global\Palisades_SingleInstance` (`--restart` attend l'ancienne instance) ; hook de panique écrivant dans `%APPDATA%\Palisades\crash.log`. Features Cargo ajoutées au crate `windows` existant : `Win32_Security`, `Win32_Security_Cryptography`.
- **Export/Import config JSON** : chemins éditables dans App Settings, `AppConfig::export_to` / `import_from` (avertissement si version plus récente), message de résultat ; snapshots enrichis (`kind` Manual/Auto, thème, opacité globale), auto-snapshot au changement de résolution, limite `max_snapshots` (défaut 10) appliquée à la capture manuelle et auto.
- **Post-it** : l'édition du texte ne réécrit plus tout `custom` (conserve `bg_color`, `text_color`, marges/paddings) et le titre du gadget est affiché.
- **Radio** : volume persisté dans `settings.radio_volume` (envoyé au worker au démarrage), boutons favori précédent/suivant en boucle, recherche fusionnée nom → fallback tag dans `radio_browser::search`.

### Repaint événementiel passthrough, tick ralenti (2026-12-19, non buildé)
- **Fin du polling 100 ms en passthrough** : un hook souris bas niveau (`WH_MOUSE_LL`, `dwm::install_mouse_hook`, exécuté sur le thread UI) compare le curseur aux rectangles interactifs publiés par l'overlay à chaque frame (`dwm::set_interactive_rects` : containers visibles, onglets/panneaux curtain, gadgets, plein écran pendant drag/menu) et ne demande un repaint que lorsque le mode clic-traversant doit basculer. Aucun réveil quand une app plein écran a le focus. L'overlay réagit toujours au survol des containers, mais sans 10 fps de rendu permanent au repos.
- **Tick de secours 500 ms → 2 s** (`HOUSEKEEPING_MS`) pour le z-order, la restauration Win+D et la détection de changement de résolution ; horloge/sysmon repassent sur le tick de secours 1 Hz (plus de 250 ms). Suspend efface les zones interactives publiées au hook.

### Animations Island/Android, transitions hover et tests headless (2026-12-19, non vérifié en runtime)
- **Island expand/collapse animé** : `IslandState::viewport` (`src/window/island.rs` + `ExpandAnimator` ease-out-cubic dans `src/core/anim.rs`, durée `island_expand_duration_ms`) avance la progression et calcule la taille du viewport (340×56 ↔ 380×300) et sa position centrée en haut d'écran ; `update_impl` l'applique avant le rendu overlay. Le contenu bascule quand la fenêtre est presque à sa taille finale (progression > 0,9, pour éviter le clip des onglets) et le rayon s'interpole. Le délai d'ouverture/fermeture au survol réveille le viewport à échéance même souris immobile. Les frames de l'animation Island comptent dans les rafales `PALISADES_FRAMESTATS=1`.
- **Panneau Android animé** : ouverture/fermeture temporelle (fade + slide-up 18 px + backdrop dim, `android_animation_duration_ms`) ; le panneau reste monté pendant le repli et les clics sont ignorés pendant la fermeture.
- **Transitions hover** : opacité idle↔active, bordure, teinte du header et boutons du header en fondu 180 ms (`animate_bool_with_time`, repaint uniquement pendant le fondu).
- **Tests headless egui** : `cargo test --offline` rend l'overlay (containers de tous types, gadgets, transitions hover), le dashboard (9 pages + personnalisation container/gadgets), l'Island (5 widgets, progressions intermédiaires, géométrie du viewport), la barre Now Playing et l'animation du panneau Android dans un `egui::Context` en mémoire, sans fenêtre ni worker (`PalisadesApp::for_test`, framestats désactivés). 24 tests. Limite : `update_impl`, les vrais viewports, le redimensionnement réel, les fondus hover en conditions réelles et le rendu visuel ne sont pas exercés ; ils restent à valider en runtime.

### Transparence overlay AMD (2026-12-18)
- **Fond noir opaque corrigé** : l'overlay est rendu dans un viewport enfant transparent (`Palisades Overlay`) et l'hôte racine eframe est réduit à une fenêtre 1x1 (`Palisades Host`). Sur AMD, le driver présentait OpenGL via DXGI et ignorait l'alpha ; la fenêtre overlay reçoit désormais `WS_EX_LAYERED` dès sa création (via `with_mouse_passthrough(true)`), puis `enforce_desktop_window` retire `WS_EX_TRANSPARENT` et appelle `SetLayeredWindowAttributes(255, LWA_ALPHA)` avant le premier swap. Vérifié par capture : bureau et fond d'écran visibles à travers l'overlay, seuls les containers sont dessinés.
- Taille des viewports enfants calculée depuis `dwm::screen_size()` / `pixels_per_point` (l'hôte 1x1 ne définit plus la géométrie) ; commandes de restauration Win+D adressées au viewport overlay (`send_viewport_cmd_to`).
- Hôte 1x1 parqué dans le coin bas-droit (sous la barre des tâches) ; sous-classement `install_no_minimize` réinstallé à chaque tick (les fenêtres enfants naissent après le premier frame), blocage effectif de `SC_MINIMIZE` / `WM_WINDOWPOSCHANGING` rétabli (ADR-015), `WS_MAXIMIZE` retiré par `enforce_desktop_window`, `HTTRANSPARENT` limité à l'overlay (l'île reste cliquable) ; `set_mouse_passthrough` ne retire plus `WS_EX_LAYERED`.

### Fluidité — moteur d'animation et instrumentation (2026-12-18)
- **Animation collapse/expand des containers** : nouveau moteur temporel `src/core/anim.rs` (`Tween` from/to/start/duration, smoothstep, ease-out-cubic, retarget sans saut, 4 tests unitaires). Le repli/dépli anime la hauteur visible sur `animation_speed_ms` (smoothstep, fin exacte, repaint uniquement pendant l'animation) ; le contenu garde sa hauteur pleine et est clippé (équivalent WPF `ClipHeight`, aucun re-layout).
- **Instrumentation frame time** (`PALISADES_FRAMESTATS=1`, désactivée par défaut) : `src/core/framestats.rs` mesure les intervalles entre frames de l'overlay uniquement pendant les animations (rafales actives ; le repos et le polling ne polluent pas les stats) et ajoute une ligne par animation terminée dans `%TEMP%\palisades_frames.log` : `n`, `fps`, `avg`, `p50/p95/p99`, `max`, `slow8` (> 8 ms), `drop16` (> 16 ms). 6 tests anim + 5 tests framestats.

### Ajouté
- Win+D / Win+M : quand la minimisation est interceptée, la surface GL est recréée (Visible(false) -> (true) + Maximized + resize sur frames consécutives avec request_repaint) pour retrouver la transparence.
- Win+D / Win+M : l'overlay, l'île et la barre Now Playing ne sont plus minimisés ni fermés (sous-classement WndProc `install_no_minimize` dans `dwm.rs` : blocage SC_MINIMIZE, réécriture du WINDOWPOS de minimisation vers le dernier rect normal, WM_SIZE(SIZE_MINIMIZED) avalé) ; la restauration périodique existante reste en filet de sécurité.
- Auto-organisation du bureau (`src/core/autosort.rs`) : catégories complètes du .NET (Applications/Documents/Images/Vidéos/Musique/Archives/Liens/Dossiers), watcher Win32 sans polling (FindFirstChangeNotification + debounce 1,2 s), ajout automatique des nouveaux raccourcis `.lnk`/`.url`/dossiers du bureau au container cible (destination globale ou par catégorie), boutons « Import matching » et « Sort all », cases « Auto-Sort Categories » par container, réglages dans Dashboard App Settings ; `Item::category()` aligné sur les extensions du .NET et gagne la catégorie Videos.
- Menu shell natif Windows (`src/platform/shellmenu.rs`) : IContextMenu/2/3 COM sur thread worker STA, fenêtre hôte cachée, popup sombre, verbes interceptés (`delete` → dialogue « Delete from container or from desktop? »), disponible par container (« Use shell context menu ») ; menu tray complet (9 entrées .NET avec cases Suspend/Disable presence) ; Toggle Desktop Icons (`src/platform/desktop.rs`) ; Install Desktop Context Menu (registre HKCU) + `--create-container` au curseur ; Restart ; New Container / Show-Hide All par tray.
- Fidélité XAML (suite) : panneau Android dessiné sur mesure (dégradé, coins, titre + fermeture, tuiles bord/hover, backdrop animé cliquable) + réglages Android complets ; marges/paddings des widgets (appliqués au rendu + réglages Dashboard) ; dialogue « Favorite teams » du widget football ; choix de la source Now Playing (sous-menu « Source » du menu widget, épinglage SMTC par AUMID) ; éditeur de boutons SVG dans Containers ; import des thèmes XAML personnalisés (`%APPDATA%/Palisades/Themes` + `<exe>/Themes`) avec application en un clic dans Themes Manager.
- Phases 1-5 implémentées : import de l'ancienne config .NET (12 containers, gadgets, snapshot vérifiés par test + capture), overlay egui plein écran avec containers déplaçables/redimensionnables, icônes shell en cache, drag&drop Explorer, lancement + admin, menus contextuels, curtain mode, Android Folders, snapshots, tray + autostart, gadgets horloge/système/post-it/Now Playing/radio/football, Dynamic Island dans la fenêtre overlay, présence Discord (pipe IPC), workers SMTC/radio/football hors thread UI.
- Mesures release @2560x1440 : RAM privée repos 184 Mo (budget 50 Mo non atteint, voir docs/PERF.md), CPU idle 0,005 cœur dashboard ouvert.

### Design/bureau alignés sur le .NET (2026-12-12)
- Containers au design d'origine : header 34px (hamburger/recherche/titre centré/chevron vectoriels), dégradés header/body, bordure hover, grille à cellules fixes, opacité idle/active, écran verrouillé PBKDF2 dé compatible .NET, recherche inline, édition du titre au double-clic, menus hamburger/options fidèles au XAML, raccourcis clavier (Delete, Ctrl+C/X/V/Z).
- Fenêtre overlay bureau-only (TOOLWINDOW bas de z-order, ADR-010) : cachée derrière les apps, visible sur le bureau, clics conteneurs fonctionnels (vérifié).
- Dashboard Arctic Shelter : sidebar 220px (Dashboard/Containers/Defaults/Desk Settings/Snapshots/Themes/Plugins/Dynamic Island/App Settings), cartes containers, panneau Widget Customization, thèmes exacts du .NET (8 presets + 10 island).
- Gadgets redesignés : horloge FR, sysmon EN, post-it jaune, Now Playing avec pochette SMTC + barre taskbar, football avec crests ESPN, favoris radio persistés, portails dossier vivants.
- Icônes raccourcis en haute résolution : IShellItemImageFactory 256px (résolution .lnk vers la cible), downscale 128px, fallback SHGetFileInfo.

### Fidélité visuelle containers vs XAML d'origine (2026-12-13)
- Police : chargement de Segoe UI (+ Semibold) depuis C:\Windows\Fonts au démarrage (egui utilisait sa police par défaut, d'où un rendu qui ne ressemblait pas au WPF).
- Dégradés : nouveau `gradient_rounded_rect` (maillage en éventail, coins arrondis, angle du modèle respecté) à la place des bandes de rectangles verticaux/horizontaux qui produisaient du banding.
- Géométrie : coque en retrait de 7 px comme le Grid Margin="7" de ContainerControl.xaml ; contenu, header, poignée de resize et calcul de colonnes alignés sur cette coque.
- Header : suppression du trait de séparation inventé sous la barre de titre ; survol = #303030 comme le DataTrigger WPF ; icônes de header à HeaderIconSize (13 px) au lieu de 1,5×.
- Titre : FontSize = TitleFontSize du modèle (14,7 px) au lieu de ×1,3.
- Cellules d'icônes : Border Margin=4 Padding=4,2, hover #25FFFFFF rayon 6, icône Grid Margin=4,2,4,4, libellé Segoe UI 10 px centré sur la largeur de l'icône (ellipsis / 2 lignes).

### Bureau transparent + fenêtres sans chrome Windows (2026-12-13)
- **Voile gris supprimé** : `eframe::App::clear_color` renvoie désormais `[0,0,0,0]`. eframe effaçait chaque fenêtre avec `rgba(12,12,12,180)` — c'était le gris opaque par-dessus tout le bureau.
- **Overlay = calque de bureau** : `enforce_desktop_window()` (dwm.rs) retire WS_CAPTION / WS_THICKFRAME / WS_SYSMENU / MINBOX / MAXBOX, force WS_POPUP, ajoute WS_EX_TOOLWINDOW + WS_EX_NOACTIVATE et retire WS_EX_APPWINDOW. Résultat vérifié par EnumWindows : `style=0x96000000 ex=0x8000090`, rect 0,0 2560x1440 (plus de bordures à -8 px), absent de la barre des tâches et d'Alt+Tab, non activable.
- Styles réaffirmés à chaque tick de 500 ms : winit réécrit les styles de fenêtre à chaque changement d'état.
- **Île et barre Now Playing** : `enforce_tool_window()` → même traitement (vérifié : `ex=0x8000098`).
- **Dashboard** : fenêtre sans décoration avec barre de titre maison de 48 px (marque accent, « Palisades Suite », — et ✕ 46x34, drag par la barre), fond opaque peint + bordure 1 px `#222A35` comme le `Border BorderThickness=1` du XAML.
- **Style Arctic Shelter appliqué aux widgets** (`arctic_style`) : coins carrés partout (CornerRadius=0 comme le thème), boutons transparents à bordure 1 px avec survol accent `#7DD3FC` texte sombre, champs `#0B0F13`, ombres de fenêtre/menus supprimées, sélection accent 60 alpha.
- Titres de page à 28 px SemiBold, boutons « New + » en accent, logo de sidebar carré (le XAML n'a ni tuile arrondie ni radius 12).

### Profils par résolution (2026-12-17)
- Les positions de containers sont mémorisées par signature écran (`2560x1440+0+0`, format identique au .NET) : au changement de résolution/écran détecté au tick 500 ms, les positions courantes sont sauvées sous l'ancienne signature puis celles de la nouvelle sont restaurées (même logique que `SavePositionsForScreen` / `RestorePositionsForScreen`).

### Fonctionnalités 2026-12-17 (compile non testé en runtime)
- Menu contextuel tray (clic droit) : Ouvrir le dashboard / Quitter.
- Barre Now Playing masquée quand une application plein écran a le focus.
- Football : suivi d'équipes favorites (☆/★ par équipe, persisté dans settings.football_favorites, matchs favoris triés en tête).
- Version affichée dans le dashboard (sidebar + App Settings).
- ADR-012 : installateur Inno Setup pour la phase packaging.

### Fidélité menus + dashboard vs .NET (2026-12-17)
- **Menus style Kali** (`src/app/menu.rs`) : panneau #F2181E26 coins 12, bord cyan #3D00E5FF, ombre, items 30 px coins 8, survol #232D3B + bord cyan, point de coche cyan, séparateurs #2A3340, sous-menus au survol avec flèche ›, largeur mini 230/200.
- Menus réécrits avec la structure et les libellés exacts du .NET : clic droit container (Lock / Auto-Hide / Curtain Mode / Edit Properties / Duplicate / Delete Container), hamburger complet (Create shortcut, Display > Filter/Show counters/View mode/Icon size, Options, Actions, Configuration, Delete), clic droit item (Open / Open file location / Run as administrator / Copy path / Copy / Delete / Properties), clic droit widget (Rename, Show Header Bar, Lock, Pin to taskbar, Clock Settings… avec couleurs/tailles, Football Refresh now/Favorites…, Edit Properties, Delete Widget).
- Doublon du bloc d'actions de menu supprimé (les actions de menu étaient exécutées deux fois).
- Dashboard : sidebar 220 px avec icônes vectorielles, bord actif 4 px #7DD3FC, fonds #0F7DD3FC/#087DD3FC, libellés .NET (Restart Palisades…) ; page Dashboard en 2 colonnes (liste containers + widgets actifs | Widget Customization 340 px), cartes containers style XAML (rayon 12, aperçu header/body, 4 icônes, compteur, ✕), vue Simple list, bouton New + #3B82F6 avec menu Kali (Standard/SVG/Android/Folder Portal/Widgets), contrôles Arctic custom (toggle switch 36x20, checkbox 16x16, sliders piste 4 px/pouce 12x20, combo thème 180 px).
- Libellés français résiduels des pages/menus passés en anglais (langue par défaut du .NET).

### Pages dashboard + header container alignés sur le XAML (2026-12-17)
- Toutes les pages passent en cartes Arctic (rayon 8, padding 20, marge 12, titres 16 SemiBold accent) : Containers (Container Properties, Shortcuts, Android Folder Settings, Behavior, Containers, Colors avec pastilles, Application Settings, Folder Portal, Private Box, Backup & Administration), Defaults (5 cartes), Desk Settings, Snapshots (liste avec ↩/✎/✕, renommage inline), Themes Manager (liste + aperçu + apply to all/specific), Plugins Manager (2 colonnes + ajout de widgets), Dynamic Island, App Settings (Application/Performance/Discord/Backup/Updates/About).
- Header container : boutons hamburger 34x30 / recherche 30x30 / lock 30x30 / chevron 34x30, masqués (opacité 0, non cliquables) hors survol sauf AutoHide/Curtain, comme le XAML ; icônes de sous-menus 🎨 ⚙ ⚡ 🔧.
- Menu widget : sous-menu System Monitor Settings… (Show CPU/Memory), flags appliqués au gadget sysmon ; horloge 12h/24h.

### Limites connues
- Écran principal uniquement (pas de multi-écran runtime), pas d'ancrage WorkerW derrière les icônes (send_to_bottom en passthrough).
- Pochette SMTC non récupérée, crests football en URL non affichés en texture, pas de menu tray, pas d'auto-organize (filtre par type seulement), Dynamic Island sans fenêtre taskbar séparée.
