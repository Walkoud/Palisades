# Décisions (ADR)

Format : numéro, date, statut, décision, conséquences. Un ADR passé ne se réécrit pas : un nouvel ADR le remplace et le marque "remplacé par ADR-XXX".

## ADR-001 — egui natif + glow, pas de WebView (2026-12-12, accepté)

Décision : UI rendue par egui (backend glow), fenêtres Win32 natives. Pas de Tauri/WebView2, pas de wgpu.
Raison : objectif RAM < 50 Mo au repos ; WebView2 coûte nettement plus cher et ajoute une dépendance runtime.
Conséquence : thèmes et animations à reconstruire en egui ; pas de HTML/CSS.

## ADR-002 — Threads + channels, pas de Tokio (2026-12-12, accepté)

Décision : concurrence par threads OS dédiés et channels mpsc vers le thread UI.
Raison : runtime async complet = RAM et complexité inutiles pour quelques sources réseau/audio.
Conséquence : workers avec requêtes bloquantes courtes ; discipline stricte "rien de bloquant sur UI".

## ADR-003 — Fenêtres Win32 natives (pas eframe par défaut) (2026-12-12, accepté)

Décision : créer les fenêtres overlay/island via Win32 (crate windows), intégrer egui-winit dessus.
Raison : eframe impose sa fenêtre ; overlay derrière les icônes, hit-test partiel et multi-écrans exigent le contrôle Win32 total.
Conséquence : plus de code plateforme, mais comportement bureau maîtrisé.

## ADR-004 — Config JSON serde, import legacy séparé (2026-12-12, accepté)

Décision : nouveau format JSON Rust (%APPDATA%/Palisades/config.json), écriture atomique. Module import_legacy distinct qui lit l'ancien format .NET.
Raison : réutiliser la mise en page existante sans coupler le modèle Rust à PascalCase .NET.
Conséquence : mapping documenté dans docs/IMPORT.md ; secrets/chiffrés exclus de l'import (voir IMPORT.md).

## ADR-005 — Thèmes en structs Rust, pas de parseur XAML (2026-12-12, accepté)

Décision : les 8 presets deviennent des structs Theme dans core/theme.
Raison : parser XAML = sous-système entier pour un gain nul en V1.
Conséquence : import de thèmes .xaml personnalisés reporté, à ré-évaluer par ADR ultérieur.

## ADR-006 — Exe portable d'abord (2026-12-12, accepté)

Décision : livrer d'abord un exe portable unique (zip), sans installateur.
Raison : zéro dépendance, test simple ; l'installeur se décide en phase 6.
Conséquence : autostart via clé registre Run créée par l'app elle-même.

## ADR-007 — Budget perf dur : RAM repos < 50 Mo, repaint événementiel (2026-12-12, accepté)

Décision : métrique officielle = mémoire privée du processus au repos, overlay affiché, aucun gadget réseau actif. Repaint uniquement sur événement/animation explicite.
Raison : c'est la promesse produit du portage Rust.
Conséquence : règles opérationnelles dans docs/PERF.md ; toute dépendance lourde exige un ADR.

## ADR-008 — eframe plein écran principal + island dans la fenêtre overlay (2026-12-12, accepté, supersede partiellement ADR-003)

Décision : une seule fenêtre eframe/glow maximisée transparente (écran principal), Dynamic Island dessinée comme Area dans cette fenêtre. Pas d'ancrage WorkerW pour l'instant : send_to_bottom périodique quand la souris est en passthrough et le dashboard fermé, raise_to_top (topmost) à l'ouverture dashboard via tray/F9.
Raison : le viewport enfant immediate de l'island forçait un repaint continu (1,03 coeur mesuré en idle) ; l'island in-window ramène l'idle à 0,005 coeur. WorkerW reste la piste vrai bureau mais fragile, non retenue en V1.
Conséquence : mono-écran en V1 ; pas de fenêtre island épinglée taskbar séparée ; RAM mesurée 184 Mo > budget ADR-007 (voir docs/PERF.md) — < 50 Mo exigera un ADR ultérieur de rendu natif Direct2D.

## ADR-009 — rodio 0.23 Player, tray-icon, endpoints publics radio/foot (2026-12-12, accepté)

Décision : audio via rodio 0.23 (DeviceSinkBuilder::open_default_sink + Player::connect_new, DecoderBuilder::with_seekable(false) sur wrapper non-seek pour les flux réseau) ; tray via crate tray-icon (clic gauche = toggle dashboard, pas de menu muda en V1) ; radio = Radio Browser API publique, football = scoreboard ESPN public sans clé, données sous content.sbData.events (mêmes sources que le .NET d'origine).
Raison : les APIs legacy (Sink/OutputStream) n'existent plus en rodio 0.23 ; les flux radio sont non-seekables ; ESPN évite une clé API à gérer.
Conséquence : SMTC/Discord/radio restent des workers hors thread UI, mais leur validation en conditions réelles (station jouée, Discord ouvert, média en cours) reste à faire sur machine en usage.

## ADR-010 — Fenêtre bureau-only par TOOLWINDOW + bas de z-order, pas de SetParent (2026-12-12, accepté, supersede la partie ancrage d'ADR-008)

Décision : l'overlay reste une fenêtre top-level WS_EX_TOOLWINDOW, maintenue en bas de la z-order (HWND_BOTTOM toutes les 2 s) tant que le focus appartient à une autre app (GetForegroundWindow != notre PID). Dashboard, Dynamic Island et barre Now Playing sont des viewports immédiats séparés.
Raison : l'ancrage SetParent Progman/WorkerW du .NET rend la fenêtre enfant occluded pour winit/eframe (plus aucun rendu, voir ATTEMPTS.md 2026-12-12). Le bas de z-order reproduit le comportement visible : widgets cachés derrière les apps, visibles sur le bureau, souris en passthrough hors containers (vérifié par captures + lancement Spotify par double-clic dans un container).
Conséquence : pas de vraie filiation bureau ; l'island viewport immediate coûte ~0,006 coeur en idle release, acceptable.

## ADR-011 — Win+D : restauration dans logic() + recréation de surface par toggle Visible (2026-12-12, accepté)

Décision : la fenêtre overlay (TOOLWINDOW bas de z-order au-dessus de Progman) ne doit jamais rester minimisée par Win+D. App::logic() (seul chemin exécuté fenêtre minimisée/hidden) vérifie toutes les 500 ms via IsIconic et restaure overlay/island/barre ; la restauration racine enchaîne Visible(false) -> Visible(true) + Maximized + resize échelonné sur ticks séparés pour forcer la recréation de la surface GL (les SetWindowPos seuls, fusionnés par Windows, ne suffisaient pas).
Raison : Win+D minimise l'overlay ; la surface glow détruite à la minimisation ne se recrée pas toute seule à la restauration (fenêtre visible, rect correct, ui() rappelé, mais présentation transparente — vérifié par logs et captures). Le toggle Visible force la reconstruction de surface chez winit/glutin.
Conséquence : au Win+D, l'overlay réapparaît sous ~1,5 s (clignotement bref) ; le dashboard, fenêtre normale, se comporte comme une app classique.

## ADR-012 — Installateur : Inno Setup (2026-12-17, accepté)

Décision : l'installateur Windows sera un setup Inno Setup (script .iss séparé du zip portable ADR-006), installation par utilisateur dans %LOCALAPPDATA%\Programs\Palisades, raccourci menu Démarrer + bureau optionnel, autostart géré par l'app (clé Run), désinstalleur fourni.
Raison : le dépôt .NET d'origine fournit déjà Palisades.iss (Inno Setup) ; outil léger, gratuit, un seul exe d'installation, pas de MSI/WiX ni service.
Conséquence : le zip portable reste le livrable par défaut ; l'installateur est construit en phase packaging à partir de target/release/palisades.exe, après rebuild release du binaire.

## ADR-013 — Menu shell natif sur thread worker STA (2026-12-18, accepté)

Décision : le menu contextuel natif de l'Explorateur est servi par `platform/shellmenu.rs` : thread worker éphémère, CoInitializeEx STA, SHParseDisplayName/SHBindToParent/GetUIObjectOf/CreateViewObject, IContextMenu2/3 rappelés via WndProc d'une fenêtre hôte WS_POPUP cachée, TrackPopupMenuEx (TPM_RETURNCMD) et InvokeCommand. Le résultat (verbe « delete ») revient au thread UI par mpsc.
Raison : TrackPopupMenuEx est bloquant ; l'exécuter sur le thread egui gèlerait l'overlay. Le .NET faisait pareil via Dispatcher.BeginInvoke + HwndSource.
Conséquence : une seule feature Cargo ajoutée (`Win32_System_LibraryLoader`) ; le menu natif est modal pour le worker uniquement, auto-fermeture 5 s par WM_TIMER.

## ADR-014 — Watcher du bureau sans polling (2026-12-18, accepté)

Décision : l'auto-organisation écoute le bureau via FindFirstChangeNotificationW + WaitForSingleObject(INFINITE) sur un thread dédié, puis debounce 1,2 s et diff de la liste du dossier ; aucun timer ni boucle de polling.
Raison : règle docs/PERF.md (pas de polling, CPU frugal) ; cohérent avec le worker SMTC bloquant sur canal mpsc.
Conséquence : les événements arrivent au thread UI par mpsc et l'ajout au container se fait dans poll_channels.

## ADR-015 — Immunité Win+D par sous-classement WndProc (2026-12-18, accepté, remplace le repli d'ADR-011)

Décision : les fenêtres overlay/island/barre sont sous-classées (`GWLP_WNDPROC` → `no_minimize_proc`) pour refuser WM_SYSCOMMAND SC_MINIMIZE, réécrire le WINDOWPOS de minimisation (-32000) vers le dernier rect normal et avaler WM_SIZE(SIZE_MINIMIZED) sans le transmettre à winit. Le mécanisme Visible(false)/Visible(true)/Maximized d'ADR-011 reste en filet de sécurité si le hook échoue.
Raison : Win+D minimise toutes les fenêtres top-level via ShowWindow(SW_MINIMIZE), ce qui détruisait la surface glow et faisait disparaître l'overlay ~1,5 s. Bloquer la minimisation avant winit garde la surface GL intacte et l'overlay visible sur le bureau.
Conséquence : le sous-classement doit être installé après création de chaque fenêtre (fenêtre overlay + viewports immédiats) ; ne pas passer par SetParent (ADR-010).

## ADR-016 — Overlay dans un viewport enfant transparent + hôte 1x1, WS_EX_LAYERED précoce (2026-12-18, accepté)

Décision : le rendu de l'overlay se fait dans un viewport immédiat enfant transparent (`Palisades Overlay`, plein écran) ; le viewport racine eframe/glow devient une fenêtre hôte 1x1 sans contenu (`Palisades Host`). La fenêtre overlay reçoit `WS_EX_LAYERED` dès sa création (`ViewportBuilder::with_mouse_passthrough(true)` → winit pose `WS_EX_LAYERED | WS_EX_TRANSPARENT` avant la surface GL), puis `enforce_desktop_window` retire `WS_EX_TRANSPARENT` et appelle `SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA)` avant le premier swap. La géométrie des viewports enfants vient de `dwm::screen_size()` / `pixels_per_point`.
Raison : sur AMD/Windows, le driver présente OpenGL via DXGI (triple buffering/HDR) et ignore l'alpha → fond noir opaque ; le chemin bitblt/layered n'est choisi que si `WS_EX_LAYERED` existe avant la création de la surface (GLFW #2731, SDL #15751). Le viewport racine eframe restait noir opaque même avec `clear_color` alpha 0.
Conséquence : l'hôte 1x1 ne couvre rien ; les commandes de viewport (Visible/Maximized) doivent cibler `overlay_id()` via `send_viewport_cmd_to` ; `set_mouse_passthrough` ne doit plus retirer `WS_EX_LAYERED` ; le clic-traversant reste géré par `WM_NCHITTEST` → `HTTRANSPARENT`.

## ADR-018 — Config Football héritée normalisée + panneau Island piloté par la hauteur du widget (2026-12-19, accepté)

Décision : au chargement (`PalisadesApp::build`), le `custom` du gadget Football est normalisé en objet JSON si la config .NET l'a laissé sous forme de chaîne JSON ; la lecture des réglages Football passe par un accès insensible à la casse (PascalCase .NET / snake_case Rust) avec les défauts .NET. Les `Teams` héritées sont migrées une seule fois vers `settings.football_favorites` / `football_favorite_leagues` puis vidées. La hauteur du viewport Island étendu est calculée à partir de la hauteur réglable du widget courant (`island_widget_heights`) + le chrome du panneau (sélecteur, header, contrôles média, poignée), comme le `SizeToContent` .NET, au lieu d'une hauteur fixe.
Raison : le fichier `%APPDATA%\Palisades\config.json` .NET réel contient une chaîne JSON pour Football et des clés PascalCase ; le widget doit fonctionner sans reconfiguration manuelle. Le panneau Island doit s'adapter aux widgets sans rogner le contenu.
Conséquence : `custom_set` écrit toujours dans un objet ; les tests `football_config_parses_legacy_string_and_dates` couvrent la chaîne héritée et le parsing de dates ISO UTC.

## ADR-017 — Dialogues fichiers Windows natifs + icône logo (2026-12-19, accepté)

Décision : les boutons « Choose export/import file... », « Backup Configuration » et « Restore Configuration » ouvrent les dialogues natifs Windows via `GetOpenFileNameW` / `GetSaveFileNameW` (`src/platform/dialogs.rs`, filtre JSON, nom par défaut `Palisades_config_YYYYMMDD.json`, `OFN_NOCHANGEDIR`). Le champ chemin reste éditable et les boutons Export/Import config JSON existants sont conservés. L'icône de fenêtre des 5 viewports et l'icône tray proviennent de `assets/logo.png` (décodé via `image`, feature jpeg+png déjà présente ; tray redimensionné en 32×32).
Raison : comportement attendu par l'utilisateur (« choose file » Windows), pas de nouvelle dépendance : seule la feature `Win32_UI_Controls_Dialogs` est ajoutée au crate `windows` déjà utilisé (même version, même coût binaire marginal).
Conséquence : les chemins manuels restent utilisables (tests/headless) ; l'UI reste 100 % anglaise, y compris les titres des dialogues. Un test headless ne doit jamais passer par les vrais dialogues (bloquants).

## ADR-019 - Presse-papiers texte sans dépendance arboard (2026-12-20, accepté)

Décision : eframe est compilé sans la feature `clipboard` (`default-features = false`, `NativeOptions.clipboard_shortcuts = false`) ; `raw_input_hook` traduit Ctrl+C/X/V en `Event::Copy/Cut/Paste(texte)` en lisant le presse-papiers Windows (`shell::clipboard_get_text`, `CF_UNICODETEXT`) et `output_hook` réécrit les `OutputCommand::CopyText` via `shell::clipboard_set_text`. Les menus contextuels Cut/Copy/Paste/Select All sont ajoutés par `src/app/textedit.rs` sur tous les champs texte hors mots de passe.
Raison : arboard n'est pas disponible offline et une dépendance presse-papiers supplémentaire n'est pas justifiée ; le presse-papiers Win32 est déjà utilisé pour la copie de fichiers (`CF_HDROP`).
Conséquence : Ctrl+V est intercepté avant egui, donc les champs désactivés/mots de passe doivent rester hors du hook ou ignorer l'événement ; les tests headless ne touchent jamais au vrai presse-papiers (seule la traduction C/X est vérifiée). Les viewports immédiats (overlay, dashboard, Island, barre Now Playing) n'appellent pas `raw_input_hook`/`output_hook` dans eframe 0.38 : la même traduction est appliquée dans `clipboard_bridge_begin`/`clipboard_bridge_end` autour de chaque passe immédiate (et `clipboard_get_text` retombe sur `CF_TEXT` puis le premier chemin `CF_HDROP`).

## ADR-020 - Aperçu des snapshots sans capture d'écran système (2026-12-20, accepté, remplacé par ADR-048)

Décision : un snapshot stocke la taille d'écran (`screen_w`/`screen_h`, défauts 1920×1080) et la page Snapshots dessine une miniature schématique 110×66 (écran, containers, gadgets, barre des tâches stylisée) ; un clic ouvre un aperçu agrandi modal (Échap ou clic pour fermer).
Raison : respecter la règle « ne jamais capturer l'écran de l'utilisateur » tout en rendant les snapshots lisibles ; aucune image système n'est stockée ni affichée.
Conséquence : l'aperçu est indicatif (positions/tailles/couleurs, pas le contenu réel des fenêtres) ; les anciens snapshots sans dimensions utilisent 1920×1080. Depuis la partie 57, `screen_w`/`screen_h` sont enregistrés en taille logique (pixels / `pixels_per_point`) et l'aperçu dessine aussi les tuiles Android, curtains et dégradés.

## ADR-021 - Z-order déterministe, pause plein écran, options bureau et champs Football custom (2026-12-20, accepté)

Décision : les containers normaux sont rendus dans la couche egui `Order::Middle` (toujours au-dessus des tuiles Android et des icônes du bureau en `Order::Background`), les gadgets et le panneau Android restant en `Foreground`. Les icônes du bureau déjà placées conservent leur case même sous un container ; seules les nouvelles icônes évitent les zones occupées. La pause plein écran (`Settings.pause_when_fullscreen`, défaut false) est surveillée toutes les 2 s dans `App::logic` via `foreground_is_fullscreen()` avec un état `auto_suspended` distinct de la pause manuelle tray. L'ouverture en 1 clic (`Settings.desktop_single_click`, défaut false) lance l'icône au relâchement si elle n'a pas été déplacée. Le titre Android a un champ `android_title_lines` (0 = auto depuis `android_title_two_line`, sinon 1..3). Les champs Football custom (`TeamNameFormat`, `*Color`, `*FontSize`) sont stockés dans le JSON `custom` du gadget en clés PascalCase compatibles .NET, vide/0 = défaut du thème.

Raison : l'ordre des couches egui persiste selon l'historique de création des Areas (un container pouvait passer sous une tuile Android) ; `Order::Middle` rend l'ordre indépendant de l'historique. La pause plein écran doit fonctionner même quand `ui()` sort tôt en mode suspendu, donc vivre dans `logic()`. Les champs Football additionnels restent dans `custom` pour rester compatibles avec la config .NET existante sans changer le schéma `config.json`.

Conséquence : ne pas remettre les containers en `Order::Background` ; les nouveaux tests headless vérifient `ctx.layer_id_at` (container au-dessus de la tuile, panneau Android en Foreground) et la stabilité des icônes du bureau. Les snapshots utilisent `self.ui_ppp` mis à jour chaque frame.

## ADR-022 - Single-click par cible, lignes des raccourcis Android, logos Football et scoreboards mensuels (2026-12-20, accepté ; précise ADR-021)

Décision : l'ouverture en 1 clic est configurable séparément pour l'overlay (`Settings.desktop_single_click`) et pour les containers (`Settings.containers_single_click`, défaut false). Le réglage containers s'applique aux raccourcis des containers classiques, curtains et du panneau Android Folder et surcharge le `open_on_double_click` par container ; les deux options peuvent être activées indépendamment (aucune, overlay seul, containers seuls, les deux). Le nombre de lignes 1/2/3 s'applique aux noms des raccourcis dans le panneau Android (`Container.android_shortcut_lines`, 0 = auto via `two_line_shortcuts`) et plus au titre, qui garde `android_title_two_line` (1 ou 2 lignes comme le .NET). `FootballConfig.logo_size` (`LogoSize`, 0 = auto) règle la taille des écussons classic (18 px par défaut) et dark (28 px par défaut), multipliée par `card_scale`, avec hauteur de ligne/carte étendue. Le worker Football fusionne le scoreboard CDN avec les scoreboards mensuels `site.web.api` (`?dates=YYYYMM`) du mois précédent au mois +2, cache 12 h, dédupliqués par ligue/id (CDN prioritaire), et efface les scores des événements `pre`.

Raison : le CDN ESPN ne renvoie qu'une fenêtre étroite (souvent la journée), donc les matchs finis récents et les matchs futurs n'apparaissaient jamais ; le .NET fusionne déjà les mois web.api. Les utilisateurs veulent pouvoir activer le 1 clic uniquement sur les containers ou uniquement sur le bureau, et régler la taille des logos.

Conséquence : ne pas revenir au seul endpoint CDN ; `FootballState.loading` pilote l'animation continue du bouton actualiser (repaint chaque frame tant que la requête tourne). Les champs `android_title_lines` éventuellement écrits par la version précédente sont ignorés (serde) au profit de `android_shortcut_lines`.

## ADR-023 - Popup Post-it en Area Tooltip, Android Folder 96×96 normalisé, gaps et couleurs Football (2026-12-20, accepté ; précise ADR-021/022)

Décision : le popup de couleurs du Post-it est rendu dans une `egui::Area` dédiée en `Order::Tooltip` positionnée en coordonnées écran, avec fermeture sur clic d'une couleur, appui hors popup/boutons (`any_pressed`) ou Échap ; il n'est plus rogné par le clip du gadget. La création d'un Android Folder force toujours `width = height = 96`, centré sur le clic ou le rectangle tracé, et les dossiers Android chargés avec une taille > 160 px sont recentrés et ramenés à 96×96 au démarrage. `FootballConfig` gagne `live_color` (`LiveColor`) et les espacements `row_gap` (`RowGap`, défaut 8), `card_gap` (`CardGap`, défaut 6), `line_gap` (`LineGap`, défaut 0), `vs_gap` (`VsGap`, défaut 0), `team_gap` (`TeamGap`, défaut 4) et `date_gap` (`DateGap`, défaut 4), multipliés par `card_scale`. `FootballState.spin_until` garantit une rotation minimale de 700 ms du bouton actualiser et le clic demande immédiatement un repaint.

Raison : les popups du Post-it pouvaient être rognés par le cadre de la note et semblaient se fermer aussitôt ; les dossiers Android créés depuis le bureau prenaient la taille par défaut du container (420×320) au lieu de la tuile 96×96 du .NET ; le bouton actualiser ne tournait pas car aucun repaint n'était demandé avant la fin de la requête (réponse souvent plus rapide que le tick de secours 1 s). L'utilisateur demande aussi la couleur des matchs passés et le réglage des espacements (lignes, vs, etc.).

Conséquence : les clés custom Football restent en PascalCase dans `gadget.custom` (compatibilité .NET) ; les valeurs par défaut des gaps reproduisent la géométrie existante.

## ADR-024 - Post-it multi-notes, Folder Portal Android, gaps négatifs, recherche dashboard et sélection rectangle des raccourcis (2026-12-20, accepté ; précise ADR-023)

Décision : le menu du Post-it n'est plus réécrit par les autres gadgets Post-it de la même frame (mise à jour seulement si l'état local appartient au gadget courant) et le toggle A/☰ est rendu idempotent par frame via `cumulative_frame_nr()` stocké en data temporaire. Un Folder Portal (`folder_portal_path` non vide) est prioritaire sur les raccourcis stockés, pour les conteneurs classiques comme pour les Android Folders (panneau et mini-grille de la tuile), avec cache 10 s. Les gaps Football acceptent des valeurs négatives (bornes -64..64, -32..32, -40..40) et les hauteurs/positions de lignes et cartes sont bornées pour rester dessinables. Les conteneurs classiques gagnent `shortcut_lines` (0 = auto depuis `two_line_shortcuts`, sinon 1..3) utilisé par `draw_item_cell` (hauteur 16/30/44 px, wrap + ellipsis). Le dashboard ajoute une recherche indexée statique (`DASH_SEARCH_INDEX`) avec portée All / This page, résultat cliquable qui change de page et demande le scroll vers la carte (`dash_scroll_target` consommé par `card_title`). La sélection multiple de raccourcis se fait par marquee dans le corps d'un conteneur ou la grille du panneau Android (`container_rect_sel`, rectangles de cellules enregistrés chaque frame) et le drag déplace la sélection vers un autre conteneur (ajout/retrait) ou le bureau (copie/création de raccourci `.lnk`/`.url` via `IShellLinkW`, position enregistrée). Quand un conteneur contient des raccourcis, seul son header le déplace.

Raison : plusieurs Post-it sur le bureau écrasaient mutuellement `postit_menu` ; l'utilisateur veut le Folder Portal sur les Android Folders existants (souvent avec raccourcis déjà stockés), des gaps négatifs pour resserrer les cartes Football, le réglage des lignes classiques comme sur Android, une recherche globale ou limitée à la page, et la sélection/déplacement multiple des raccourcis comme dans `ContainerControl.xaml.cs` (.NET).

Conséquence : ne pas remettre `shortcuts.is_empty()` dans la détection Folder Portal ; les tests headless ne déposent jamais de raccourci sur le vrai bureau (création `.lnk` testée dans un dossier temporaire) ; les index de sélection sont vidés à la suppression d'un conteneur ou d'un raccourci.

## ADR-025 - Post-it sélection redimensionnable, Android Folder Details/menu/recherche/auto-close, Suppr global, drag Android et recherche page en haut (2026-12-20, accepté ; précise ADR-024)

Décision : le Post-it mémorise la dernière sélection du TextEdit dans `ctx.data` (clé `text_id`) pour que A+/A- redimensionne le texte sélectionné même quand le clic sur la barre fait perdre le focus au champ ; la barre reste complète (A+/A- inclus) sur les notes étroites en resserrant boutons et pastilles. Le panneau Android réutilise `view_mode` (`Icons` / `Details` ligne par ligne) et le réglage dashboard « View mode », affiche un bouton hamburger et une loupe dans son bandeau même sans titre, réutilise `filter_pattern`/`filter_enabled`/`search_open` pour la recherche inline et `auto_hide`/`auto_hide_delay_ms` pour fermer le panneau après inactivité (délai 0 = 1000 ms). Le panneau Android ouvert est modal pour `desktop_pointer` (aucun rectangle bureau dessiné pendant un drag d'éléments). La touche Suppr passe par `delete_selected_shortcuts` (multi-sélection `container_selected` ou `selected_item`, y compris portails via corbeille), puis les icônes bureau, puis `overlay_sel_container` (conteneur/dossier Android sélectionné au clic sur l'overlay). `recycle_path` tente la corbeille Windows puis retire le fichier/dossier en repli. Le dashboard sépare la recherche globale « All pages » (sidebar, navigation vers la carte) de la recherche locale « Search this page » placée en haut de la page, qui filtre les cartes via `dash_matching_sections` et `arctic_card_if` (temp data `dash_visible_sections`).

Raison : les boutons A+/A- étaient masqués sous 250 px (largeur par défaut 260) et la sélection était perdue au clic sur la barre ; l'utilisateur veut un affichage ligne par ligne et les contrôles hamburger/loupe dans l'Android Folder, la suppression au clavier partout, pas de rectangle de bureau pendant le drag Android, une fermeture automatique après inactivité et la recherche de page en haut qui masque les réglages sans rapport.

Conséquence : la recherche locale ne remplace plus la navigation de la sidebar ; `dash_page_search` est vidé au changement de page ; les tests headless ne suppriment que des éléments de config/temp et ne touchent pas au vrai bureau.

## ADR-026 - Resize classique accumulé, corbeille overlay, Duplicate without shortcuts et contrôles de header par conteneur (2026-12-20, accepté ; précise ADR-025)

Décision : le resize des conteneurs classiques mémorise l'origine du drag (esize_origin : largeur, hauteur, curseur au press) et calcule la cible depuis origine + delta total avant snap_to_icon_grid, au lieu de resnapper la taille courante avec le delta par frame (qui bloquait la taille quand la souris avançait par petits pas). Le resize n'est plus conditionné à show_resize_handle (qui ne contrôle que l'affichage du grip, avec settings.show_desktop_resize_handle). La corbeille de l'overlay est une icône virtuelle ajoutée en tête de desktop_icons quand config.defaults.show_recycle_bin est vrai (même source que MainViewModel.ShowRecycleBin du .NET), avec le chemin shell:::{645FF040-5081-101B-9F08-00AA002F954E} ; elle est ignorée par la suppression, le renommage, le cut/copy et le dépôt dans un conteneur. ContainerMenuAction::DuplicateWithoutShortcuts clone le conteneur sans shortcuts ni encrypted_shortcuts (menu contextuel overlay et dashboard). Container gagne show_hamburger, show_search et show_collapse_button (serde default true) utilisés par le header classique et le bandeau du panneau Android ; show_resize_handle passe aussi à true par défaut (comme le .NET). Le contour visuel overlay_sel_container est retiré, l'état restant utilisé pour la touche Suppr.

Raison : l'aimant sur la grille d'icônes par frame rendait le redimensionnement des conteneurs normaux inutilisable (seuls les curtains, continus, fonctionnaient) ; l'utilisateur veut pouvoir afficher la corbeille sur l'overlay, dupliquer un conteneur sans ses raccourcis, masquer les boutons du header par conteneur et ne plus voir de cadre de sélection autour d'un conteneur.

Conséquence : pas de changement de schéma config obligatoire (champs serde default true) ; les tests headless vérifient le resize en petits pas, la duplication sans raccourcis, le masquage des boutons et l'icône corbeille sans toucher au vrai bureau.
## ADR-027 - Resize par bords des conteneurs classiques, idle close classique et recherche de page Strict + navigation avec surbrillance (2026-12-20, accepté ; précise ADR-026)

Décision : les conteneurs classiques gagnent des bandes de resize de 6 px sur les quatre bords (comme les curtains) en plus du coin bas-droit ; au survol/drag, le bord est surligné en bleu accent et le curseur change (ResizeHorizontal / ResizeVertical / ResizeNwSe). Le resize est continu (clamp 160x120, plus de snap sur la grille d'icônes) et utilise toujours esize_origin (x0, y0, w0, h0, curseur au press) avec un ResizeEdge ; les bords gauche et haut déplacent X/Y (size_x_shift/size_y_shift). L'auto-hide des conteneurs classiques applique la même logique d'inactivité que l'Android Folder : toute activité (mouvement, clic, scroll, événement clavier) repousse la minuterie uto_hide_leave, et sans activité pendant uto_hide_delay_ms (0 = 1000 ms) le conteneur se replie et reste supprimé tant que la souris est encore dessus (container_suppressed). Les libellés dashboard deviennent « Auto-close when idle (or on mouse leave) » / « Idle close delay (ms, 0 = 1000) ». La recherche de page du dashboard a un mode dash_page_strict : chaque mot de la requête doit apparaître dans le titre de la carte ou le libellé du réglage (sans les mots-clés) ; le mode large garde la recherche par sous-chaîne dans titre/libellé/mots-clés. Les cartes Snapshots, Themes Manager et Plugins Manager sont maintenant filtrées aussi (rctic_card_named). Les résultats de la page sont navigables avec ◀ / ▶ et un compteur 1/5, 2/5... : chaque clic pose dash_scroll_target (scroll centré sur la carte) et dash_highlight_section ; rctic_card lit dash_highlight_card (titre, elapsed) et peint une surbrillance bleue pulsée pendant 2 s (repaint continu).

Raison : l'utilisateur ne voyait pas où attraper un conteneur normal (grip masqué par show_desktop_resize_handle=false, pas de bords comme les curtains) et le snap par grille rendait le resize peu réactif ; il ne trouvait pas l'idle time close des conteneurs classiques et voulait une recherche de page stricte avec navigation vers chaque résultat et mise en évidence animée.

Conséquence : les tests headless couvrent le resize par coin et par bord gauche, la fermeture après inactivité d'un conteneur classique, le mode strict et la surbrillance ; aucune dépendance nouvelle.
## ADR-028 - Surbrillance du libellé exact d'un réglage et idle close 0 = immédiat (2026-12-20, accepté ; précise ADR-027)

Décision : la navigation de la recherche de page du dashboard s'appuie sur dash_matching_entries (une entrée = une ligne DASH_SEARCH_INDEX, donc un réglage précis) et non plus sur les sections uniques ; dash_matching_sections_mode en dérive pour le filtrage des cartes. Chaque clic ◀ / ▶ pose dash_scroll_label + dash_highlight_label (section, libellé, instant) et sélectionne au besoin un conteneur compatible (dash_ensure_section pour Android Folder / SVG). Après le rendu de la page, dash_text_rect_in_shapes relit les shapes peintes dans la couche du ScrollArea depuis le début de la page, repère le titre de la carte puis le texte du libellé (correspondance exacte ou par inclusion), scrolle sur ce rectangle et peint une surbrillance bleue pulsée autour du seul libellé pendant ~2 s. La surbrillance de carte entière (dash_highlight_card) est supprimée. Le délai d'auto-fermeture uto_hide_delay_ms à 0 vaut 0 ms (et non plus 1000 ms) pour les conteneurs classiques comme pour le panneau Android : la fermeture se déclenche dès qu'une frame ne contient aucune activité (mouvement, clic, scroll, clavier), l'activité de la frame courante empêchant la fermeture à délai nul.

Raison : l'utilisateur trouvait que la surbrillance d'une sous-catégorie entière ne montrait pas l'endroit précis, et que le délai 0 mettait encore du temps à fermer un conteneur normal.

Conséquence : le test headless vérifie que le libellé exact est retrouvé dans les shapes (dash_scroll_label consommé) et que le délai 0 ferme dès la frame sans activité ; aucune dépendance nouvelle.
## ADR-029 - Auto-close des conteneurs classiques : maintien au survol, fermeture à la sortie (2026-12-20, accepté ; précise ADR-027/028)

Décision : pour les conteneurs classiques avec uto_hide, le survol ouvre le conteneur et le garde ouvert tant que la souris est dans sa zone, sans minuterie d'inactivité pendant le survol ; quand la souris quitte la zone, le repli se déclenche après uto_hide_delay_ms (0 = immédiat). Le panneau Android Folder conserve sa fermeture par inactivité (activité = mouvement/clic/scroll/clavier, délai 0 = fermeture dès la frame sans activité). Le libellé dashboard devient « Auto-close when idle (when mouse leaves) ».

Raison : la fermeture par inactivité pendant le survol repliait le conteneur « Médias » aussitôt ouvert alors que la souris était dessus.

Conséquence : le test headless vérifie l'ouverture au survol, le maintien sans mouvement et le repli immédiat à la sortie avec délai 0.
## ADR-030 - Délai idle close exact et conteneur sélectionné visible dans le dashboard (2026-12-20, accepté ; précise ADR-029)

Décision : les cartes Behavior (conteneurs classiques) et Android Folder Settings affichent « Container: <nom> » du conteneur sélectionné et un champ DragValue « Exact delay » (0..10000 ms, suffixe ms) en plus du slider, pour régler précisément uto_hide_delay_ms. Le comportement de fermeture reste : conteneur classique ouvert tant que la souris est dessus, repli après le délai quand elle sort (0 = immédiat) ; panneau Android par inactivité.

Raison : l'utilisateur a réglé 3000 ms sur un autre conteneur que « Médias » (le dashboard gardait la sélection précédente hors écran) et le slider ne permettait pas une valeur exacte.

Conséquence : un test headless vérifie qu'avec 3000 ms le conteneur reste ouvert après la sortie puis se replie après l'écoulement du délai.
## ADR-031 - Sélecteur de conteneur fixe en haut de la page Containers (2026-12-20, accepté ; précise ADR-030)

Décision : sur la page Containers du dashboard, un ComboBox « Editing container » est placé au-dessus de la barre de recherche, hors de la zone de défilement, et liste tous les conteneurs. Il reflète et modifie selected_container en permanence, y compris quand les cartes Behavior / Android Folder Settings sont visibles.

Raison : l'utilisateur réglait le délai sur un Android Folder (« Salut cv tu vas bien », carte « Auto-close panel when idle ») en croyant modifier le conteneur classique « Médias » (resté à 0 ms), car le sélecteur d'origine était en haut de la carte Container Properties et sortait de l'écran au défilement.

Conséquence : aucune nouvelle dépendance ; les cartes Behavior et Android Folder Settings gardent aussi « Container: <nom> » et le champ Exact delay.
## ADR-032 - Recherche de page filtrée selon le type du conteneur sélectionné (2026-12-20, accepté ; précise ADR-028)

Décision : dash_matching_entries reçoit llow_android et llow_svg dérivés du conteneur sélectionné ; les entrées des cartes conditionnelles « Android Folder Settings », « Android Folder Appearance » et « Configure SVG Buttons » sont ignorées quand le conteneur sélectionné n'est pas respectivement un Android Folder ou un SVG Button Container. Le filtrage des cartes (dash_visible_sections) et la navigation 1/5 utilisent la même liste filtrée.

Raison : avec « Médias » sélectionné via Edit Properties, la recherche « idle » affichait Android Folder Settings et la navigation basculait sur un Android Folder à cause de dash_ensure_section, alors que cette carte n'existe pas pour un conteneur classique.

Conséquence : test headless vérifiant « idle » sur conteneur classique (Behavior seul) puis sur Android Folder (Android Folder Settings présent).
## ADR-033 - Dynamic Island : parité .NET complète + verre liquide / acrylique et ressort inspirés Wacisland (2026-12-20, accepté)

Décision : reproduire dans le Rust toutes les options et comportements Dynamic Island de l'ancien .NET (thèmes, 7 placements dont Custom, Length/Max width, Roundness 8..32, Opacity 20..100, Pin in front of taskbar + masquage plein écran, Expand upwards, Hover open/close, Expand/Fade, liste ordonnée des widgets avec Edit/▲/▼/✕/Height/Add, portails conteneurs Grid/Compact/List/Details + labels/icônes/colonnes/spacing/opacité, menus clic droit Unpin/Portal settings, drag libre, sélection persistée). En plus, reprendre de Wacisland (repo GEORGEWWWU/Wacisland, concepts uniquement, aucune dépendance) : choix de matériau Solid/Acrylic/Liquid Glass, flou réel du bureau via SetWindowCompositionAttribute (ACCENT_ENABLE_ACRYLICBLURBEHIND) sur la fenêtre Island, rendu verre en egui (fond peu opaque, reflet haut, ombre basse, dispersion cyan/magenta, biseau/refraction, spéculaire + point de lumière, brillance au survol) et animation d'expand par ressort amorti analytique (Spring stiffness 160..460, Spring bounce 0..40, dépassement puis retour).

Raison : l'utilisateur veut toutes les options de l'ancien Dynamic Island sur le Rust et demande explicitement de reprendre les animations, le blur et le liquid glass de Wacisland. Wacisland utilise D3D11 + Direct2D + shader HLSL ; le projet est en egui/glow et interdit toute nouvelle dépendance sans ADR, donc le rendu verre est approché en egui et le flou passe par l'API Windows déjà liée (user32 SetWindowCompositionAttribute via GetProcAddress), sans shader ni crate supplémentaire.

Conséquence : nouveaux réglages persistés dans Settings (island_material, island_glass_bg_opacity, island_glass_specular, island_glass_refraction, island_glass_magnify, island_blur_strength, island_spring_stiffness, island_spring_bounce) avec valeurs par défaut et bornage identiques aux constantes Wacisland ; tests headless et test de ressort (dépassement avec bounce, aucun avec bounce 0) ; 88 tests verts.

## ADR-034 - Verre, blur et thèmes appliqués à toute l'interface (2026-12-20, accepté ; précise ADR-033)

Décision : ajouter un matériau global (Settings.ui_material + ui_glass_*) et un override par conteneur (Container.material, vide = global) avec rendu partagé dans core/glass.rs (paint_glass) : Solid = aplat, Acrylic = fond dépoli adouci + reflet + liseré, Liquid Glass = fond de verre, reflet haut, ombre basse, dispersion cyan/magenta, biseau, spéculaire, point de lumière, brillance au survol. Le matériau s'applique aux conteneurs, dossiers/panneaux Android, gadgets, barre Now Playing, dashboard (fond + cartes), menus contextuels ; les fenêtres dédiées (Island, Now Playing, Dashboard) reçoivent en plus le flou acrylique OS via SetWindowCompositionAttribute. Le style actif est exposé par des atomiques dans core/glass.rs pour les fonctions libres (cartes, menus). Ajout de 5 thèmes verre dans theme::presets() (Liquid Glass, Acrylic, Aurora Glass, Neon Glass, Frosted Blur) avec theme::material_for qui règle automatiquement le matériau lors de l'application (Themes Manager ou combo Theme d'un conteneur).

Raison : l'utilisateur veut les thèmes, le blur et le liquid glass « pour tout et n'importe quoi », pas seulement l'îlot. Aucune nouvelle dépendance : peinture egui + API Windows déjà liée.

Conséquence : réglages persistés rétrocompatibles (serde defaults), bornage identique à Wacisland, test headless glass_material_and_themes_apply_everywhere_headless, 89 tests verts.

## ADR-035 - Android Folder : thème et matériau verre dédiés (2026-12-20, accepté ; précise ADR-034)

Décision : la carte Android Folder Appearance reçoit ses propres combos Theme et Material (Inherit global / Solid / Acrylic / Liquid Glass). Choisir un thème met aussi à jour android_panel_background_color et android_panel_gradient_end_color ; le matériau s'applique à la tuile fermée et au panneau ouvert via core/glass.rs. Le style de fond Blur force le rendu verre même quand le matériau global est Solid. Le combo Material de la carte Colors reste disponible pour tous les conteneurs.

Raison : l'utilisateur a demandé explicitement si l'Android Folder avait aussi les thèmes et le blur/verre.

Conséquence : test headless étendu (Android Folder en Liquid Glass rendu dans Containers), 89 tests verts.

## ADR-036 - Verre et thèmes verre : options ajoutées, jamais imposées (2026-12-20, accepté ; précise ADR-034/035)

Décision : le matériau global ui_material par défaut est Solid ; l'îlot garde son propre défaut Liquid Glass (demandé pour la Dynamic Island). Les thèmes verre restent dans la liste des thèmes mais n'appliquent plus automatiquement de matériau (ni global ni par conteneur) ; le matériau se règle explicitement via Global Theme, le combo Material d'un conteneur ou d'Android Folder Appearance. Le style de backdrop Blur n'impose plus le verre. L'état actif partagé de core/glass.rs passe en thread_local pour éviter les courses entre tests headless.

Raison : l'utilisateur voulait seulement que les options soient ajoutées, pas que le thème verre soit appliqué partout par défaut.

Conséquence : apparence d'origine conservée tant que l'utilisateur ne choisit rien, test vérifiant le défaut Solid, 89 tests verts.

## ADR-037 - Migration unique retour à Solid (2026-12-20, accepté ; précise ADR-036)

Décision : ajouter Settings.ui_glass_migrated (défaut false). Au chargement, si le flag est false, ui_material est remis à Solid puis le flag passe à true et la config est marquée modifiée. La build précédente avait enregistré ui_material = Liquid Glass par défaut, ce qui laissait le verre actif sur conteneurs, Android Folder, gadgets, dashboard et menus même après changement du défaut. Une fois le flag à true, le choix explicite de l'utilisateur (Solid/Acrylic/Liquid Glass) est conservé.

Raison : l'utilisateur voyait encore le verre partout et voulait retrouver l'apparence d'avant ; l'îlot conserve son matériau verre demandé séparément.

Conséquence : test de migration ajouté, 89 tests verts.

## ADR-038 - Dynamic Island : matériau Solid par défaut et migration (2026-12-20, accepté ; précise ADR-036)

Décision : island_material par défaut = Solid (l'îlot suit le thème choisi, ex. AMOLED = noir opaque). Ajout Settings.island_glass_migrated (défaut false) : au chargement, si false, island_material est remis à Solid, le flag passe à true et la config est marquée modifiée. L'option Material (Solid/Acrylic/Liquid Glass) et les réglages verre restent dans la page Dynamic Island ; une fois le flag à true, le choix explicite de l'utilisateur est conservé.

Raison : l'utilisateur avait le thème AMOLED mais voyait l'îlot en verre/acrylique à cause du défaut Liquid Glass enregistré par la build précédente.

Conséquence : défaut et migration testés, 89 tests verts.

## ADR-039 - Dynamic Island : Bottom* vers le haut, molette globale, port CPU du shader Liquid Glass Wacisland (2026-12-20, accepté)

Décision : (1) pour les placements BottomCenter/BottomLeft/BottomRight, l'îlot déplié utilise layout_up = expand_up || placement.starts_with("Bottom") : la pastille compacte reste en bas, le panneau et les widgets s'affichent au-dessus, la fenêtre grandit vers le haut (même géométrie ancrée bas). (2) La molette est aussi captée par le hook souris global (WM_MOUSEWHEEL -> compteur atomique) et consommée quand le curseur est sur la fenêtre îlot, en repli des événements egui, pour changer de widget sans focus. (3) Liquid Glass et Acrylic ne sont plus peints en aplats : capture GDI (BitBlt) de la région du bureau derrière la fenêtre îlot, fenêtre exclue des captures via SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE), puis port CPU du shader src/gfx/liquid_glass.hlsl de Wacisland dans core/liquid.rs (SDF rounded, bevel_slope, réfraction Snell ETA 1.56, dispersion, magnification, overlay teinte, spéculaire vertical, rim + hairline, coverage alpha) rendu en texture egui. Acrylic = flou box 2 passes (Blur strength 4..36) + teinte thème + coins arrondis. Repli sur le rendu peint si runtime=false (tests) ou capture indisponible.

Raison : l'utilisateur a signalé que Bottom Center plaçait les widgets en haut, que le scroll molette ne marchait pas, et que le rendu verre ne ressemblait pas au code Wacisland.

Conséquence : aucune dépendance nouvelle (GDI/user32 déjà liés), capture rafraîchie ~10 fps (16 ms pendant les animations), tests unitaires du shader (alpha/centre, spéculaire haut, flou acrylique), 92 tests verts.

## ADR-040 - Retrait complet du verre/acrylique et inversion totale de l'îlot en Bottom* (2026-12-20, accepté ; supersede ADR-033 à ADR-039 pour la partie verre/blur)

Décision : supprimer tout le code et les options Liquid Glass / Acrylic / blur / thèmes verre (core/glass.rs, core/liquid.rs, platform/backdrop.rs, réglages island_material/ui_material/glass_*, Container.material, thèmes verre, flou OS SetWindowCompositionAttribute, captures d'écran). L'îlot revient au remplissage du thème + bordure, conteneurs/gadgets/dashboard/menus/barres à leur rendu d'origine. En placement Bottom* (ou Expand upwards), tout le panneau est inversé comme le .NET : grip en haut, hôte du widget, contrôles média, en-tête widget, sélecteur de widgets en bas au-dessus de la pastille. La molette globale poste désormais MOUSE_WAKE_MSG à l'overlay pour être consommée immédiatement. L'animation ressort (Spring stiffness/bounce) est conservée.

Raison : l'utilisateur ne veut plus du verre/acrylique, veut l'îlot Bottom entièrement en bas (y compris l'en-tête widget) et la molette fonctionnelle.

Conséquence : 88 tests verts, config existante toujours lisible (champs supprimés ignorés par serde).

## ADR-041 - Dynamic Island : seuil molette 1 cran et menu contextuel en popup always-on-top (2026-12-20, accepté)

Décision : le changement de widget au scroll accepte un cran (delta 1.0 egui ou 120/120 du hook global) avec seuil > 0.01 / < -0.01 et throttle 120 ms. Le menu clic droit de l'îlot n'est plus dessiné dans l'overlay bureau : update_impl ouvre un viewport immédiat dédié "Palisades Island Menu" (transparent, sans décoration, always-on-top) positionné au curseur, dimensionné via menu::popup_size (menu + sous-menu), et y appelle menu::show ; les clics hors du panneau ferment le menu. menu::Entry/MenuItem dérivent Clone.

Raison : un cran de molette valait exactement 1.0 donc n'était jamais > 1.0 (molette inerte) ; et l'overlay étant en couche bureau, le menu passait derrière la fenêtre îlot always-on-top.

Conséquence : 88 tests verts, aucune dépendance nouvelle.

## ADR-042 - Dynamic Island : animation de changement de widget et sélecteur multi-rangées (2026-12-20, accepté)

Décision : au changement de widget en mode étendu, le contenu (hôte) est animé en fondu + glissement latéral (24 px, sens = index nouveau >= ancien ? +1 : -1, durée = ExpandDurationMs/2 bornée 120..260 ms, ease-out cubic), comme AnimateWidgetSwitch du .NET ; l'état (island_last_widget_idx, island_switch_start, island_switch_dir) vit dans PalisadesApp. Le sélecteur de têtes de widgets est pré-layouté en rangées (retour à la ligne auto à la largeur du panneau) ; la hauteur totale des rangées décale l'en-tête, les contrôles et le contenu en mode haut et bas.

Raison : l'utilisateur ne voyait pas d'animation au changement de widget et le dernier widget disparaissait quand il y en avait beaucoup.

Conséquence : 88 tests verts, aucune dépendance nouvelle.

## ADR-043 - Dynamic Island : vrais widgets, portails dossier, options par widget et import des réglages .NET (2026-12-20, accepté)

Décision : (1) l'îlot rend les mêmes vues que les gadgets du bureau pour Clock, System Monitor, Now Playing, Post-it, Radio et Football (options lues dans le CustomData du gadget bureau du même type s'il existe, sinon dans Settings.island_widget_custom indexé par type canonique : clock, systemmonitor, nowplaying, radio, football, postit). (2) Les portails conteneurs/dossiers de l'îlot lisent le dossier via portal_items_if_any (cache portail 10 s), appliquent filter_enabled/filter_pattern/filter_type et un ScrollArea vertical, avec les styles Grid/Compact/List/Details. (3) Le menu clic droit et l'éditeur Widget Customization du dashboard utilisent le même CustomData effectif, y compris sans gadget bureau ; les sections Now Playing (layout, options, couleurs) et Radio (volume, Now Playing/Discord, accent, card opacity, artwork) sont ajoutées au panneau partagé draw_widget_kind_settings. (4) Migration unique legacy_island_imported : import de %LOCALAPPDATA%\Palisades\dynamic_island.json (widgets épinglés dont portails, hauteurs, placement, barre, timings) et gadget_type_defaults.json (Radio, Now Playing, Football) vers la config Rust. (5) Les fenêtres Radio Search et Football Follow Teams sont rendues dans des viewports dédiés always-on-top (palisades_radio_search, palisades_football_fav) pour ne pas être rognées par le viewport de l'îlot ; la molette au-dessus d'un widget défilant (portail, Football) ne change plus de widget. (6) Station dérive PartialEq pour resynchroniser les favoris Radio.

Raison : l'utilisateur signalait que Football/Radio s'affichaient mal dans l'îlot, que les portails de dossiers (ex. conteneur Medias) restaient sur « No shortcuts », et que les options/folders/réglages .NET avaient disparu.

Conséquence : aucune dépendance nouvelle, 90 tests verts (import legacy sur fichiers temp, rendu îlot des 7 widgets sans gadget bureau, options island_widget_custom, éditeur dashboard).

## ADR-044 - Radio : design vectoriel, statut de recherche séparé et auto-relance du flux (2026-12-20, accepté)

Décision : (1) le widget Radio et la fenêtre « Find stations » n'utilisent plus d'emojis pour les icônes (radio, loupe, lecture/pause, étoile, chevrons, haut-parleur, fermeture) mais des tracés vectoriels dessinés au painter, avec carte now playing à liseré accent, badge initiales/favicon, égaliseur animé (repaint 110 ms uniquement quand le widget est dessiné et en lecture), pilule de statut colorée (vert lecture, ambre buffering/reconnexion, rouge erreur), puces favoris défilantes, volume avec infobulle pourcentage et recherche avec focus automatique, fermeture Échap/croix et surlignage de la station en cours. RadioState.search_status est séparé de RadioState.status (une erreur de recherche ne coupe plus l'affichage de lecture). (2) Le worker radio remplace le timeout global ureq (Request::timeout coupait le corps du flux après 15 s : cause des arrêts) par un Agent avec timeout_connect 6 s, timeout_read 15 s, timeout_write 10 s et aucun deadline global. (3) Le worker conserve la station demandée et l'intention de lecture : quand la session devient vide, échoue au démarrage ou gèle (aucune lecture de données depuis 15 s via StreamProbe/ActivityReader), il émet RadioEvent::Reconnecting et relance avec un backoff 1,5 / 3 / 5 / 8 / 12 s (plafonné), remis à zéro après un démarrage réussi. La pause utilisateur (TogglePause) suspend les relances ; la reprise relance la session si le flux est mort. Toute la logique est testable via une PlaybackSession abstraite et un RetryPolicy injecté.

Raison : l'utilisateur trouvait le design du widget Radio à revoir entièrement et signalait que la radio s'arrêtait parfois sans se relancer (le timeout global ureq de 15 s coupait chaque flux, et les fins/erreurs de flux laissaient le lecteur arrêté).

Conséquence : aucune dépendance nouvelle, la lecture reste hors thread UI, 96 tests verts (agent sans deadline global, worker sur flux terminé/gelé/échec/pause, événements et rendu headless widget + recherche).

## ADR-045 - Installeur Inno Setup et migration automatique .NET -> Rust (2026-12-21, accepté)

Décision : (1) livrer un installeur Inno Setup `installer/Palisades.iss` qui produit `dist/Palisades_setup.exe` (icône `assets/palisades.ico`, nouvel AppId `{3A833044-9C6F-45B9-A0D4-69F6849F25DF}`, installation par utilisateur dans `{autopf}\Palisades` = `%LOCALAPPDATA%\Programs\Palisades`, raccourci menu Démarrer + bureau optionnel, entrée de désinstallation et suppression de la clé Run à la désinstallation). (2) L'installeur détecte l'ancien Palisades .NET (`{D1A39BA2-9D3E-4B07-BD71-EDF57F26E2A4}_is1` dans HKLM/HKLM64/HKCU), arrête `palisades.exe`, exécute son désinstalleur en silencieux (nouvelle tentative via `runas` si l'ancienne installation machine-wide échoue), supprime les restes de raccourci commun, puis installe Rust. Il mémorise la présence de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Palisades` avant l'installation et la réécrit vers `{app}\Palisades.exe --autostart` après installation pour préserver l'autostart existant. Les données `%LOCALAPPDATA%\Palisades` de l'ancien .NET ne sont jamais supprimées. (3) Au premier lancement sans config Rust, `import_legacy` importe les données vivantes de `%LOCALAPPDATA%\Palisades` (`containers.json`, `container_defaults.json`, `plugingadgets.json`, `snapshots.json`, `notes.json`, `plugins.json`) avant de retomber sur l'export `Palisades_config_*.json` ; l'import existant `dynamic_island.json` / `gadget_type_defaults.json` complète les réglages. `CustomData` stocké en chaîne JSON par le .NET est normalisé en objet, le type des snapshots (`Auto`/`Manual`) est conservé et les plugins désactivés sont mappés vers `Settings.plugins_enabled`. (4) Au démarrage runtime, `Settings.autostart` est synchronisé avec la présence de la clé Run. (5) Version passée à 0.2.0 ; le workflow `Release Rust` compile l'installeur sur les tags `rust-v*` et publie `palisades-rust-portable.zip` + `Palisades_setup.exe`.

Raison : l'utilisateur demandait pourquoi il n'y avait pas d'installeur et voulait un moyen de mettre à jour l'ancien Palisades .NET vers Rust ; sans migration, les utilisateurs .NET perdaient leurs containers/gadgets/autostart ou gardaient l'ancien logiciel.

Conséquence : aucune dépendance Rust nouvelle ; Inno Setup est un outil de packaging (présent sur windows-latest / installé localement). Tests : 97 verts (import live legacy sur fichiers temporaires, contrôles installateur compilé et testé en install/désinstall silencieuse isolée avec vérification raccourci, clé Uninstall et autostart restauré).

## ADR-046 - Binaire en sous-système Windows GUI (sans console) (2026-12-21, accepté)

Décision : `src/main.rs` porte `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` pour que l'exécutable release soit lié en sous-système Windows GUI (`IMAGE_SUBSYSTEM_WINDOWS_GUI`) au lieu de console ; les builds debug et les tests gardent le comportement console pour le développement.

Raison : l'utilisateur voyait une fenêtre de terminal s'ouvrir à chaque lancement de Palisades Rust (double-clic sur l'exe, raccourci ou autostart).

Conséquence : aucune dépendance nouvelle, aucun impact sur les logs fichiers (`crash.log`) ni sur les workers ; release 0.2.1 reconstruite (zip + installeur) et 97 tests verts.

## ADR-047 - App Settings footer (version, liens, contributors) et mise à jour automatique (2026-12-21, accepté)

Décision : (1) la page App Settings affiche en bas une carte Palisades (logo, `Version v{CARGO_PKG_VERSION} · Walkoud`) avec boutons ronds GitHub (`https://github.com/Walkoud/Palisades`) et Buy Me a Coffee (`https://buymeacoffee.com/walkoud`) aux icônes vectorielles rastérisées en PNG blanc teinté au painter, puis une carte Contributors avec avatars ronds 48 px (Walkoud, Xstoudi) embarqués dans `assets/contributors`. L'ouverture des liens passe par `shell::open_url` (ShellExecuteW), jamais bloquante. (2) `src/net/update.rs` ajoute un worker dédié : vérification auto au démarrage puis toutes les 6 h et sur commande (`UpdateCmd::Check`), requête GitHub Releases avec timeouts connexion 6 s / lecture 30 s / écriture 10 s et User-Agent ; seules les releases dont le tag ou le nom contient « rust » sont retenues (`rust-v0.3.1`, `v0.4.0-rust`), les releases .NET `v2.x` sont ignorées ; comparaison numérique M.m.p. (stricte supérieure). Si un installeur `Palisades_setup.exe` est présent dans l'asset, il est téléchargé silencieusement dans `%TEMP%\Palisades_update_setup.exe` (fichier temporaire `.part` puis rename, refus < 100 Ko) ; la carte Updates affiche l'état (Checking / Up to date / Available / Downloading / Ready / Error), un bouton `Check for updates` et un bouton `Restart & update to vX` qui lance l'installeur en `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART` puis ferme l'app (fallback `Open release page` si pas d'asset ou erreur). Aucun IO réseau sur le thread UI. (3) Version passée à 0.3.0. (4) Les releases et tags Rust `rust-v0.1.0`, `rust-v0.2.0`, `rust-v0.2.1` sont supprimés pour repartir propre ; aucune nouvelle release n'est publiée dans cette partie.

Raison : l'utilisateur demandait la section contributeurs/version/design du bas de page façon capture .NET, une mise à jour automatique avec bouton, et la suppression des releases Rust existantes pour repartir au propre.

Conséquence : aucune dépendance nouvelle (ureq, image, serde_json déjà présents) ; assets statiques ajoutés (2 avatars JPG 96x96, icônes GitHub/café PNG 64x64). Tests : 101 verts (parse tags Rust vs .NET, sélection dernière release + asset setup, cycle d'état update, rendu headless App Settings/Contributors/Updates).

## ADR-048 - Performance au-dessus d'Updates, défauts Football .NET, capture bureau des snapshots et export config compatible .NET (2026-12-21, accepté ; remplace ADR-020)

Décision : (1) Dans App Settings, la carte Performance (pause plein écran + CPU/RAM système et Palisades) est placée au-dessus de la carte Updates. (2) Pour un nouvel utilisateur sans favoris, `FootballConfig::default` (et le fallback UI) reprend les défauts de l'ancien .NET (`FootballSettings`) : 6 ligues eng.1/esp.1/ita.1/ger.1/fra.1/tur.1, refresh 10 min, max 8 matchs, écussons oui, finis 24 h en haut, #808080, header/dates oui, classic, details, Discord oui, scale 1.0, DateFormat `daynumeric`. (3) Les snapshots capturent désormais le bureau en PNG via GDI (GetDC/BitBlt SRCCOPY|CAPTUREBLT/GetDIBits) dans `%LOCALAPPDATA%\Palisades\snapshots\<id>.png` (même dossier que l'ancien .NET), en runtime seulement (désactivé en tests headless) ; la miniature 110x66 et l'aperçu modal affichent la capture (texture plafonnée à 1600 px, cache) avec repli sur le rendu schématique si le fichier est absent ; les fichiers sont supprimés avec le snapshot (limite max_snapshots, suppression unitaire, Clear all) ; l'import legacy reprend `Identifier` et `ScreenshotPath`. (4) L'export config utilise le format de l'ancien .NET (PascalCase : AppVersion, Containers, Defaults, Notes, Plugins, Gadgets, Snapshots, champs ContainerModel/ShortcutItem/PluginGadgetItem/SnapshotModel, Id gadget en GUID, dates ISO) et ajoute une clé `RustConfig` contenant la config native Rust complète pour un aller-retour sans perte ; l'ancien .NET ignore cette clé inconnue. L'import config (Import config JSON et Restore Configuration) accepte le format .NET (y compris sans RustConfig), le format Rust précédent et le nouvel export. L'import legacy remappe aussi les champs .NET supplémentaires des containers (bordures, Android, auto-sort, headers) et normalise l'opacité gadget .NET 0..1 vers 0..100. (5) Version portée à 0.3.1 ; aucune release publiée dans cette partie.

Raison : demandes utilisateur (Performance au-dessus d'Updates, défauts Football pour les nouveaux utilisateurs sans favoris, aperçu des snapshots par capture réelle du bureau, export config identique à l'ancien Palisades).

Conséquence : `#![recursion_limit = "1024"]` dans main.rs pour le gros littéral JSON de sérialisation legacy ; aucune nouvelle dépendance (image, windows, serde_json déjà présents) ; 105 tests verts (défauts Football, capture PNG, aperçu capture headless, export/import .NET et aller-retour Rust).

## ADR-049 - Drag and drop fichiers/raccourcis vers dossier et Corbeille, ligues Football suivies, copie des réglages entre conteneurs (2026-12-21, accepté)

Décision : (1) Le drag and drop reconnaît comme cibles les conteneurs (Android Folder inclus), les dossiers Folder Portal (déplacement réel des fichiers via `SHFileOperation` FO_MOVE, `shell::move_paths_into`), les icônes de dossier du bureau et la Corbeille (`shell::recycle_path`). Un drag d'icônes du bureau vers un conteneur virtuel ajoute les raccourcis au conteneur ; vers un dossier/Folder Portal déplace les fichiers réels ; vers la Corbeille les recycle. Un drag de raccourcis depuis un conteneur (y compris Folder Portal, qui peut désormais initier un drag) vers un dossier/Folder Portal déplace les `.lnk/.url` réels ou crée un raccourci dans le dossier, puis retire l'entrée source ; vers un autre conteneur virtuel déplace l'entrée ; vers la Corbeille retire l'entrée et recycle le fichier uniquement s'il s'agit d'un fichier réel du bureau ou d'un fichier du portail. (2) À l'import `.NET` (`import_type_defaults_file`) et dans `teams_from_custom`, seules les entrées `Teams` de type `league` alimentent `football_favorite_leagues` ; `custom.Leagues` reste la liste d'abonnement de fetch du widget (`leagues_from_custom`) et n'est plus copiée dans les ligues suivies. Une migration unique (`migrate_football_leagues`, drapeau `Settings.football_type_leagues_cleaned`) purge `football_favorite_leagues` si elle est exactement égale à l'ancienne copie de `custom.Leagues` et qu'aucune ligue n'est suivie via `Teams`. (3) `Container::copy_settings_from` copie les réglages d'apparence/comportement d'un conteneur source en conservant l'identité, le nom, la géométrie, les raccourcis, le portail dossier, les positions par écran, le verrou/mot de passe et les drapeaux de type/état de la cible. Edit Properties (page Containers) expose « Copy settings from » + « Copy settings (no shortcuts) ». (4) Version portée à 0.3.2 ; aucune release publiée dans cette partie.

Raison : demandes utilisateur : pouvoir glisser-déposer un dossier/raccourci dans un dossier et dans la Corbeille, corriger le widget Football qui suivait des ligues alors que l'utilisateur n'avait suivi que ses équipes, et pouvoir éditer un conteneur en appliquant les réglages d'un autre sans ses raccourcis.

Conséquence : aucune dépendance nouvelle (windows/serde_json déjà présents) ; 109 tests verts (cibles de dépôt et déplacements réels sur dossiers temporaires, drag de raccourcis vers dossier/Folder Portal, migration Football, copie de réglages).

## ADR-050 - Suppression du hook clavier global Win+D (touches W/D bloquées) (2026-12-21, accepté ; remplace le volet hook clavier d'ADR-015)

Décision : retirer complètement l'installation du hook `WH_KEYBOARD_LL` (`dwm::install_win_d_hook`), le callback `keyboard_ll_proc`, les états `SWALLOW_STATE`/`TOGGLE_DESKTOP` et la minimisation manuelle `dwm::toggle_show_desktop` appelée depuis `PalisadesApp::logic`. Win+D est de nouveau traité nativement par Windows ; l'immunité de l'overlay à la minimisation reste assurée par le sous-classement WndProc `install_no_minimize` d'ADR-015.

Raison : le hook avalait les événements D-down/D-up et Win-up selon un état interne qui pouvait rester bloqué, laissant les touches (W+D) enfoncées dans Windows et les jeux ; l'utilisateur a signalé que W+D restait enfoncé.

Conséquence : plus aucun hook clavier global dans l'application ; 109 tests verts, version 0.3.3.

## ADR-051 - Sous-menus imbriqués persistants et conteneurs auto-hide maintenus ouverts pendant un menu (2026-12-21, accepté)

Décision : (1) Dans `menu::show`, l'état `open` (index du sous-menu ouvert) n'est plus remis à `None` quand le pointeur sort du panneau parent et du sous-menu précédent : il ne change que lorsqu'un autre item du menu est survolé (sous-menu → nouveau sous-menu, item simple → fermeture), et le menu global se ferme par le clic extérieur ou l'auto-fermeture de l'overlay. Le rectangle retourné reste l'union récursive du panneau et du sous-menu ouvert à chaque niveau. (2) `update_auto_hide` considère `menu_for == idx` / `ctx_menu_for == idx` comme activité/hover pour les conteneurs classiques et les dossiers Android : un conteneur avec auto-hide ne se replie plus et le panneau Android ne se ferme plus tant que son menu est ouvert. (3) Dans `draw_android_panel`, un clic dans `self.menu_rect` (sous-menus compris) n'est plus traité comme un clic hors panneau.

Raison : l'utilisateur signalait que dans hamburger > Display > Filter et les sous-menus imbriqués, le menu se fermait dès que la souris s'éloignait du menu de base pour atteindre un sous-menu ; les conteneurs auto-hide (ex. All Apps, délai 100 ms) se repliaient aussi pendant la navigation dans le menu.

Conséquence : aucune dépendance nouvelle ; 111 tests verts (sous-menus sur 3 niveaux + conteneur auto-hide qui reste ouvert après 450 ms de navigation dans le 3e niveau), version 0.3.4.

## ADR-052 - Ancrage fixe du menu hamburger et types Discord Listening/Watching (2026-12-21, accepté)

Décision : (1) `PalisadesApp.hamburger_menu_pos: Option<Pos2>` mémorise la position du menu au clic sur le hamburger (conteneur classique ou panneau Android) ; `menu::show` utilise cette position fixe tant que le menu est ouvert, au lieu de recalculer `fy + 38` à chaque frame. Les curtains non épinglés dont le menu est ouvert restent dans `open_curtains` (comme pour l'auto-hide des conteneurs classiques). (2) L'ancien Palisades .NET (`DiscordPresenceService.cs`) envoyait `type = 2` (Listening) en dur pour tout média, mode privé compris ; le portage Rust envoie désormais `type` dans l'activité : `activity_type_for(title, artist, app)` retourne `ACTIVITY_LISTENING` (2) pour les apps/services musicaux (Spotify, Apple Music, iTunes, Deezer, Tidal, Qobuz, SoundCloud, YouTube Music, etc.) et les lecteurs multimédia avec artiste, `ACTIVITY_WATCHING` (3) pour les navigateurs hors service musical, les apps vidéo/streaming (Netflix, Prime Video, Disney, HBO, YouTube, Twitch, etc.) et les médias sans artiste ; mode privé : `state` « Watching » ou « Listening to music ».

Raison : demandes utilisateur : le menu hamburger descendait avec le header quand le conteneur/curtain se fermait ; et Discord Rich Presence ne différenciait pas écoute musicale et visionnage vidéo (l'ancien .NET restait sur Listening).

Conséquence : aucune dépendance nouvelle ; 114 tests verts (ancrage du menu + curtain maintenu ouvert, classification Listening/Watching et payload `type`), version 0.3.5.

## ADR-053 - View mode Details + Date et Discord Rich Presence enrichi (2026-12-21, accepté)

Décision : (1) ajout du mode de vue `DetailsDate` (libellé « Details + Date ») aux côtés d'Icons et Details, dans le menu hamburger des conteneurs classiques et du panneau Android ; il affiche l'icône, le nom et la date de modification locale (`YYYY-MM-DD HH:MM`, ou « Link » pour une URL), avec un cache `PalisadesApp.item_date_cache` pour éviter les appels `metadata` à chaque frame. (2) Le worker Discord est réécrit pour reproduire l'ancien .NET tout en gardant `activity_type_for` (Listening/Watching) : `name` = titre (en-tête « Listening to {titre} » ou « Watching {titre} »), `details` = titre, `state` = artiste ou « ⏸ Paused • artiste », cover dynamique résolue hors thread UI et hors IPC par un thread dédié (recherche YouTube HTML puis Piped/YouTube pour les navigateurs, iTunes Search API sinon, URL https brute dans `large_image`), petite image `palisades`, `large_text` « Palisades - app » si Show source app, `timestamps.start` = maintenant - position, boutons limités aux URLs http(s), mode privé/idle sans titre ni timer, `activity: null` (SET_ACTIVITY) quand rien ne doit être affiché, déduplication via signature complète, intervalle minimum 2,5 s et reconnexion toutes les 20 s ; nouveau champ de config `DiscordSettings.show_cover` (`#[serde(default = "dtrue2")]`) avec interrupteur « Show cover art » dans le dashboard.

Raison : demandes utilisateur : ajouter un autre mode Details avec la date ; « listening etc ça marche pas, je veux listening titre + artiste et si possible la couverture aussi » — l'ancien Palisades .NET plaçait le titre dans `name` (en-tête Listening to), le titre en `details`, l'artiste en `state`, et résolvait une couverture dynamique par URL.

Conséquence : aucune dépendance nouvelle (`ureq` déjà présent pour Radio/Football/Updater) ; 117 tests verts (rendu Details + Date conteneur et Android, parseurs iTunes/Piped/YouTube et encodage URL, payload Discord legacy : name/details/state, cover, pause, privé, idle, clear, boutons), version 0.3.6.

## ADR-054 - Discord : statut « Titre • Artiste » via status_display_type Details (2026-12-21, accepté)

Décision : Discord RPC retire/ignore le champ `name` (vérifié par sonde IPC : la réponse SET_ACTIVITY ne renvoie que `details`, `state`, `status_display_type`, `type`), donc l'application reste affichée comme « Palisades » dans la ligne « Écoute … ». L'activité active envoie `status_display_type = 2` (Details) et `details` = « Titre • Artiste » (ou le seul champ non vide), `name` conservé par compatibilité ; `state` n'est plus envoyé qu'en pause (« ⏸ Paused • Artiste »). Les infobulles de cover (`large_text`/`small_text`) n'affichent plus « Palisades » (app ou « Now Playing ») ; mode privé (`Watching`/`Listening to music`) et idle (`No music playing`) sans Palisades. Couvre et timer inchangés.

Raison : demande utilisateur : « ça met tjr "Écoute Palisades" faut pas qu'on voit Palisades mais le nom de la musique + artiste ».

Conséquence : aucune dépendance nouvelle ; 117 tests verts (payload actif sans Palisades, `details` Titre • Artiste, `status_display_type = 2`, pause, privé, idle), version 0.3.7.

## ADR-055 - Defaults par type de conteneur, aperçu et reprise d'un conteneur existant (2026-12-21, accepté, non buildé/testé)

Décision : `AppConfig` ajoute `type_defaults: HashMap<String, Container>` (`#[serde(default)]`, rétrocompatible) pour les types `android`, `svg` et `portal` ; le type standard reste dans `defaults`. `AppConfig::default_for_type(kind)` dérive un défaut du standard si le type n'a pas encore de défaut enregistré (nom et géométrie 96×96 / rayon 24 pour Android, nom « SVG Buttons » / « Folder Portal »), et `default_for_type_mut` matérialise l'entrée à la première édition. `Container::default_type_key()` identifie le type d'un conteneur (Android prioritaire, puis SVG, puis Folder Portal si un chemin est défini). La création (menu New +, clic droit / rectangle sur le bureau, création depuis une sélection d'icônes), Reset to Defaults, Save Defaults et Set as default (menu contextuel, menu hamburger, dashboard) passent par ces défauts par type ; les options globales du bureau (Show Recycle Bin, Auto-sort new desktop shortcuts) restent stockées dans `defaults`. La page Defaults ajoute un sélecteur « Default type » (Standard Container, Android Folder, SVG Button Container, Folder Portal), un choix « Use existing container » + bouton « Use as default » (copie apparence/comportement via `Container::copy_settings_from` sans raccourcis, nom ni position) et une carte « Preview » peinte par `paint_default_preview` (rendu schématique du conteneur ou de la tuile Android avec couleurs, coins, en-tête, icônes et mode de vue). La vue par défaut propose aussi Details + Date.

Raison : demande utilisateur : choisir dans Defaults le type de conteneur concerné (Android, conteneur, SVG…), voir un aperçu, et pouvoir prendre un conteneur existant comme défaut.

Conséquence : aucune dépendance nouvelle ; build et cargo test non lancés à la demande explicite de l'utilisateur (version portée à 0.3.8).

## ADR-056 - Themes Manager : aperçu Defaults, sélection par conteneur et thème dans Defaults (2026-12-21, accepté)

Décision : (1) `ThemeStyle` (dashboard) unifie les thèmes prédéfinis (`theme::Theme`) et XAML personnalisés (`theme::XamlTheme`, rayon de coin inclus) pour l'aperçu, l'application et le sélecteur de Defaults. L'aperçu de la page Themes Manager réutilise `paint_default_preview` (même rendu que Defaults) avec un `Container` temporaire aux couleurs du thème sélectionné. (2) La page Themes Manager remplace les actions « Apply to All / Apply to Specific Container » par une liste de conteneurs à cocher (`PalisadesApp.theme_checked`, clés = IDs de conteneurs), boutons « Check all » / « Uncheck all », compteur et bouton « Apply to Checked Containers (N) » appliquant le thème sélectionné (couleurs, bordure, rayon custom, `container_theme_name`) aux seuls conteneurs cochés. Sélectionner un thème XAML ne l'applique plus automatiquement à tous les conteneurs. (3) La carte Default Colors de la page Defaults ajoute un sélecteur « Theme » (Custom, presets, XAML personnalisés) qui applique le thème choisi au défaut du type sélectionné.

Raison : demandes utilisateur : aperçu Themes Manager identique à celui de Defaults, pouvoir choisir un thème dans Defaults et appliquer un thème en cochant des conteneurs (tout cocher / tout décocher).

Conséquence : aucune dépendance nouvelle ; `theme_apply_idx` supprimé, `theme_checked` ajouté ; version 0.3.9.

## ADR-057 - Search all avec surbrillance, dégradés des thèmes XAML et bouton GitHub Discord (2026-12-21, accepté)

Décision : (1) `nav_label` mémorise le libellé du résultat « Search all » cliqué dans la sidebar ; la navigation réutilise le mécanisme de la recherche de page (`dash_scroll_label` + `dash_highlight_label` + `dash_ensure_section`) pour scroller et surligner le réglage exact. (2) `theme::XamlTheme` et `ThemeStyle` portent le dégradé (`ContainerGradientEndBrush`, `ContainerGradientAngle`, `ContainerHeaderGradientEnabled`, `ContainerBodyGradientEnabled`) ; `create_xaml_theme_with_gradient` l'écrit, l'aperçu et `apply_to` l'appliquent (un thème sans dégradé désactive le dégradé du conteneur pour que l'appliqué corresponde à l'aperçu). (3) `DiscordSettings::default` active le bouton 1 « GitHub » vers https://github.com/Walkoud/Palisades ; la migration unique `discord_default_button_seeded` l'ajoute aux configs existantes sans aucun bouton.

Raison : demandes utilisateur : surbrillance du réglage après clic dans « Search all », aperçu Themes Manager noir alors que le conteneur est bleu (dégradé non capturé dans le XAML), bouton GitHub par défaut dans Discord Rich Presence.

Conséquence : aucune dépendance nouvelle ; 120 tests verts ; version 0.3.10.

## ADR-058 - Search all : scroll carte puis libellé exact (2026-12-21, accepté)

Décision : egui 0.38 ne peint pas les widgets dont le rect est hors viewport (`is_rect_visible`), donc `dash_text_rect_in_shapes` ne trouve pas un libellé hors écran. Le clic « Search all » déclenche donc deux étapes : `dash_scroll_target` sur le titre de la carte (scroll instantané dans `dash_card_fx`, le rect de la carte est connu même hors écran), puis `dash_scroll_label` + `dash_highlight_label` pour ramener le libellé exact dans la zone visible (`ScrollAnimation::none()`, demande répétée tant que `clip_rect` ne contient pas le rect) et afficher la surbrillance animée. Le README est réécrit en anglais sur le modèle du README .NET avec les médias du dépôt principal.

Raison : clic sur un résultat « Search all » : la surbrillance fonctionnait mais l'utilisateur devait scroller manuellement jusqu'en bas pour la voir.

Conséquence : aucune dépendance nouvelle ; 121 tests verts (nouveau test headless de scroll vers « Contributors ») ; version 0.3.11.

## ADR-059 - Traductions FR/EN, presse-papiers overlay et drop dans les curtains (2026-12-22, accepté)

Décision : (1) `src/i18n.rs` embarque `assets/localization/translations.en.json` + `translations.fr.json` (mappés valeur anglaise → française) et `extra_fr.json` pour les chaînes Rust ; `tr` / `tr_fmt` traduisent au rendu uniquement quand `FR_ACTIVE` est actif (`set_language` appelé depuis `settings.language`, mise à jour immédiate) et retombent sur l'anglais sinon. (2) `handle_keyboard` gère Ctrl+C/X/V (et les événements egui Copy/Cut/Paste du pont presse-papiers) : sélection multiple de conteneur, item sélectionné, icônes bureau, CF_HDROP Windows via `shell::copy_files_to_clipboard` / `clipboard_file_paths`, collage fichiers ou items internes. (3) `container_at_drop_pos_for_desktop` et `handle_dropped` utilisent `overlay::container_rect` pour tous les conteneurs visibles, curtains compris (ouverts ou bande fermée), au lieu d'une boîte `x/y/width/height` qui excluait `is_curtain_mode`.

Raison : l'interface restait anglaise malgré Language = Français ; Ctrl+C/X/V manquait sur l'overlay ; impossible de déposer un raccourci ou un dossier dans un conteneur curtain.

Conséquence : aucune dépendance nouvelle ; 123 tests verts (i18n + presse-papiers multi-sélection/curtain headless) ; version 0.3.12.

## ADR-060 - Plugins Dynamic Island et Macro, masquage plein écran, tracé direct (2026-12-22, accepté)

Décision : (1) `Settings::plugin_enabled` considère `Island` et `Macro` désactivés par défaut (clé absente = false), les gadgets intégrés restant actifs par défaut. Dynamic Island n'est rendue que si le plugin Island est activé ; `settings.island_enabled` est synchronisé avec la clé du plugin dans Plugins Manager et la page Dynamic Island. (2) `island_bar_hide_fullscreen` masque désormais l'île dès qu'une app plein écran a le focus, même non épinglée, sans arrêter l'application ; `pause_when_fullscreen` reste le mode de suspension complète. (3) `AppConfig.macros: Vec<MacroEntry>` + page Macros (DashPage::Macros) : enregistrement au clavier des événements egui, validation via `platform::hotkeys::parse_hotkey`, actions application/raccourci/fichier/dossier/URL/commande (+ admin) exécutées par `shell::launch`/`launch_admin`/`run_command` ; `sync_hotkeys` n'enregistre les macros que si le plugin Macro est activé. (4) Clic gauche hors d'un menu overlay : `clear_overlay_menus_now()` avant `desktop_pointer` pour démarrer immédiatement un nouveau rectangle de sélection dans la même frame. (5) `container_hit`/`gadget_hit` de l'overlay sont calculés sur la position egui (`ui_ptr`) au lieu du curseur Win32 pour des tests headless fiables.

Raison : demandes utilisateur : plugin Macro pour enregistrer un raccourci et lancer app/raccourci/commande etc. (désactivé par défaut), Dynamic Island en plugin désactivé par défaut, cacher seulement Dynamic Island en plein écran sans fermer l'exe, et pouvoir redessiner directement après un tracé sans cliquer pour retirer le menu.

Conséquence : aucune dépendance nouvelle ; 125 tests verts (plugin défauts + page Macros, tracé direct après menu) ; version 0.3.13.

## ADR-061 - Barre des tâches cliquable au 1er coup après focus de l'overlay (2026-12-22, accepté)

Décision : (1) le viewport overlay est créé et redimensionné 1 px plus court que l'écran (`(sh - 1/ppp)` en points, `cy - 1` en pixels dans `refresh_screen_profile`, `restore_phase` et `restore_and_bottom`) : quand une fenêtre plein écran devient premier plan, Shell retire `WS_EX_TOPMOST` de `Shell_TrayWnd` et la place sous l'overlay, qui intercepte alors le clic suivant sur la taskbar ; avec 1 px de marge, Shell ne détecte plus le plein écran et la taskbar reste au-dessus. (2) `focus_keyboard`, `send_to_bottom`, `restore_and_bottom` et `resize_window` utilisent `HWND_BOTTOM` au lieu de `Progman` comme `hWndInsertAfter` (Progman remontait l'overlay en haut de la bande normale) ; l'overlay est renvoyé en bas du z-order à chaque tick même quand le Dashboard (même processus) a le focus (`foreground_is_ours` vrai), au lieu de seulement quand une autre app a le focus.

Raison : bug utilisateur : bureau seul à l'écran, clic sur l'icône Palisades puis clic sur un icône de la barre des tâches = premier clic sans effet, second clic OK. Reproduit : `trayEx` passait de `0x88` à `0x80` et l'overlay passait au-dessus de la taskbar dès que le clic bureau donnait le focus à l'overlay.

Conséquence : aucune dépendance nouvelle ; 125 tests verts ; fix validé en runtime (overlay `0,0,2560,1439`, taskbar toujours `0x88`, clic taskbar au 1er coup) ; version 0.3.13.

## ADR-062 - Onglets plugins masqués, hook clavier complet, shell macro, Ambient Scene et Now Playing 2026 (2026-12-22, accepté)

Décision : (1) `page_visible_with` / `PalisadesApp::page_visible` masquent les onglets `Island`, `Macros` et `Ambient` tant que le plugin correspondant est désactivé ; la sidebar, la recherche globale et la redirection de page courante appliquent le même filtre. (2) Les raccourcis globaux ne passent plus par `RegisterHotKey` : `platform::hotkeys` installe un hook `WH_KEYBOARD_LL` sur un thread dédié qui observe les touches sans les avaler, tient l'ensemble des touches enfoncées, normalise les combinaisons (`Ctrl`/`Alt`/`AltGr`/`Shift`/`Win` + touches triées, `AltGr` = Ctrl gauche + Alt droite, anti-répétition tant que la combinaison reste tenue), expose `normalize_chord`/`set_bindings`/`take_triggers` et l'enregistrement jusqu'au relâchement complet (`begin_record`/`take_record_result`, Échap annule). Le hook réveille l'UI via `dwm::wake_ui()` (même message Win32 que le hook souris). (3) `MacroEntry.shell` (`cmd` par défaut, ou `powershell`) sélectionne le shell de l'action `command` ; PowerShell utilise `-EncodedCommand` UTF-16LE base64 (déjà présent via `base64`, aucune dépendance nouvelle) et `runas` en mode admin. (4) Themes Manager : `theme_targets_container` exclut les conteneurs `is_curtain_mode` de la liste et de l'application, l'application affiche un statut avec le nombre de conteneurs et force le repaint de l'overlay. (5) Nouveau plugin `Ambient` (clé `Ambient`, désactivé par défaut) : configuration complète dans `Settings` (`ambient_scene`, cible `overlay`/`screen`, moniteur, fond, intensité/vitesse/vent/teinte/vignette, zone d'effet, média, `Vec<AmbientText>`), rendu procédural egui dans `window/ambient.rs` (7 scènes déterministes pilotées par le temps egui, textes, carte média interactive avec seek/contrôles), intégration overlay (Area `Order::Background` avant les icônes/conteneurs, hit-test média exempté du tracé bureau) ou viewport plein écran dédié sur le moniteur choisi (`dwm::monitors()`), fermeture par Échap/X qui désactive le plugin, accès par menu clic droit du bureau vide (sous-menu de scènes, toggle, réglages). (6) Now Playing : barre des tâches repeinte sur mesure dans `draw_nowplaying_bar` (verre, halo, pochette arrondie, progression avec seek, contrôles vectoriels, fermeture/poignée dessinées) et widgets overlay modernisés dans `gadgets/nowplaying.rs` (carte verre, pochettes, seek cliquable, contrôles avec halo) sans changer les 5 layouts ni les clés de config.

Raison : demandes utilisateur : onglets plugins masqués quand le plugin est désactivé ; triggers complets (deux touches, AltGr, Win, relâchement complet, touche seule) ; choix CMD/PowerShell pour les macros ; bouton « Apply to Checked Containers » qui ne semblait pas répondre et ne doit pas toucher aux Curtain ; plugin ambiant plein écran personnalisable (météo/aurore/textes/média, choix écran) ; Now Playing stylé 2026 pour la barre des tâches et l'overlay.

Conséquence : aucune dépendance nouvelle ; 132 tests verts (normalisation/capture/déclenchement clavier, onglets masqués + redirection, thème hors curtain, rendu headless des 7 scènes + barre Now Playing) ; version 0.3.14.

## ADR-063 - Touchés fantômes du hook clavier, SMTC résilient, fermeture Ambient et menus contextuels par plugin (2026-12-22, accepté)

Décision : (1) `platform::hotkeys` stocke les touches tenues par jeton canonique (`HashSet<String>` -> « LCtrl », « K », « F24 ») au lieu du code VK, et la capture (`RecordState`) suit ses propres `down_tokens` : un keydown spécifique `VK_LCONTROL` suivi d'un keyup générique `VK_CONTROL` ne laisse plus de touche fantôme qui empêchait la fin de capture, et une touche restée « tenue » avant la capture ne bloque plus la fin. Les touches des scénarios de test réels (SendInput F24, flux clic Record -> page Macros) sont vérifiées par des tests ignorés explicites. (2) `platform::smtc` initialise WinRT (MTA), attend la complétion de `RequestAsync` par polling de `Status()` avec timeout 1,5 s et réessaie toutes les 2 s en cas d'échec/timeout (log throttlé « smtc manager timeout, retry ») au lieu de figer le worker ; la clé d'émission inclut la position (mise à jour pendant la lecture) et un état vide est envoyé quand plus aucune session n'existe. Diagnostic : sur la machine de test, `RequestAsync()` reste en statut `Started` indéfiniment même dans un processus de test isolé (service SMTC Windows bloqué côté OS). (3) Fermer la fenêtre plein écran Ambient (Échap/X) met seulement `ambient_screen_open = false` (champ runtime non persisté) : le plugin reste activé, la page reste visible et un bouton « Show fullscreen now » rouvre la fenêtre ; réactiver le plugin ou choisir la cible plein écran la rouvre aussi. (4) Le menu clic droit du bureau vide n'affiche le sous-menu Ambient Scene et Ambient Settings que si `plugin_enabled(PLUGIN_AMBIENT)` ; le sous-menu Widgets filtre les gadgets selon leur clé de plugin ; la barre Now Playing n'est visible que si le plugin `NowPlaying` est activé.

Raison : retours utilisateur : macros qui ne capturaient plus les touches et rien de fonctionnel, médias Windows (SMTC) qui ne répondent plus, fermer Ambient plein écran désactivait le plugin et masquait sa page, et entrées Ambient visibles dans le clic droit même plugin désactivé (idem autres plugins).

Conséquence : aucune dépendance nouvelle ; 134 tests verts (+ 2 tests réels ignorés) ; version 0.3.15.

## ADR-064 - Capture macro egui de secours, Ambient Scene dissociee du plugin et bureau virtuel multi-ecrans (2026-12-22, accepte)

Decision : (1) `platform::hotkeys` apparie les touches par identite physique (scan code + bit etendu, VK en secours si scan nul) : le token canonique est memorise au keydown et reutilise au keyup, ce qui tolere les VK differents (VK_LCONTROL/VK_CONTROL) et les keyups orphelins. `RecordState.down` est une map identite -> token ; Echap annule au keydown (meme si une autre touche reste bloquee) ; le callback `WH_KEYBOARD_LL` ne fait plus aucune I/O de log. En complement, `app::EguiRecord` capture les evenements clavier egui du dashboard pendant l'enregistrement (modificateurs Ctrl/Alt/AltGr/Shift/Win, touches multiples jusqu'au relachement, touche seule, Echap annule) et remplace le hook si celui-ci ne recoit rien ; le champ Trigger est remplace par un etat non editable pendant la capture (`stop_text_input`). (2) `Settings.ambient_scene_enabled` (defaut true) est dissocie de `plugins_enabled["Ambient"]` : la page Ambient Scene et le menu clic droit ne coupent que la scene, gardent le plugin actif et la page visible ; Plugins Manager seul coupe le plugin. (3) `window/ambient.rs` passe a un rendu multi-couches (degrade de ciel, rideaux d'aurore en 3 passes + ourlet, nuages/eclairs ramifies/reflets, brouillard volumique, neige 3 plans, voie lactee/etoiles filantes, braises avec trainee/halo). (4) Multi-ecrans : `dwm::monitors_with_primary`/`union_bounds`/`virtual_desktop`/`primary_bounds` calculent le bureau virtuel physique ; l'overlay couvre `(vx,vy,vw,vh)` et tous les traitements ecran utilisent cette taille (curseur converti par `desk_origin`, Island/Now Playing/Radio/Football ancres au `primary_rect`) ; les positions des containers/gadgets/icones vivent dans l'espace local du bureau virtuel, `Settings.desk_origin_x/y` permet de rebaser ces positions quand l'origine change ; `overlay::snap_position_monitors` ajoute les bords de chaque moniteur avec test de chevauchement sur l'autre axe ; `refresh_screen_profile`/profils `resolution_positions` sauvegardent par signature multi-ecrans (deja incluse dans `screen_signature`).

Raison : retours utilisateur : les macros ne capturaient toujours pas les touches (config reelle avec un hotkey texte invalide `dgdrg`, champ Trigger restant editable, hook ne recevant parfois plus rien) ; fermer Ambient plein ecran sur le second ecran laissait voir le bureau Windows car l'overlay ne couvrait que le moniteur principal ; « Disable ambient scene » dans la page Ambient ne doit pas desactiver le plugin ; rendu Ambient juge trop simple ; demande explicite d'implementer Palisades pour multi-ecrans.

Consequence : aucune dependance nouvelle ; 139 tests verts (+ 2 tests reels ignores F24/flux dashboard) ; 0.3.16.

## ADR-065 - Jetons clavier selon la disposition active, aurore en mesh, options de scene et cadence reglable (2026-12-22, accepte)

Decision : (1) `platform::hotkeys` construit une table VK -> caractere de base via `VkKeyScanW` sur la disposition clavier active (AZERTY/QWERTY...) et l'utilise pour les touches de ponctuation/OEM et pour traduire un caractere saisi (`:`, `!`, `;`, symboles Shifts avec Shift implicite) vers la touche physique correspondante ; les lettres/chiffres gardent leurs jetons lisibles, les VK inconnus recoivent `KeyXX` au lieu d'etre ignores. Le fallback egui mappe aussi Colon/Exclamationmark/Questionmark/Asterisk. Les macros URL sont lancees via `rundll32 url.dll,FileProtocolHandler` en processus separe (fallback `ShellExecuteW`). (2) Aurore : un mesh degrades vertical par rideau (`aurora_ribbon`, 48 colonnes x 4 bandes, alpha/teinte par sommet, ourlet lumineux et halo) remplace les colonnes de segments verticaux ; 1 a 5 rideaux superposes. (3) Nouvelles Options de scene : `ambient_secondary_color`, `ambient_show_clouds`, `ambient_show_stars`, `ambient_aurora_ribbons` (1..5), `ambient_fps` (10..60, defaut 30) ; les vues overlay et plein ecran utilisent `ambient_fps` pour `request_repaint_after`. (4) En mode Performance (plein ecran au premier plan), `sync_hotkeys` est appele avant le retour anticipe de `suspended` et `dwm::wake_ui` poste le reveil a l'overlay s'il est vivant, sinon a la fenetre `Palisades Host` (HWND mis en cache), avec un `request_repaint_after(HOUSEKEEPING_MS)` pendant la suspension pour detecter la sortie du plein ecran.

Raison : retours utilisateur : `:` et `!` ne fonctionnaient pas dans les macros (sur AZERTY, `:`/`!`/`;` sont des touches OEM aux VK differents des noms US codes en dur dans le hook, et `!` VK 0xDF n'etait pas mappe du tout) ; macro Alt+X enregistree mais URL non lancee, en particulier pendant la lecture d'un anime en plein ecran (mode Performance suspendait Palisades et sautait `sync_hotkeys`) ; l'aurore precedente faisait un effet "brosses a cheveux" (colonnes verticales) ; demande de plusieurs aurores, de scenes plus personnalisables (couleur, retirer nuages) et de chutes de FPS.

Consequence : aucune dependance nouvelle ; 140 tests verts (+ 2 tests reels ignores) ; 0.3.17.

## ADR-066 - Touches fantomes/AltGr des macros, rendu Ambient lisse, Rain 2, fond d'ecran transparent et 240 FPS (2026-12-22, accepte)

Decision : (1) `platform::hotkeys` tolere les keyups de modificateurs rapportes avec un VK generique/non etendu (appariement par famille Ctrl/Alt/Shift/Win dans HELD et RECORD), vide HELD au debut/fin de capture et, sur le chemin reel du hook uniquement, supprime les touches qui ne sont plus physiquement enfoncees (`GetAsyncKeyState`) avant de reevaluer une combinaison non matchee. (2) `window/ambient.rs` : `vgrad` devient un quad mesh a interpolation de couleurs, `soft_ellipse` un disque radial en mesh (centre -> anneaux -> bord transparent) et l'aurore passe a 64 colonnes ; plus de bandes/anneaux visibles. (3) Nouvelle scene `rain2` : ciel d'orage, 3 couches de nuages volumiques batchees en un mesh chacune (`draw_cloud_deck`/`add_soft_blob`), rideaux de pluie, 4 plans de gouttes, eclaboussures et sol/reflets. (4) `Settings.ambient_transparent_bg` : en cible Overlay, `draw_ambient` n'ecrit plus le fond et chaque scene saute son vgrad de ciel (et la lueur d'horizon de l'aurore) pour laisser le fond d'ecran Windows visible sous la pluie. (5) `ambient_fps` passe a 10..240 dans l'UI et les deux `request_repaint_after` utilisent `Duration::from_micros(1_000_000/fps)` sans plancher a 16 ms (le vsync etant deja coupe par defaut).

Raison : retours utilisateur : les macros ne s'executaient toujours pas (touches fantomes/modificateurs bloques apres certains relachements, AltGr non capture, seul Espace declenchait) ; pixels/bandes visibles dans les scenes ; demande d'une pluie et de nuages hyper realistes, d'une pluie sur le fond d'ecran Windows de base et d'une limite FPS a 240.

Consequence : aucune dependance nouvelle ; 142 tests verts (+ 2 tests reels ignores) ; 0.3.18.

## ADR-067 - Sous-menus contextuels sans etat fantome, renommage des curtains lateraux, Thunderstorm 2 et MSAA (2026-12-22, accepte)

Decision : (1) `app::menu::show` stocke son etat `(open, sub_rect, frame_nr)` et l'oublie si le menu n'a pas ete affiche au frame precedent (`cumulative_frame_nr`), et ferme le sous-menu des que le pointeur quitte le panneau parent et le sous-menu precedent. (2) Les conteneurs en `is_curtain_mode` de cote (gauche/droite) ouvrent le renommage au double-clic sur la bande (`strip_rect`) et affichent un champ flottant `TextEdit` a cote de la bande (Entree valide, Echap annule, perte de focus valide) ; l'action `Rename` est ajoutee au menu contextuel des conteneurs. (3) Nouvelle scene `thunderstorm2` (SCENES 9 entrees) : ciel d'orage, 3 couches `draw_cloud_deck`, `draw_rain2_precip`, cycle d'eclairs plus rapide avec fourche a 3 branches secondaires, lueur nuageuse et flash plein ecran, sol mouille et reflets, compatible `ambient_transparent_bg` et options de scene. (4) `eframe::NativeOptions.multisampling = 4` (MSAA) et `aurora_ribbon` a 96 colonnes. (5) `hotkeys::try_complete_record` termine des que les touches non-modificatrices sont relachees ; `shell::open_url` essaie `ShellExecuteW`, puis `cmd /C start`, puis `rundll32` avec logs.

Raison : retours utilisateur : le sous-menu Ambient Scene restait ouvert a chaque clic droit et ne se fermait pas ; impossible de renommer les conteneurs colles au bord (curtains lateraux) sans passer par Edit Properties ; demande d'une scene Thunderstorm 2 ; pixels visibles sur l'aurore (demande d'anti-aliasing type jeux) ; AltGr et declenchement des triggers encore capricieux.

Consequence : aucune dependance nouvelle ; 143 tests verts (+ 2 tests reels ignores) ; version 0.3.19.

## ADR-068 - Macros Fn/Menu/souris et retour configurable, Ambient sous les raccourcis, bascule bureau et planification horaire (2026-12-22, accepte)

Decision : (1) `platform::hotkeys` mappe les tokens `Fn` (VK candidats 0xFF/0xE8, scan 0x56, et `Key::Fn` en fallback egui), `Menu` (VK_APPS 0x5D) et les boutons souris `MouseLeft/Right/Middle/Mouse4/Mouse5` avec alias (`lmb/rmb/mmb/xbutton1/2`) ; le hook souris `WH_MOUSE_LL` transmet down/up des boutons a `mouse_button_event`, qui partage le meme etat `HELD`/capture/declenchement que le clavier via `handle_token_event_full` (identites dediees, `GetAsyncKeyState` avec VK souris natifs). (2) `platform/notify.rs` : worker unique sur canal mpsc ; notifications par `Shell_NotifyIconW` (`NIM_ADD` une fois puis `NIM_MODIFY`/`NIF_INFO`, timeout 5 s, HWND hote ou overlay) et son `PlaySoundW` alias `SystemAsterisk` ; `Settings.macro_notifications`/`macro_sound` (defaut true) + nom de macro dans `HotkeyAction::Macro` et le token `sync_hotkeys`. (3) Couches egui : `desktop_icons` et `android_tile` passent en `Order::Middle` pour rester au-dessus de l'Ambient (Background) et sous les containers crees apres ; la vignette Ambient est un mesh radial 48x27 a alpha par sommet (smoothstep) au lieu d'anneaux `rect_stroke`. (4) `Settings.desktop_overlay_hidden` + `desktop_toggle_button` (Left par defaut ; Middle/Mouse4/Mouse5/WheelUp/WheelDown) : double-clic sur l'overlay vide hors UI/menus/icones bascule le masquage des containers, tuiles Android et icones (les gadgets et l'Island restent), aussi via l'entree de menu clic droit et Desk Settings ; molette = deux crans meme sens en < 500 ms. (5) `Settings.ambient_schedule_enabled/start/end` (HH:MM, defaut 20:00 -> 07:00) : `ambient::parse_hhmm` tolerant et `schedule_active` gere plage normale, nocturne (debut > fin) et debut == fin ; masquage hors plage en overlay et en fenetre plein ecran, `request_repaint_after` jusqu'a la minute suivante, UI From/To avec validation dans Ambient Scene.

Raison : demandes utilisateur : support Fn/Menu et boutons souris dans l'enregistrement des macros, notifications + son de macro configurables, Ambient Scene toujours derriere les raccourcis du bureau avec vignette lisse, bascule d'affichage des conteneurs/raccourcis par double-clic configurable (+ menu clic droit), et planification horaire de la scene.

Consequence : aucune dependance nouvelle (Win32 deja present via `windows` 0.62) ; 146 tests verts (+ 2 tests reels ignores) ; version 0.3.20. Fn materiel non testable si le clavier gere la touche en firmware ; bulle tray/son a verifier en runtime sur la release.

## ADR-069 - Macro texte SendInput, scenes Ambient personnalisees, planning par creneaux et fondu enchaine (2026-12-22, accepte)

Decision : (1) `MacroEntry.action = "text"` : `run_hotkey_action` appelle `platform::input::type_text_async` qui envoie le texte via `SendInput` (`KEYEVENTF_UNICODE`, paires de surrogates, `\r`/`\n` -> Entree) par tranches dans un thread worker sur canal mpsc, sans modifier le presse-papiers ; l'UI propose un champ multiligne et masque Browse/Run as administrator ; le token de synchro inclut le texte complet. (2) `CustomAmbientScene` (id, name, base + backdrop/opacity/intensity/speed/wind/tint/secondary/clouds/stars/transparent/ribbons/vignette/zone) stockee dans `Settings.ambient_custom_scenes`, referencee par `custom:<id>` ; `ambient::apply_scene_ref` clone les reglages avec les surcharges avant rendu ; creation depuis la scene courante (y compris une custom), edition en place, utilisation, duplication, suppression (nettoyage du planning et fallback aurora) ; entrees ajoutees au menu clic droit. (3) `AmbientScheduleEntry { time, scene }` dans `Settings.ambient_schedule` : `resolve_schedule_scene` prend le dernier creneau <= heure actuelle, sinon le dernier de la journee (report de nuit) ; `scene = none` masque l'ambiance sans couper le plugin ; l'ancien format debut/fin 0.3.20 est migre en deux creneaux (`migrate_ambient_schedule`). (4) `AmbientFade` : fondu enchaine en deux demi-phases (l'ancienne scene passe opacite 1->0, la nouvelle 0->1) via `Painter::set_opacity` de `draw_ambient(opacity)`, `Settings.ambient_fade_seconds` (0..10 s, defaut 1.5), repaint 16 ms pendant le fondu, fonctionne pour overlay et fenetre plein ecran, transitions vers/depuis None comprises.

Raison : demandes utilisateur : pouvoir faire des macros qui collent du texte ; planning Ambient par heure pour activer/desactiver ou changer de scene ; creer ses propres scenes a partir de l'existant (memes scenes avec couleurs differentes) et les utiliser dans le planning avec un fondu entre scenes ou vers None.

Consequence : aucune dependance nouvelle ; 146 tests verts (+ 2 tests reels ignores) ; version 0.3.21. Le texte tape via SendInput n'atteint pas une application elevee (admin) si Palisades ne l'est pas ; a valider en runtime.

## ADR-070 - Fondu croise Ambient, touche Win en capture, export/import selectif generique par chemins JSON (2026-12-22, accepte)

Decision : (1) UI Ambient : la carte "Ambient Schedule" separee regroupe le planning et le fondu dans la page Ambient Scene. (2) `ambient::AmbientFade` retourne une `AmbientFrame { layers: Vec<(scene_ref, opacite)>, animating }` : transition scene -> scene = ancienne couche opaque dessous + nouvelle couche par-dessus d'opacite 0 -> 1 (avec effacement de l'ancienne seulement sur les 15% finaux pour eviter tout saut de bord) ; vers/depuis None = opacite 1 -> 0 / 0 -> 1 ; `draw_ambient` prend `prev: Option<(&Settings, f32)>` et applique l'opacite via `Painter::set_opacity` par couche, textes et carte media dessines une seule fois (`Ui::set_opacity` pour la carte). (3) `hotkeys::parse_input_token` reconnait `lwin`/`rwin`/`os`/`cmd` comme modificateur Win ; le fallback egui mappe `SuperLeft`/`SuperRight` -> `LWin`/`RWin`, ne termine/annule plus sur un modificateur seul, et Win reste dans `seen` jusqu'a la touche finale ; tests hook et egui Win+K + non-declenchement Win seul. (4) Export/import selectif generique : `config_leaf_paths(value)` decouvre automatiquement les chemins de selection depuis `serde_json::to_value(AppConfig)` (chaque cle racine + chaque champ de `settings` individuellement) ; `filtered_value` construit le `RustConfig` exporte avec seulement les chemins coches (les miroirs legacy non selectionnes sont vides) ; `config_source_value` lit RustConfig / config native / ancien format .NET ; `import_selected_into` fusionne par `config_value_get/set` uniquement les chemins coches dans le JSON de la config courante puis deserialise ; l'UI gere deux ensembles de chemins decoches (export/import), charge les chemins du fichier d'import choisi (`import_file_leaf_paths`) et affiche des cases a cocher groupees (reglages par prefixe). Aucun code n'est a ajouter lors d'un nouveau champ ou d'une nouvelle section de config.

Raison : retours utilisateur : sortir le planning de la carte Ambient Scene ; le fondu ne doit pas faire disparaitre puis reapparaitre la scene mais faire une transition ; la touche Windows manque pendant l'enregistrement des raccourcis ; tout doit rester exportable et l'export/import doit permettre de cocher ce qu'on inclut sans maintenance manuelle a chaque ajout.

Consequence : aucune dependance nouvelle ; 147 tests verts (+ 2 tests reels ignores) ; version 0.3.22.

## ADR-071 - Dialogue modal Export/Import, widgets masquables et plafond/optimisation GPU Ambient (2026-12-22, accepte)

Decision : (1) L'export/import selectif quitte la carte Backup & Administration : les boutons "Export config JSON..." / "Import config JSON..." ouvrent `ConfigIoDialog` (etat runtime `config_io_dialog`) rendu par `draw_config_io_dialog` dans une `egui::Window` centree au-dessus du dashboard (chemin, cases via `config_selection_ui`, Tout/Aucun, Exporter/Importer/Annuler, messages dans le dialogue, fermeture sur succes ou X). Les chemins restent auto-decouverts par `config_leaf_paths` (aucun code par nouveau champ). (2) `Settings.desktop_hide_widgets` (defaut false) : quand `desktop_overlay_hidden` est actif, masque aussi gadgets (boucle gadget de `overlay_frame`), Dynamic Island (viewport conditionnel + menus), barre Now Playing, favoris Football et desactive leurs hit-tests ; switch dans Desk Settings, rien n'est supprime donc tout revient a l'affichage. (3) GPU Ambient : `MAX_AMBIENT_FPS = 60` + `effective_fps()` utilise par les deux planifications (viewport plein ecran et overlay), `migrate_ambient_schedule` borne `ambient_fps` a 10..60 (config reelle a 240 revenue a 60), slider 10..60 ; `add_soft_blob` passe a 2 anneaux, `draw_cloud_deck` a 3 blobs et segments 18/12, bancs rain2/thunderstorm2 reduits (10/11/8 et 10/12/9), pluie `draw_rain2_precip` 120/80/42/16 gouttes.

Raison : retours utilisateur : les cases d'export/import doivent s'ouvrir dans un menu et non rester dans la page ; pouvoir choisir de fermer aussi les widgets avec les conteneurs ; la scene Ambient consomme trop de GPU (config reelle a 240 FPS, ~200 blobs de nuages transparents superposes).

Consequence : aucune dependance nouvelle ; 150 tests verts (+ 2 tests reels ignores) ; version 0.3.23. GPU a reverifier en runtime (le plafond 60 FPS divise la cadence par 4 sur la config actuelle).

## ADR-072 - Drag & drop externe sur l'overlay, plafond 30 FPS et allege de la scene Ambient (2026-12-23, accepte)

Decision : (1) Le drop de fichiers externes est traite dans le viewport overlay (`PalisadesApp::overlay_frame` -> `handle_dropped(ctx, pointer, sw, sh)`) et non plus dans `update_impl` sur la fenetre hote 1x1 ; `overlay_frame` recoit l'input egui de la fenetre overlay (winit enregistre l'IDropTarget sur chaque fenetre) et le pointeur vient de `dwm::cursor_pos()`. `drop_external_paths` choisit le panneau Android ouvert (`android_panel_rect`) ou le conteneur sous le curseur (`container_at_drop_pos_for_desktop`), sinon le premier conteneur visible (ou en cree un) ; un Folder Portal copie reellement les fichiers dans son dossier (`shell::copy_paths_into` = `SHFileOperationW(FO_COPY)`), les conteneurs classiques/Android ajoutent des raccourcis sans doublon (nom `.lnk`/`.url` sans extension), et rien n'est fait si le bureau est masque. (2) GPU Ambient : `MAX_AMBIENT_FPS = 30` (le cout dominant mesure est la composition Windows d'une fenetre transparente plein ecran : ~4 % du moteur 3D a 60 fps meme avec une scene reduite a 1 % de l'ecran, ~2 % a 30 fps), `effective_fps()` et `migrate_ambient_schedule` bornent a 10..30 (les configs 240/60 reviennent a 30), le repaint de fondu suit la meme cadence, slider 10..30 ; `multisampling` passe de 4 a 0 (egui feutre ses formes, les blobs/nuages ont des bords alpha) ; `add_soft_blob` segments min 8, `draw_cloud_deck` a 2 blobs par nuage (masse elargie + crete eclairee), bancs reduits (rain2 8/8/6, thunderstorm2 8/9/6, rain 8), `draw_rain2_precip` 5 rideaux / 96+64+32+12 gouttes / 36 eclaboussures, `draw_rainfield` 190/110 (heavy) et 140/70, franges/reflets reduits.

Raison : retours utilisateur : meme a 60 FPS la scene Ambient consomme ~10 % du GPU (6900 XT) ; impossible de glisser des fichiers/dossiers depuis l'Explorateur dans l'overlay/les conteneurs (le code lisait les drops sur la fenetre hote 1x1, jamais sur le viewport overlay).

Consequence : aucune dependance nouvelle ; 153 tests verts (+ 2 tests reels ignores) ; version 0.3.24. Mesure runtime avec le compteur Windows `GPU Engine` (moteur 3D) sur la config reelle `rain2` : ~8 % -> ~3 % apres MSAA 0 + 30 FPS + scene allegee (CPU ~0,43 -> ~0,23 coeur). Le glisser-deposer reel depuis l'Explorateur reste a valider visuellement (chemin OLE/winit non automatisable sans souris) ; la logique de cible, de copie portail et la lecture de l'evenement egui sont couvertes par tests headless.

## ADR-073 - Ambient overlay opaque dans un viewport differe dedie + throttle d'inactivite (2026-12-23, accepte)

Decision : (1) Quand l'Ambient cible `overlay` est opaque (`!ambient_transparent_bg`) et sans carte Now Playing (`!ambient_media_enabled`), `ambient_overlay_uses_deferred` route le rendu vers un viewport egui differe dedie (`palisades_ambient_overlay_deferred`, `Context::show_viewport_deferred`, callback `Send + Sync + 'static` lisant un instantane `Arc<Mutex<Option<Arc<AmbientDeferredFrame>>>>` mis a jour a chaque passe root) au lieu de le dessiner dans la fenetre overlay immediate `WS_EX_LAYERED` : `overlay_frame` ne demande plus de rafraichissement a la cadence Ambient (seule la fenetre differee s'auto-planifie par `request_repaint_after`), le root ne se reveille plus qu'a la minute suivante (planning), pendant le fondu, sur interaction ou au housekeeping 2 s. (2) `platform::dwm::enforce_ambient_bottom_window` style la fenetre opaque non-layered et non-activable (`WS_EX_NOACTIVATE`, tool window, sans bordure ni coins arrondis, retire WS_EX_LAYERED/TRANSPARENT/APPWINDOW) et l'insere juste derriere `Palisades Overlay` (`SetWindowPos(hwnd, overlay, ...)`, reaffirme au housekeeping de `logic()` et `update_impl()`), pour que conteneurs, icones, gadgets et Island restent dessines au-dessus ; la suspension (plein ecran) vide l'instantane, reinitialise le style et eframe ferme le viewport. (3) `ambient::frame_interval_us(settings, idle_ms)` : au-dela de `IDLE_THROTTLE_MS = 60 s` sans entree utilisateur (`GetLastInputInfo`), la cadence est plafonnee a `IDLE_AMBIENT_FPS = 10` ; le viewport differe est reveille immediatement (`request_repaint_of`) quand l'intervalle change ; applique a l'overlay, au viewport differe, au fondu et a la fenetre `screen`. Les cas fond transparent et carte media gardent l'ancien chemin dans l'overlay (transparence sur le fond d'ecran Windows et clics sur la carte).

Raison : l'utilisateur trouvait que l'Ambient consommait encore trop de GPU pour le rendu propose ; les mesures 0.3.24 montraient qu'environ 1,8 % du moteur 3D etait la composition Windows de la fenetre overlay layered vide a 30 FPS (meme bureau masque) et que `show_viewport_immediate` reevaluait tous les viewports a chaque frame.

Consequence : aucune dependance nouvelle ; 155 tests verts (+ 2 tests reels ignores) ; version 0.3.25. Mesure runtime sur la config reelle `rain2` cible overlay opaque a 30 FPS (compteur Windows `GPU Engine`, moteur 3D) : environ 3,1-3,3 % -> environ 2,2 % (-30 %), CPU environ 0,32 -> 0,04-0,05 coeur (-85 %) ; apres 60 s sans entree, environ 0,8 % de GPU 3D, retour a ~2,2 % des la reprise d'activite. Z-order verifie par enumeration Win32 : `Palisades Overlay` juste au-dessus de `Palisades Ambient Overlay`. Le rendu visuel de la scene derriere l'overlay (icones/conteneurs par-dessus) reste a confirmer a l'oeil. Le test headless du curtain bas dependait du curseur reel (survol d'onglet = ouverture) : ajout d'une surcharge de curseur `#[cfg(test)]` (`dwm::set_test_cursor`) pour le rendre deterministe.
## ADR-075 - Retour arrière de l'Ambient Scene logiciel (2026-12-23, accepte)

Decision : annuler la 0.3.26 (revert du commit e88f995) : suppression du worker de rendu logiciel window/ambient_soft.rs, des fenetres GDI source / fond opaque et du thumbnail DWM, retour du viewport differe opaque dedie de la 0.3.25 pour l'Ambient cible overlay opaque ; le cache d'icone pp_icon_data ajoute en 0.3.26 est retire avec le revert. Les cas fond transparent / carte Now Playing gardent le chemin overlay. L'ADR-074 de la 0.3.26 reste dans l'historique git mais n'est plus dans l'arbre courant.

Raison : demande explicite de l'utilisateur de revenir en arriere pour Ambient Scene apres la 0.3.26.

Consequence : aucune dependance nouvelle ; 155 tests verts (+ 2 tests reels ignores) ; version 0.3.27. Comportement et mesures de nouveau ceux de la 0.3.25 (GPU 3D ~2,2 % actif, ~0,8 % inactif a 10 FPS, CPU ~0,04-0,05 coeur, RAM ~456 Mo privee).
## ADR-076 - Correctif rangee blanche 1 px en haut de l'Ambient Scene (2026-12-25, accepte)

Decision : dans `platform::dwm::enforce_ambient_bottom_window`, la fenetre `Palisades Ambient Overlay` recoit le rectangle de `Palisades Overlay` avec le bord haut decale d'1 px vers le haut (`top - 1`, memes gauche/droite/bas), via `SetWindowPos` garde par comparaison avec `window_rect` pour ne rien refaire quand le rect est deja bon. Sous Windows, le client d'une fenetre winit sans decoration commence 1 px sous le bord haut du HWND (observe : `ClientToScreen(0,0) = (x, y+1)`, `inner_rect = [0,1]-[4480,1440]` pour `outer = [0,0]-[4480,1439]`) ; la rangee 0 du HWND n'etait donc jamais peinte par le rendu egui/GL de la fenetre opaque et restait claire (barre blanche de 1 px sur toute la largeur, visible uniquement avec Ambient Scene puisque les autres cas restent dans l'overlay transparent). En remontant le bord haut d'1 px, la zone client (meme hauteur 1439, meme bord bas) couvre la rangee 0 de l'ecran ; la rangee du bas hors overlay (marge 1 px anti-detection plein ecran) est inchangee.

Raison : signalement utilisateur : barre blanche de 1 px tout en haut de l'ecran, sur toute la largeur, visible uniquement quand Ambient Scene est active (Rain 2, cible Overlay).

Consequence : aucune dependance nouvelle ; 155 tests verts (+ 2 tests reels ignores) ; version 0.3.28. Verification runtime : fenetre `Palisades Ambient Overlay` rect=(0,-1,4480,1439), client=(0,0)-(4480,1440), la rangee visible en haut de l'ecran (rangee locale 1) porte les couleurs de la scene (32,30,54) au lieu du clair (191-214) ; bord bas inchange.
## ADR-077 - Ordre Overlay > Ambient maintenu lors de la focalisation clavier (2026-12-25, accepte)

Decision : dans `platform::dwm::focus_keyboard`, apres avoir envoye `Palisades Overlay` au fond (`SetWindowPos(hwnd, HWND_BOTTOM, ...)` sur pression souris pour donner le focus clavier sans faire remonter l'overlay), la fenetre `Palisades Ambient Overlay` est immediatement replacee juste derriere l'overlay (`SetWindowPos(amb, Some(hwnd), SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOOWNERZORDER)`). Corrige aussi `enforce_ambient_bottom_window` pour utiliser `window_rect` en (x, y, largeur, hauteur) : rectangle voulu = (x, y-1, largeur, hauteur+1), SetWindowPos avec la largeur/hauteur directes (fini le decalage de 1 px compare en boucle).

Raison : signalement utilisateur : avec Ambient Scene active, un clic sur l'overlay vide enleve les raccourcis/conteneurs (probleme de focus). Reproduction par Win32 : `SetWindowPos(overlay, HWND_BOTTOM)` place `Palisades Ambient Overlay` (opaque, sans GL) AU-DESSUS de l'overlay transparent ; elle masque alors raccourcis/conteneurs et intercepte les clics jusqu'a ce que le housekeeping (toutes les 2 s) replace l'Ambient derriere l'overlay. Verification par enumeration z-order : apres `overlay -> HWND_BOTTOM` l'ordre devient Ambient (z#275) > Overlay (z#276) ; apres `ambient -> Some(overlay)` l'ordre revient Overlay (z#275) > Ambient (z#276). Le correctif 0.3.28 (remontee d'1 px) reste en place.

Consequence : aucune dependance nouvelle ; 155 tests verts (+ 2 tests reels ignores) ; version 0.3.29.
## ADR-078 - Reparation du mojibake UTF-8/Windows-1252 des noms et chemins (2026-12-25, accepte)

Decision : ajout de `core/encoding.rs` : `repair_mojibake(s)` applique jusqu'a 6 fois la conversion caracteres -> octets Windows-1252 -> UTF-8 valide, uniquement si chaque etape raccourcit strictement la chaine (donc une chaine propre avec accents, grec, emoji n'est jamais modifiee) ; `repair_existing_path(s)` ne remplace un chemin que si le chemin brut n'existe pas et qu'une couche decodee correspond a un fichier/dossier reellement present. Branchements : `Item::display_name` (tous les libelles UI, recherche, tri), `refresh_desktop_icons`, `handle_dropped`, `item_from_path`, renommage initial du bureau, `import_legacy::map_item`/`parse_shortcuts_json`, et `AppConfig::repair_legacy_text` (conteneurs, raccourcis, defauts, snapshots, `desktop_icon_positions`) appele par `AppConfig::load`, `import_from` et `import_selected_into`.

Raison : les raccourcis TcNo Account Switcher de l'utilisateur (`Switch to [HΛP] vausca [Steam].lnk`) apparaissaient avec des noms mojibakes sur plusieurs couches (UTF-8 relu en Windows-1252 a chaque ancienne sauvegarde .NET/TcNo) et en double avec des icones differentes (un ancien et un nouveau .lnk crees par TcNo, le nouveau pointant son icone sur lui-meme). Demande utilisateur : les caracteres speciaux doivent passer.

Consequence : aucune dependance nouvelle ; 158 tests verts (+ 2 tests reels ignores, 3 tests encoding : accents, symboles grecs, chemins speciaux sur disque) ; version 0.3.30. Les fichiers .lnk physiquement en double sur le Bureau (ancien du 18/06 et nouveau du 25/12 15:39 cree par TcNo) ne sont pas supprimes automatiquement : Palisades affiche desormais leur nom d'origine `[HΛP]` et resout les chemins vers le fichier existant.
## ADR-079 - Win+D : overlay replace juste au-dessus de la fenetre du bureau (2026-12-25, accepte)

Decision : ajout dans `platform::dwm` de `desktop_icons_host_window()` (Progman sous Win11 24H2+, sinon WorkerW visible contenant SHELLDLL_DefView) et de `stack_overlay_above_desktop()` : l'overlay est insere juste au-dessus de la fenetre du bureau (sous le voisin situe au-dessus d'elle, ou en haut de la bande non-topmost si le bureau a ete remonte par Show Desktop) et `Palisades Ambient Overlay` est replace juste derriere l'overlay. Tous les chemins qui enviaient l'overlay en `HWND_BOTTOM` (`focus_keyboard`, `set_window_rect`, `restore_and_bottom`, `send_to_bottom`, housekeeping) passent par ce placement. Un hook WinEvent `EVENT_SYSTEM_FOREGROUND` (feature `Win32_UI_Accessibility` du crate windows deja present, `SetWinEventHook` WINEVENT_OUTOFCONTEXT) poste le reveil UI existant a chaque changement de fenetre au premier plan ; `logic()` consomme l'evenement et replace l'overlay immediatement, sans polling ajoute. Filet : housekeeping 2 s inchange. L'Ambient Overlay est restaure s'il est minimise et son sous-classement `install_no_minimize` est pose des sa creation.

Raison : signalement utilisateur : Win+D fermait l'overlay Palisades. Sous Windows 11, Show Desktop remonte la fenetre du bureau (Progman/WorkerW) au-dessus des fenetres normales ; l'overlay restait visible mais passait derriere le fond d'ecran, et le housekeeping le renvoyait en `HWND_BOTTOM` (donc sous le bureau remonte). Le hook de minimisation existant ne voyait rien car l'overlay n'etait pas minimise, seulement recouvert.

Consequence : aucune dependance nouvelle (seule une feature du crate windows deja utilise) ; 158 tests verts (+ 2 tests reels ignores) ; version 0.3.31. Verifie en runtime : pendant Win+D, l'overlay est replace au-dessus du bureau (logs `stack_overlay_above_desktop`), reste visible a l'ecran, puis revient en bas de z-order normal ; l'ordre `Overlay > Ambient > bureau` est conserve.
## ADR-080 - Fuite de threads SMTC : une seule operation en vol (2026-12-25, accepte)

Decision : dans `platform/smtc.rs`, l'acquisition du `GlobalSystemMediaTransportControlsSessionManager` ne fait plus de cycle timeout 1,5 s + `Cancel` + nouvelle `RequestAsync` toutes les 2 s. Le worker garde une seule operation en vol et attend sa completion sans polling via `pollster::block_on(op)` (thread parque) ; seul un echec immediat de `RequestAsync` ou de l'operation est retente, avec backoff exponentiel 2 s -> 60 s. En parallele, `icons/extract.rs::MAX_ICON_DIM` passe de 128 a 96 px (icones affichees 52 px en config, max 72 px) pour reduire les textures et mipmaps d'environ 44 %.

Raison : audit memoire demande par l'utilisateur. Mesure sur le processus apres ~3 h : WS 360 Mo / prive 594 Mo / 789 threads dont 769 bloques en Wait/LpcReply / 4463 handles, alors qu'au lancement il etait a ~278 Mo WS / ~405 Mo prives / ~20 threads. Les threads naissaient a raison d'un toutes les ~3,5 s pendant 45 min (16:54:19 -> 17:39:18), exactement la cadence de la boucle SMTC (attente 1,5 s + sleep 2 s), chaque `RequestAsync` annule laissant un thread WinRT/RPC bloque ; le service SMTC ne repondait jamais (595 timeouts dans la session, 0 "manager ready").

Consequence : aucune dependance nouvelle ; 158 tests verts (+ 2 ignores) ; version 0.3.32. Verifie en runtime : au lancement puis apres 1 min, 23 threads (1 seul LpcReply correspondant a l'unique operation SMTC en attente), 532 handles, WS ~274 Mo / prive ~393 Mo stables, log unique "smtc manager wait" au lieu de "timeout, retry" toutes les 15 s. Si le service SMTC reste fige, le worker attend cette unique operation (zero CPU, un seul thread) au lieu d'empiler les tentatives ; les controles media restent indisponibles comme avant, sans fuite.

## ADR-081 - Dashboard : navigation a deux niveaux (categories puis pages) (2026-12-25, accepte)

Decision : le menu lateral unique de 220 px est remplace par deux colonnes a gauche : un rail principal de 124 px (logo compact + 4 categories : Desktop, Appearance, Plugins, System) et un sous-menu de 196 px (recherche globale en haut, pages de la categorie active, Restart Palisades en bas). Un seul tableau `DASH_NAV_PAGES` (categorie, page, libelle, icone, cle texture) dans `src/app/dashboard.rs` pilote le rail, le sous-menu et la recherche ; la categorie active est derivee de la page courante (`dash_category_of`), sans etat persiste. Cliquer une autre categorie vide la recherche globale et ouvre sa premiere page visible (`dash_first_page`, en respectant les plugins desactives) ; cliquer une page du sous-menu navigue simplement. En mode recherche, le sous-menu affiche les resultats de toutes les pages comme avant (recherche `search_result_row` resserree a 14 px de marge). Largeur mini de la fenetre Dashboard portee de 900 a 950 px pour que la page Dashboard (colonne droite 340 px) garde sa largeur utile. Libelles FR ajoutes dans `extra_fr.json` (Plugins, Systeme) ; les autres venaient deja des dictionnaires .NET.

Raison : demande utilisateur : le dashboard a trop d'options et la barre de recherche etait le seul moyen de retrouver une page hors de la grande liste unique ; il proposait un menu a gauche puis un second petit menu a gauche.

Consequence : aucune dependance nouvelle ; rien change cote config persistee ; 160 tests verts (+ 2 reels ignores) dont 2 nouveaux (regroupement complet des pages + clic headless categorie puis sous-page) ; version 0.3.33. Validation visuelle par l'utilisateur a faire (pas de capture).

## ADR-082 - Retour sidebar unique + sommaire de categories repliable par page (2026-12-25, accepte ; remplace ADR-081)

Decision : ADR-081 (rail de categories + sous-menu de pages) est retire : la sidebar d'origine de 220 px revient (logo, recherche globale, liste des pages, Restart Palisades, App Settings) et la largeur mini de fenetre repasse a 900 px. A la place, chaque page du dashboard dispose d'un sommaire de categories a gauche : un bouton « Categories » en haut de la page ouvre/ferme un panneau `dash_page_toc` de 236 px, ferme par defaut (`dash_toc_open = false`, referme au changement de page). Le panneau liste les cartes de la page (`DASH_TOC_CARDS` : ordre reel des cartes par page, avec filtrage des cartes conditionnelles Android Folder / Configure SVG selon le conteneur selectionne) ; chaque categorie est repliable (`dash_toc_expanded: HashSet<(DashPage, String)>`, une seule ouverte a la fois, fermee par defaut) et affiche ses reglages issus de `DASH_SEARCH_INDEX`. Cliquer une categorie deplie et cible la carte (scroll via `dash_scroll_target` + surbrillance du titre par `dash_highlight_label`) ; cliquer un reglage cible le libelle exact (scroll + surbrillance ~2 s deja en place). Les cartes de la page restent visibles ; les pages a carte unique ou sans carte n'affichent pas le bouton. Libelles FR ajoutes : Categories, info-bulle.

Raison : precision de l'utilisateur : la demande portait sur les categories a l'interieur de chaque page (ex. Defaults, Settings) et non sur une navigation entre pages. Le menu doit etre replie par defaut, l'utilisateur l'ouvre a gauche pour naviguer dans les categories, et un clic focus l'endroit correspondant dans la page ; la sidebar d'origine doit rester et les cartes de la page doivent rester visibles.

Consequence : aucune dependance nouvelle ; config inchangee ; 160 tests verts (+ 2 ignores), tests adaptes (regroupement des cartes/reglages par page + ouverture du menu, clic categorie et clic reglage ciblant le bon libelle en headless) ; version 0.3.34. Validation visuelle par l'utilisateur a faire.

## ADR-083 - Bouton Categories en accent plein (2026-12-25, accepte)

Decision : dans la barre de recherche de page du dashboard, le bouton « Categories » (FR « Categories ») passe du bouton egui neutre a un `egui::Button` rempli en ACCENT (#7DD3FC) avec texte GUI_BG sombre, gras, et bordure ACCENT. Meme action (ouvre/ferme le panneau `dash_page_toc`), meme visibilite (pages avec au moins 2 cartes).

Raison : demande utilisateur : le bouton doit etre beaucoup plus mis en avant, juste en changeant la couleur, pour que l'utilisateur voie immediatement qu'il peut cliquer la pour ouvrir le menu des categories.

Consequence : aucun changement fonctionnel ; 160 tests verts (+ 2 ignores) ; version 0.3.35. Validation visuelle par l'utilisateur a faire.

## ADR-084 - Caracteres chinois : police de secours Microsoft YaHei + mojibake C1 (2026-12-26, accepte)

Decision : `install_system_fonts` charge `C:\Windows\Fonts\msyh.ttc` (Microsoft YaHei) et l'ajoute en fin des familles Proportional et Monospace avant la capture du fallback (donc aussi present dans semibold et light). Dans `core/encoding.rs`, `cp1252_byte` mappe desormais tout U+0000..U+00FF vers son octet homonyme, y compris les controles C1 U+0080..U+009F qui representent les octets non definis de Windows-1252 (0x81, 0x8D, 0x8F, 0x90, 0x9D). Ajout de tests : mojibake UTF-8 chinois simple, double et mixte FR/chinois + chinois propre inchange, et rendu headless du nom `小米驹龘8E5一键解锁BL`.

Raison : question utilisateur « et les caracteres chinois ? » apres le correctif mojibake 0.3.30. Les noms chinois propres n'etaient pas decodes (donc pas casses par encoding), mais aucune police de l'interface (Segoe UI, Segoe UI Symbol, polices par defaut egui) ne contient de glyphes CJK : le dossier chinois du Bureau s'affichait en cases/tofu. Par ailleurs le mojibake UTF-8 de textes chinois contient souvent les octets 0x8F/0x8D/0x81 qui revenaient en controles C1, refuses par l'ancien `cp1252_byte`, donc la reparation echouait pour le chinois.

Consequence : environ +20 Mo de memoire pour les donnees de police (msyh.ttc), aucune dependance nouvelle ; 162 tests verts (+ 2 ignores) ; version 0.3.36. Verification visuelle par l'utilisateur (nom chinois sur le Bureau / dans les conteneurs).

## ADR-085 - Win+D : placement colle au bureau + reaffirmation differee (2026-12-27, accepte ; complete ADR-079)

Decision : `stack_overlay_above_desktop` n'utilise plus l'heuristique « bureau remonte = voisin topmost » : il insere toujours `Palisades Overlay` juste au-dessus de la fenetre hote du bureau (`SetWindowPos(ov, Some(above_host))`, ou HWND_TOP si absent) et `Palisades Ambient Overlay` juste derriere l'overlay, que le bureau soit au fond ou remonte. Apres chaque evenement premier plan ou minimisation, `logic()` lance une reaffirmation differee sans polling : `overlay_restack_deadline` + `overlay_restack_left = 3`, appels a `stack_overlay_above_desktop` a ~180 ms, ~440 ms et ~700 ms via `ctx.request_repaint_after`.

Raison : Win+D restait casse malgre 0.3.31. Sonde z-order pendant Win+D : le shell remonte Progman quelques centaines de ms apres l'evenement `EVENT_SYSTEM_FOREGROUND` ; a l'instant de l'evenement, le voisin de Progman est une fenetre IME cachee en bas du z-order, l'ancien code croyait le bureau non remonte et deplacait l'overlay tout en bas, puis Progman remontait au-dessus (z: Progman 31, Overlay 227). Le placement est desormais recalcule plusieurs fois pendant/apres la transition.

Consequence : aucune dependance nouvelle ; 162 tests verts (+ 2 ignores) ; version 0.3.37. Verifie en runtime avec une sonde z-order : overlay au-dessus de Progman avant, pendant Win+D et apres restauration.

## ADR-086 - Mise a jour automatique : installation silencieuse + relance sans clic (2026-12-28, accepte ; complete ADR-047)

Decision : le worker `net/update.rs` continue de verifier au demarrage et toutes les 6 h et de telecharger `Palisades_setup.exe` dans `%TEMP%`. Quand `UpdateEvent::Ready` arrive, `poll_channels` met l'etat en `UpdateStatus::Installing` et arme `pending_update_install` (version, chemin, echeance = maintenant + 2 s, `AUTO_INSTALL_DELAY`). `App::logic()` (qui tourne aussi en mode Performance / fenetre masquee) verifie l'echeance sans polling via `request_repaint_after` : il sauvegarde la config, restaure les icones du bureau, ecrit le marqueur `%APPDATA%\Palisades\update_attempt.json` (`{version, attempted_at}`), lance l'installeur avec `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-`, puis ferme l'app. Cote installeur (`installer/Palisades.iss`), une deuxieme entree `[Run]` avec `Check: WizardSilent` relance `{app}\Palisades.exe --autostart --restart` en fin d'installation silencieuse ; l'installeur fait deja `taskkill /F /IM palisades.exe /T` avant de copier les fichiers. Anti-boucle : `auto_install_allowed_at` refuse de retenter la meme version pendant `AUTO_INSTALL_COOLDOWN_SECS` (30 min) apres une tentative, et `pending_update_install` empeche les doublons dans la meme session ; le bouton manuel `Restart & update to vX` et l'erreur `Auto-update failed: ...` restent en secours.

Raison : demande utilisateur : mise a jour automatique « sans manuel », sans avoir a ouvrir le dashboard ni cliquer sur Restart & update. Le telechargement etait deja silencieux mais l'installation attendait un clic ; l'installation silencieuse Inno avait `skipifsilent` sur l'entree de relance, donc l'app restait fermee apres MAJ.

Consequence : aucune dependance nouvelle ; 164 tests verts (+ 2 ignores : cooldown/marqueur anti-boucle et etat Installing) ; version 0.3.38. La premiere version equipee (0.3.38) devra etre lancee une derniere fois manuellement ; les releases suivantes s'installeront seules (relance en `--autostart`, dashboard ferme).

## ADR-087 - README bilingue, licence MIT et rafraichissement visuel du dashboard (2026-12-28, accepte)

Decision : documentation republiee : `README.md` anglais complet (badges, logo, fonctionnalites detaillees, auto-update, chemins, build, liens docs), `README.fr.md` francais, `LICENSE` MIT (reprise du fichier de la branche `main`, copyright 2022 Xavier Stouder) et `docs/ARCHITECTURE.md` remis a jour (fenetres, modules, threads, persistance, auto-update, garde-fous). Cote interface, seul le dashboard change, sans modifier les dispositions ni les comportements : palette plus contrastee (`GUI_BG #0E1319`, `SIDEBAR_BG #0D131A`, `GUI_CARD #151C25`, `GUI_BORDER #243244`, `MUTED #93A6B8`, `SMALL #64798E`), fond degrade vertical dans la zone centrale, barre laterale et barre de titre assombries avec bordures 1 px, onglet actif de la sidebar en pilule arrondie 8 px avec barre accent 3x20, cartes arrondies 10 px, widgets egui arrondis 8 px (`WidgetVisuals.corner_radius`), cases a cocher et sliders arrondis avec remplissage accent, boutons reduire/fermer en pilule au survol (croix rouge). Les constantes Accent/Texte et le bouton Categories restent inchanges.

Raison : demande utilisateur (« faire un beau readme etc, et si jamais changer le design de l'app si y'a un truc qui t'arrange pas »). Le README existant datait du portage .NET, ne couvrait pas Ambient Scene, Macros, Private Box, multi-ecrans, CJK, auto-update, et la licence MIT etait absente du depot (badge en 404). Le dashboard Arctic Shelter etait encore carre (coins 0 partout) et peu contraste sur les textes secondaires.

Consequence : aucune dependance nouvelle ; 164 tests verts (+ 2 ignores) ; version 0.3.39. Validation visuelle du dashboard par l'utilisateur.

## ADR-088 - Captures d'ecran reelles dans le README et texte allege (2026-12-28, accepte)

Decision : ajout de `docs/screenshots/` avec des captures reelles de l'application Rust : `dashboard.png` (page Dashboard), `dashboard-containers.png` (reglages Containers sur le conteneur Everyday), `dashboard-themes.png` (Themes Manager) et `ambient-scene.jpg` (scene Aurora avec Dynamic Island). Elles sont prises avec une configuration de demonstration temporaire (conteneurs Everyday / Work & Tools / Creative / Quick Tools, raccourcis vers des outils Windows standards, macros d'exemple) passee via `%APPDATA%` pour ne publier aucune donnee personnelle. Le README anglais et francais est allege : suppression des longues listes d'options et tableaux de chemins, ajout d'un bloc Apercu visuel mis en avant, fonctionnalites resumees en une ligne chacune.

Raison : retour utilisateur : sans captures d'ecran, impossible de savoir a quoi ressemble l'application ; et le README ne doit pas etre alourdi par des options qui vont de soi pour ce type d'outil.

Consequence : aucune dependance nouvelle, aucun changement de code applicatif ; 164 tests verts (+ 2 ignores) ; version 0.3.40.

## ADR-089 - README : restauration des GIF et apercus de widgets herites (2026-12-28, accepte ; complete ADR-088)

Decision : les demonstrations visuelles de l'ancien README sont reintroduites dans les sections courtes de `README.md` et `README.fr.md` : GIF des curtains gauche et bas, apercu conteneurs + gadgets, GIF Android folder, Radio, Football (cartes sombres + GIF lignes classiques), Now Playing + barre taskbar, Discord Rich Presence, Dynamic Island (widgets + themes). Les medias restent servis depuis `main/documentation/medias` (verifies HTTP 200, 14 fichiers) ; les captures reelles Rust de `docs/screenshots/` (ADR-088) restent en tete et dans Dashboard / Ambient Scene.

Raison : retour utilisateur : les GIF de conteneurs, Android folder, curtains et widgets (dont Football) etaient presents dans l'ancien README et doivent rester visibles pour montrer l'application.

Consequence : documentation uniquement ; 164 tests verts (+ 2 ignores) ; version 0.3.41.

## ADR-090 - Now Playing : 4 surfaces (Glass, Mica, Transparent, Minimal) et palette neutre par defaut (2026-12-28, accepte ; complete ADR-089)

Decision : `src/gadgets/nowplaying.rs` rend la carte Now Playing avec une surface selectionnable (`nowplaying_style` : Glass, Mica, Transparent, Minimal) et resout la palette via `resolve_style` : `nowplaying_neutral_colors` (defaut `true`) fournit une palette neutre propre a chaque surface (blanc/gris/anthracite), les couleurs configurees restant appliquees quand l'option est desactivee. La barre Now Playing epinglee reutilise la meme resolution de palette et les memes surfaces (voile/ombre/rayon). L'application raccourcit le nom SMTC (`Brave.UserData.Profile1` -> `Brave`) pour l'affichage, sans toucher aux sources de pin. Reglages exposes dans le dashboard et le menu clic droit du widget.

Raison : retour utilisateur : proposer plusieurs designs (dont transparent et mica) avec des couleurs neutres plutot que la palette rose/bleu personnalisee heritee.

Consequence : nouveaux champs de config avec serde defaults (aucune migration destructive, les couleurs existantes sont conservees), 2 tests supplementaires (noms d'app, palettes/styles) ; 166 tests verts (+ 2 ignores) ; version 0.3.42. Captures comparatives dans `docs/screenshots/nowplaying-styles.png`.

## ADR-091 - Barre Now Playing sur la taskbar + delai de grace plein ecran (2026-12-28, accepte)

Decision : la barre Now Playing epinglee est dimensionnee et positionnee sur la barre des taches : hauteur = hauteur de taskbar deduite de `dwm::work_area_bottom()` (clamp 44..64 pts, repli 48 si taskbar absente/auto-hide), collee au bas du moniteur principal (plus de fenetre 52 pts a `height - 104`), contenu interne recale (vpadding 1 px, pochette 36 px, barre de progression a 4,5 px du bas). Le mode Performance plein ecran passe par `fullscreen_grace_decision` : il faut `pause_fullscreen_delay_secs` (defaut 5 s, reglable 0..60 s, 0 = immediat) de plein ecran continu pour suspendre ; quitter le plein ecran avant annule l'attente. Pendant l'attente seulement, le controle passe de 2 s a 120 ms pour annuler/reactiver vite, sans polling au repos.

Raison : retour utilisateur : la barre epinglee flottait au-dessus de la taskbar au lieu d'etre dessus, et la pause plein ecran se declenchait instantanement (genant si on refocalise avant).

Consequence : aucun champ supprime, un nouveau reglage avec defaut 5 s ; 1 test supplementaire (grace/cancel/0/desactive) ; 167 tests verts (+ 2 ignores) ; version 0.3.43.

## ADR-092 - Barre Now Playing pilotable (menu popup, deplacement, largeur, hauteur, coins arrondis), radius du widget et retour apres Win+D (2026-12-28, accepte)

Decision : le menu contextuel de la barre Now Playing n'est plus dessine dans l'overlay bureau (sous la taskbar) mais dans un viewport popup always-on-top dedie (`Palisades Now Playing Menu`, `np_bar_menu_id`), sur le meme modele que le menu Dynamic Island : il s'applique donc vraiment (style, neutre, source, elements, largeur 420..1100 px, hauteur auto/44/56/72, coins arrondis 0..40, centrer, reset). Trois champs de config avec serde defaults sont ajoutes : `nowplaying_bar_width` (580), `nowplaying_bar_height` (0 = hauteur taskbar), `nowplaying_bar_corner_radius` (20), plus `nowplaying_bar_pos_x` (None = centre). Les regles de geometrie sont des fonctions pures testees (`nowplaying::bar_layout`, `nowplaying::bar_height`) partagees entre la creation du viewport et le rendu. La barre se deplace par glisser du fond (double-clic recentre), s'etire par la poignee a points, et le dashboard (Now Playing -> Taskbar bar) expose les memes reglages. Le rayon de la carte Now Playing (widget bureau et Island) utilise `effective_radius` : surcharge `radius`/`corner_radius` du gadget si fournie, sinon rayon auto de la surface. `dwm::raise_floating_windows()` remet les fenetres flottantes (barre, menu, Island) en tete de la bande topmost apres un evenement minimise/premier plan, en complément de `stack_overlay_above_desktop`, pour survivre a Win+D.

Raison : retour utilisateur : le clic droit et les reglages de la barre ne faisaient rien, les coins arrondis du widget Now Playing etaient ignores, et Win+D faisait disparaitre la barre.

Consequence : aucun champ supprime ; 1 test supplementaire (geometrie barre) ; 168 tests verts (+ 2 ignores) ; version 0.3.44.

## ADR-093 - Adaptation toutes resolutions/DPI, barres minimalistes et contenu redimensionnable (2026-12-28, accepte ; complete ADR-092)

Decision : la hauteur de la barre des taches n'est plus deduite d'un `work_area_bottom / ppp` suppose en haut d'ecran mais de l'inset bas entre le moniteur principal et sa zone de travail (`dwm::taskbar_height_px`, converti en points par ppp), fiable en multi-ecrans et a tout DPI. `nowplaying::bar_height` suit la hauteur reelle de la taskbar (24..=72, 48 si absente/auto-hide) et les hauteurs personnalisees vont de 24 a 240 ; `bar_layout` accepte 240..=largeur ecran. Le contenu de la barre est calcule par `bar_content_k(hauteur, nowplaying_bar_scale)` (0.72..=2.4 x 0.6..=1.8) avec un ajustement de largeur (0.82..=1.0), pochette masquee sous 250 px et boutons precedent/suivant masques sous 360 px. Nouveau champ `nowplaying_bar_scale` (defaut 1.0), menu et dashboard exposes (Largeur, Hauteur, Content scale, Coins arrondis, Pleine largeur, Centrer, Reset). Les sliders de position/taille des gadgets utilisent `desk_size` (bureau virtuel) au lieu de 2560x1440 fixes, et la fenetre dashboard est plafonnee a l'ecran. Les fenetres flottantes sont reaffirmees au-dessus de la taskbar via `raise_floating_windows` au demarrage et au housekeeping (2 s), en plus des evenements Show Desktop.

Raison : demande utilisateur : verifier l'adaptation a toutes les resolutions, supporter les barres de taches minimalistes (Minimal, TaskbarSlim, Compact) avec taille/largeur reglables, et tester Palisades au complet.

Consequence : aucune dependance nouvelle, aucun champ supprime ; 2 tests supplementaires (matrice resolutions/DPI, rendu barre 4 styles x 3 layouts x 3 tailles) ; 170 tests verts (+ 2 ignores) ; version 0.3.45. Verification visuelle : matrice 8 variantes de barre et 6 variantes de widget ; Win+D conserve la barre au-dessus de la taskbar.

## ADR-094 - Checksums SHA-256 dans la release pour l'integration Rustyard (2026-12-28, accepte)

Decision : le workflow `Release Rust` genere, apres le packaging et l'installeur, un fichier `<sha256>  <nom>` par artefact (`palisades-rust-portable.zip.sha256`, `Palisades_setup.exe.sha256`) en ASCII, et les joint a la release GitHub avec le zip et l'installeur. Le manifeste Rustyard (`registry/apps/palisades.toml` dans le depot rustyardorg/rustyard) declare l'app dans la categorie `system`, `gui = true`, `binaries = ["palisades"]`, installe le zip portable `palisades-rust-portable.zip` (x86_64 Windows) et liste des alternatives partielles honnetes (Rainmeter, Wallpaper Engine, Lively Wallpaper). Aucun changement d'application ni de dependance ; seule la chaine de publication change.

Raison : demande utilisateur : suivre les etapes Rustyard pour lister Palisades (release avec binaires preconstruits + fichier de checksum SHA-256, manifeste, validation locale, pull request).

Consequence : release 0.3.46 publiee avec les deux fichiers `.sha256` ; Rustyard peut marquer les telechargements comme verified (publisher checksum) ; 170 tests verts (+ 2 ignores).

## ADR-095 - Now Playing : decoupe DWM robuste, menu compact et proprietes du widget appliquees a la carte (2026-12-29, accepte)

Decision : `dwm::cut_top_line` verifie desormais la region reelle de la fenetre (`GetWindowRgn`/`GetRgnBox`) a chaque appel et reapplique `SetWindowRgn(0,1,w,h)` si Windows l'a perdue (Win+D, restack, plein ecran) ; il couvre aussi les menus popup Island et Now Playing, passes en fenetre outil sans bordure DWM. Le menu clic droit de la barre Now Playing regroupe tout dans `Design >` (Disposition, Style, visibilite, couleurs) puis `Source de lecture >` et les reglages de barre, sans doublon « Design » ; `menu::popup_size` tient compte de la profondeur des sous-menus imbriques. `NpOptions` gagne `opacity` (opacite du fond seulement, texte toujours lisible), `bg_override` et `border_override` : la personnalisation du widget (fond, opacite du fond, bordure, rayon) pilote la carte Now Playing elle-meme pour Glass/Mica/Transparent ; le wrapper generique n'est plus peint derriere ces styles ; Minimal garde le wrapper. `np_edit` efface aussi la selection Island pour ouvrir le widget Now Playing.

Raison : retours utilisateur : ligne blanche intermittente au-dessus de la barre Now Playing, menu clic droit bizarre (doublon Design, trop haut), et « Parametres Avances » / personnalisation du widget Now Playing sans effet sur la carte (fond/opacite/bordure ignores).

Consequence : aucun champ de config supprime ; 2 tests supplementaires (menu compact + cible d'edition, voile transparent/opacite) ; 172 tests verts (+ 2 ignores) ; version 0.3.47.

## ADR-096 - Now Playing : apparence du widget bureau independante de la barre des taches (2026-12-29, accepte)

Decision : `NpAppearance` (nowplaying.rs) resout l'apparence d'un widget Now Playing a partir de son `custom` (cles `layout`, `style`, `neutral_colors`, `dark_mode`, `show_seek_bar`, `show_controls`, `show_app_label`, `show_cover`, `bg_color`, `text_color`, `accent_color`, `buttons_color`) avec repli sur `settings.nowplaying_*`. Le widget du bureau et l'apercu Island utilisent `NpAppearance::resolve(custom, settings)` ; la barre des taches continue d'utiliser directement `settings.nowplaying_*`. Les actions de menu propres au widget sont prefixees `wnp_` et n'ecrivent que dans son `custom` (`apply_custom_menu_action`, y compris pour un widget Island seul). Le panneau de personnalisation du widget Now Playing n'edite plus que le widget (plus de controles de barre) ; la barre s'edite via son clic droit > « Edit Bar Settings... » (ouvre Desk Settings) ou la carte complete « Now Playing Bar (taskbar) » de Desk Settings.

Raison : l'utilisateur ne veut pas que le Now Playing de l'overlay et celui de la barre des taches soient le meme ; « Edit Properties » doit modifier chaque instance individuellement.

Consequence : pas de migration necessaire (un widget sans cles propres herite de l'apparence de la barre comme avant) ; 1 test supplementaire ; 173 tests verts (+ 2 ignores) ; version 0.3.48.

## ADR-097 - Now Playing : couleurs adaptatives, pochette et controles entierement personnalisables (2026-12-29, accepte)

Decision : `NpPalette::from_rgba` (nowplaying.rs) echantillonne la pochette (~64x64) et calcule moyenne, dominante, vive, douce, sombre et claire ; la palette est stockee dans `MediaState.palette` lors du decodage de la vignette (poll_channels). `NpAppearance`/`NpAdaptive` (custom du widget) exposent : adaptation des couleurs (source, intensite, assombrissement, elements cibles fond/texte/accent/boutons/bordure/halo), pochette (`cover_full`, `cover_scale`, `cover_aspect`, `cover_radius`, `cover_glow`, `cover_glow_color`, `cover_border_width`, `cover_border_color`, `cover_shadow`), boutons (`button_style` Glass/Solid/Outline/Flat/Neon, `button_scale`), texte (`text_scale`) et progression (`seek_scale`). Le fond personnalise respecte desormais la couleur/alpha choisis (plus de facteur 0.34 ni de 0.84) et choisir une couleur avec opacite 0 remet l'opacite a 100 %. Le panneau de personnalisation du widget devient un editeur complet organise en sections.

Raison : demande utilisateur de personnalisation totale du Now Playing (couleurs qui s'adaptent a la pochette, choix de la source, pochette non carree / pleine hauteur, halo et coins, styles de boutons, couleur de fond inoperante, panneau pas clair).

Consequence : aucun champ existant supprime ; nouveaux reglages stockes dans le custom du widget Now Playing (aucune migration, defauts compatibles) ; 175 tests verts (+ 2 ignores) ; version 0.3.49.

## ADR-098 - Now Playing : fond adaptatif visible meme si l'opacite etait a 0 (2026-12-29, accepte)

Decision : activer « Adapt colors to album cover » dans la personnalisation du widget Now Playing remet son opacite de fond a 100 % si elle etait a 0 %, comme le fait deja le choix d'une couleur de fond.

Raison : la config utilisateur du widget Now Playing avait une opacite a 0 % ; sans ce garde-fou le fond adaptatif et la couleur de fond restaient invisibles, ce qui donnait l'impression que le reglage ne servait a rien.

Consequence : aucun changement de format ; 175 tests verts (+ 2 ignores) ; version 0.3.50.

## ADR-099 - Now Playing : options avancees aussi pour la barre des taches (2026-12-29, accepte)

Decision : `Settings` gagne `nowplaying_bar_custom: serde_json::Value` (defaut null). La barre des taches resout son apparence via `NpAppearance::resolve(&settings.nowplaying_bar_custom, settings)` : layout, style, couleurs de base et options d'affichage continuent de venir des champs globaux `nowplaying_*`, tandis que les nouvelles options (adaptatif pochette, pochette, boutons, texte, progression, `bg_opacity`, `border_color`/`border_width`) sont stockees dans `nowplaying_bar_custom` via `store_bar_extras`. Le rendu de la barre reutilise `adapt_colors`, `CoverOpts::from_appearance` et `draw_cover_opts` ; les controles internes de la barre implementent les 5 styles de boutons ; les surfaces Glass/Mica/Transparent respeitent l'opacite du fond, la couleur de fond adaptative/personnalisee et la bordure personnalisee. Le panneau Desk Settings > « Barre Now Playing (barre des taches) » expose ces reglages.

Raison : l'utilisateur veut les memes possibilites de personnalisation sur le Now Playing de la barre des taches que sur le widget du bureau.

Consequence : pas de migration (null = comportement actuel) ; build et tests non lances localement a la demande de l'utilisateur ; version 0.3.51.

## ADR-100 - Now Playing : suppression de l'info-bulle de titre au retour du plein ecran (2026-12-29, accepte)

Decision : `dwm::enforce_tool_window` appelle `ITaskbarList::DeleteTab(hwnd)` (apres `HrInit`) pour retirer la fenetre de la barre des taches, et `app.rs` rappelle `enforce_tool_window("Palisades Now Playing")` juste apres le rendu de la barre (`cut_top_line`) au lieu de seulement toutes les 2 s (housekeeping). En sortant d'une appli plein ecran, Windows reinscrivait brievement le viewport de la barre dans la barre des taches, ce qui affichait son info-bulle de survol (icone + titre) avant sa disparition.

Raison : capture utilisateur montrant l'info-bulle « Palisades Now Playing » au-dessus de la barre en revenant au bureau depuis un plein ecran.

Consequence : aucune config modifiee ; `cargo check` OK ; build/tests non lances localement ; version 0.3.52.

## ADR-101 - Reorganisation des raccourcis dans les conteneurs et le dossier Android (2026-12-31, accepte)

Decision : `shortcut_insertion_target` (app.rs) calcule, a partir de `container_content_rects` et `container_item_rects` (ordre d'affichage = ordre de `shortcuts`), le conteneur cible et l'index d'insertion avant retrait des elements deplaces, plus un marqueur ecran (ligne verticale en grille, horizontale en liste). `shortcut_pointer` met a jour `shortcut_insert` chaque frame pour afficher le marqueur ; `finish_shortcut_drag` retire les elements deplaces, ajuste l'index (nombre d'elements retires avant l'index) et insere a la position visee, y compris entre deux conteneurs ou depuis un portail vers un conteneur. Les portails disque ne sont pas reordonnes. Le menu clic droit d'un raccourci ajoute Deplacer au debut / Monter / Descendre / Deplacer a la fin.

Raison : demande utilisateur : pouvoir placer/deplacer les raccourcis des conteneurs et dossiers Android librement (entre deux, en premier, a la fin).

Consequence : aucun changement de config ni de format ; 1 test supplementaire ; version 0.3.53.

## ADR-102 - Bloquer le drag du conteneur pendant un drag de raccourci (2026-12-31, accepte)

Decision : les raccourcis sont peints dans le meme widget egui que le conteneur, donc `drag_resp.dragged()` du conteneur reste vrai pendant un drag de raccourci. Le deplacement du conteneur (section classique et tuile Android) est desormais ignore tant que `shortcut_drag.is_some()`.

Raison : bug rapporte : en glissant un raccourci d'un conteneur vers un autre, le conteneur source finissait par suivre la souris.

Consequence : aucun changement de config ; version 0.3.54.

## ADR-103 - Pas de rectangle de selection bureau pendant le resize d'un conteneur (2026-12-31, accepte)

Decision : dans `desktop_pointer`, un appui dans la zone d'un conteneur visible (bords compris, marge 10 px) ou pendant un drag/resize de conteneur, un drag de raccourci ou un drag de conteneur actif est traite comme UI overlay : aucun rectangle de selection bureau n'est demarre et un rectangle en cours est annule.

Raison : bug rapporte : etirer un conteneur par le bas dessinait le rectangle de selection sur le bureau.

Consequence : aucun changement de config ; version 0.3.55.

## ADR-104 - Suppression de la surbrillance bleue des bords de conteneur (2026-12-31, accepte)

Decision : retrait des traits bleus dessines au survol/drag des bords gauche/droit/haut/bas de conteneur ; seul le curseur de resize reste. `resize_origin` est remis a None des que le bouton primaire est relache.

Raison : l'utilisateur voyait la barre bleue de surbrillance quand il etirait un conteneur par le bas et ne veut aucun trait dessine.

Consequence : aucun changement de config ; version 0.3.56.

## ADR-105 - Pas de rectangle de selection raccourcis sur les bords de resize (2026-12-31, accepte)

Decision : dans `shortcut_pointer`, l'appui dans la zone de contenu d'un conteneur ne demarre `container_rect_sel` que si le pointeur n'est pas dans une bande de bord d'un conteneur redimensionnable non verrouille (14 px sur les cotes, 28 px dans le coin bas-droit), et `resize_origin` en cours annule `container_rect_sel`.

Raison : le rectangle de selection des raccourcis (peint sur l'overlay) se declenchait en tirant le bord bas d'un conteneur et debordait sous celui-ci ; le correctif precedent visait le mauvais rectangle.

Consequence : aucun changement de config ; version 0.3.57.

## ADR-106 - Options Now Playing : ordre des boutons et color picker pochette (2027-01-01, accepte)

Decision : ajout de `play_between` (defaut true) dans `NpAppearance` / `NpOptions`, persiste dans le custom du widget et `nowplaying_bar_custom` pour la barre, avec un switch dans les sections Boutons des deux panneaux ; le rendu des 4 layouts du widget et de la barre des taches place lecture entre precedent/suivant si actif, sinon precedent/suivant/lecture. Les champs couleur halo/bordure de pochette utilisent `auto_color_field` (pastille color picker + hex, vide = auto).

Raison : demande utilisateur.

Consequence : aucun changement de config casse ; version 0.3.58.

## ADR-107 - Menu Demarrer non traite comme plein ecran (2027-01-01, accepte)

Decision : `foreground_is_fullscreen` (dwm.rs) ignore les fenetres dont le processus est StartMenuExperienceHost.exe, SearchHost.exe, ShellExperienceHost.exe, StartUI.exe ou TextInputHost.exe via `window_process_exe`.

Raison : le menu Demarrer est une fenetre shell plein ecran ; il masquait la barre Now Playing tant qu'il etait ouvert.

Consequence : aucun changement de config ; version 0.3.58.

## ADR-108 - Visibilite individuelle des boutons de transport (2027-01-01, accepte)

Decision : ajout de `show_prev`, `show_play`, `show_next` (defaut true) dans `NpAppearance` / `NpOptions`, persistes dans le custom du widget et `nowplaying_bar_custom`, avec 3 switches dans les sections Boutons. Le rendu des layouts widget et de la barre des taches construit la liste des boutons visibles dans l'ordre choisi (`play_between` ou non), calcule la largeur totale et positionne les controles restants ; le texte s'arrete a gauche des controles visibles. Sur barre etroite (<360 px), les cotes restent masques si le bouton lecture est affiche.

Raison : demande utilisateur de pouvoir retirer ou garder individuellement Reculer / Lecture / Avancer.

Consequence : aucun changement de config casse ; version 0.3.59.

## ADR-109 - Rehaussement de la barre Now Playing sur evenements show/hide du shell (2027-01-01, accepte)

Decision : `install_foreground_hook` (dwm.rs) installe aussi un hook WinEvent `EVENT_OBJECT_SHOW..EVENT_OBJECT_HIDE` ; `shell_zorder_proc` lève `SHELL_ZORDER_EVENT` quand une fenêtre de classe shell (Windows.UI.Core.CoreWindow, XamlExplorerHostIslandWindow, Shell_TrayWnd, Shell_SecondaryTrayWnd, MultitaskingViewFrame) s'affiche/se masque. La boucle UI traite cet événement comme un changement de premier plan : `raise_floating_windows()` immédiat puis 4 réaffirmations (180/440/700/960 ms). Surtout, `adopt_taskbar_owner("Palisades Now Playing")` (appelé chaque frame quand la barre est visible) met Shell_TrayWnd comme propriétaire (`GWLP_HWNDPARENT`) de la barre : elle passe dans la même bande de z-order que la taskbar et reste au-dessus quand Start/Search active cette bande (HWND_TOPMOST seul ne suffit pas).

Raison : l'ouverture/fermeture du menu Démarrer via le bouton de la barre des tâches ne change pas toujours la fenêtre au premier plan, donc le hook foreground ne se déclenchait pas et la barre restait sous la barre des tâches jusqu'au clic sur une autre fenêtre.

Consequence : aucun changement de config ; version 0.3.60.

## ADR-110 - Barre de defilement des conteneurs au bord droit (2027-01-02, accepte)

Decision : les ScrollArea verticales des conteneurs (mode Details/DetailsDate et mode Icones) et du panneau Android utilisent `auto_shrink([false, false])` ; les conteneurs ont `max_width(lw.max(40.0))` au lieu de `lw - 8.0` pour que la barre de defilement flottante d'egui soit dessinee sur le bord droit du conteneur (la grille et les lignes gardent leurs marges internes).

Raison : demande utilisateur : la barre restait collee juste apres les colonnes de raccourcis avec un espace vide a droite.

Consequence : aucun changement de config ; version 0.3.61.

## ADR-111 - Coller les fichiers/dossiers externes dans l'overlay (2027-01-02, accepte)

Decision : `shell::clipboard_sequence()` (GetClipboardSequenceNumber) est stocke dans `PalisadesApp::clipboard_seq` a chaque copie/coupe interne ; avant chaque collage, si la sequence Windows a change, le clipboard interne de raccourcis est vide pour laisser lire le CF_HDROP courant. `paste_clipboard_into_container` ajoute des raccourcis pour un conteneur classique/Android, ou copie/deplace les vrais fichiers via `shell::paste_files_into` dans un dossier portail ; `paste_clipboard_to_desktop` copie/deplace dans le dossier Desktop utilisateur puis rafraichit les icones. Ctrl+V et le menu clic droit `Coller` sont branches sur le menu des conteneurs, des tuiles Android, des raccourcis et du bureau ; le collage sur un dossier du bureau cible ce dossier.

Raison : demande utilisateur de coller depuis l'Explorateur ou n'importe quelle appli (Ctrl+V et clic droit) dans les conteneurs, le bureau et Android.

Consequence : aucun changement de config ; version 0.3.61.

## ADR-112 - Popup de confirmation au point de collage (2027-01-02, accepte)

Decision : `PalisadesApp::paste_toast` stocke un message ephemere (texte localise, position d'ancrage, instant de depart). Chaque fonction de collage reussie appelle `show_paste_toast` avec le libelle approprie : `Copied shortcut` / `Copied {} shortcuts` pour les raccourcis ajoutes a un conteneur/Android, `Copied file` / `Copied folder` / `Copied {} items` pour les vrais fichiers copies dans un portail ou sur le bureau. L'ancrage est le pointeur au clavier, la position du menu pour le collage bureau, ou le centre du conteneur pour les menus de conteneur. `draw_paste_toast` peint une pastille sombre arrondie dans `Order::Tooltip` (apparition 0,10 s, maintien 1,20 s, fondu de sortie 0,55 s) et ne programme des repaints rapproches que pendant les fondus.

Raison : demande utilisateur d'avoir un popup `Copied` / `Copied shortcut` qui fade a l'endroit ou le collage a ete fait.

Consequence : aucun changement de config ; version 0.3.63.

## ADR-113 - Proprietes Windows via SHObjectProperties (2027-01-02, accepte)

Decision : `shell::show_properties` appelle `SHObjectProperties(None, SHOP_FILEPATH, path, None)` (API dediee aux feuilles de proprietes) ; si l'appel echoue, repli sur `ShellExecuteW` avec le verbe `properties`.

Raison : bug rapporte : clic droit > Proprietes ne faisait rien sur les icones/raccourcis.

Consequence : aucun changement de config ; version 0.3.63.

## ADR-114 - Noms numerotes en cas de collision au collage (2027-01-02, accepte)

Decision : `shell::paste_files_into` copie/deplace chaque element vers un chemin de destination calcule par `unique_dest_name` : nom d'origine s'il est libre, sinon `nom (1).ext`, `nom (2).ext`, ... (ou `dossier (1)` pour un dossier), avec verification du disque et des noms reserves dans le meme collage. Cote conteneurs/Android, `PalisadesApp::unique_item_name` renomme de la meme facon les raccourcis colles dont le nom affiche existe deja dans le conteneur cible.

Raison : demande utilisateur : coller plusieurs fois le meme fichier au meme endroit doit produire des noms numerotes comme Windows.

Consequence : aucun changement de config ; version 0.3.64.

## ADR-115 - Ctrl+V cible le conteneur ou le bureau sous la souris (2027-01-02, accepte)

Decision : `PalisadesApp::paste_clipboard_at(pos, sw, sh)` choisit la cible du collage d'apres la position du pointeur (panneau Android ouvert ou conteneur visible sous la souris, sinon bureau) et sert d'ancre au popup ; `handle_keyboard` utilise le pointeur egui courant (repli curseur Win32) et n'utilise plus le conteneur selectionne comme cible de repli.

Raison : demande utilisateur : Ctrl+V doit coller a l'endroit ou la souris est actuellement, comme le popup.

Consequence : aucun changement de config ; version 0.3.64.

## ADR-116 - Ctrl+V base sur le curseur Win32 reel (2027-01-02, accepte)

Decision : `handle_keyboard` calcule la position de collage avec `dwm::cursor_pos()` / `pixels_per_point` - `desk_origin` (meme conversion que le pointeur de l'overlay) au lieu de `ctx.input().pointer.hover_pos()`, qui peut etre fige ou absent dans le viewport overlay. `paste_clipboard_at` teste les rectangles exacts via `overlay::container_rect` (curtains ouvertes/fermees, panneau Android ouvert prioritaire) puis retombe sur le bureau.

Raison : le correctif 0.3.64 ne collait toujours pas sous la souris en usage reel (pointeur egui non fiable).

Consequence : aucun changement de config ; version 0.3.65.

## ADR-117 - Icones collees sur le bureau de l'overlay placees sous la souris (2027-01-02, accepte)

Decision : `paste_clipboard_to_desktop` compare les entrees du dossier Bureau avant/apres la copie, puis `place_pasted_desktop_icons` ecrit pour chaque nouveau chemin une position dans `desktop_icon_positions` sur la case libre la plus proche du pointeur (centre d'icone = curseur, en evitant les conteneurs et les autres icones) avant `refresh_desktop_icons`. Le clic droit Coller sur une icone du bureau utilisant le dossier Bureau fait de meme avec la position du menu.

Raison : le collage sur l'overlay desktop fonctionnait mais les icones apparaissaient dans la premiere case libre, pas sous la souris comme le popup.

Consequence : aucun changement de config ; version 0.3.66.

## ADR-118 - Pack d'animations UI (2027-01-02, accepte)

Decision : ajout dans `core/anim.rs` de `ease_out_back`, `ease_out_cubic`, `wiggle`, `pop_scale` et de l'horloge d'effets transitoires `Fx` (cle -> Instant, `progress`/`trigger`/`cleanup`, sans polling continu). `PalisadesApp::fx` pilote : pop + wiggle + halo des raccourcis/icones colles (`ifx:`, `dfx:`), pulse de bordure du conteneur cible (`cfx:`), wiggle d'un conteneur verrouille deplace (`lockfx:`), pop + wiggle du popup `Copied` et transformation du texte, hover/selection animes des icones bureau, slide + fondu au changement de page du dashboard, animation des boutons de la sidebar et `style.animation_time = 0.18` pour les controles egui, fade-in + hover animes des menus (`app/menu.rs`), pulsation du rectangle de selection et de la cible de drop.

Raison : demande utilisateur d'un pack d'animations visibles sur les interactions principales (collage, pages Palisades, hover, menus, selection).

Consequence : aucun changement de config ; version 0.3.67.

## ADR-119 - Animations de suppression et de clic de menu (2027-01-02, accepte)

Decision : ajout de `DeleteGhost { rect, start }` dans `PalisadesApp` avec `spawn_delete_ghost`, `delete_item_ghost`, `container_ghost_rect` et `draw_delete_ghosts` (fantome qui retrecit, croix rouge tracee, anneau qui s'etend, duree 0,34 s, aucun polling hors animation). Les suppressions de raccourcis (Suppr, Ctrl+X, menu contextuel, panneau Android, portail, dialogue shell), d'icones bureau et de conteneurs (menu conteneur, hamburger, Android, touche Suppr, dashboard) declenchent le fantome ; `container_frame_rects` memorise le cadre ecran de chaque conteneur. `app/menu.rs` ajoute un flash d'appui cyan sur l'entree enfoncee et memorise l'etat de fermeture (`menu_close_state`) pour un repli/fondu de 0,16 s via `menu::draw_closing(ctx)`, appele dans l'overlay et le dashboard. Ajouts annexes : shake du conteneur sur mot de passe incorrect (`pwfail:`), flash blanc/cyan de capture et restauration de snapshot, halo d'application de theme, intro du dashboard, pulse du marqueur d'insertion et pulse conteneur apres retrait d'un raccourci depuis le dashboard. `TODO.md` contient le suivi detaille des animations (widgets en dernier).

Raison : demande utilisateur explicite (animations de suppression, animation au clic d'une entree du menu contextuel, continuer le pack hors widgets, tenir un TODO).

Consequence : aucun changement de config ; version 0.3.68.

## ADR-120 - Theme visible, rebonds, levitation drag et confirmations dashboard (2027-01-02, accepte)

Decision : `theme_flash` est declenche sur tous les chemins d'application d'un theme (`theme_combo`, `themes_list_ui`, Apply to Checked Containers) et dessine un balayage lumineux diagonal (2 bandes polygonales) + teinte + bordure pendant 0,55 s. `draw_item_cell` recoit `launch_fx` (`lbx:`) et les icones bureau `dlbx:` pour un rebond d'echelle au lancement. Halos de renommage via `animate_bool_with_time` (`cedit_glow`, `aedit_glow`, `drename`) et halo de recherche `sfx:` sur le champ conteneur/Android. Drag : flottement + ombre + halo pour le fantome de raccourci, soulevement + ombre + zoom + liseré pour les icones bureau. `dash_delete_ghosts` reutilise `paint_ghost_layer` pour les suppressions locales au dashboard (snapshots, themes custom) ; `dash_toast` affiche un toast anime de confirmation (export/import/restauration, theme) ; statut Updates anime via `upd_pulse`. Controles media Ambient : hover anime via `animate_bool_with_time`.

Raison : le halo de theme precedent n'etait pas branche sur le menu deroulant et trop discret (retour utilisateur "teste mais rien") ; continuer le pack d'animations hors widgets et tenir le TODO a jour.

Consequence : aucun changement de config ; version 0.3.69.

## ADR-121 - Fondu Ambient plein ecran, fondu des listes filtrees, halo theme limite (2027-01-02, accepte)

Decision : retrait du `theme_flash` dans `themes_list_ui` (clic sur une carte Themes Manager) a la demande utilisateur ; le balayage reste dans `theme_combo` et sur Apply to Checked Containers. Le plein ecran Ambient utilise `Fx` (`amb_open` 0,45 s, `amb_close` 0,22 s) avec deux champs `ambient_screen_visible` / `ambient_closing` : opacite multipliee pendant l'ouverture, fermeture differee de 0,22 s avant de masquer le viewport. Les listes filtrees de raccourcis (conteneur + panneau Android) utilisent `Fx` (`flt:{idx}`, 0,16 s) pour un `multiply_opacity` 0,55 -> 1 quand le filtre change ou se ferme.

Raison : retours utilisateur (pas de halo sur les cartes Themes Manager ; continuer les derniers points hors widgets avant de passer aux widgets).

Consequence : aucun changement de config ; version 0.3.70.

## ADR-122 - Themes de raccourcis, Discord filtrable, Private Box et correctifs (2027-01-02, accepte)

Decision : (1) Container.shortcut_theme (override) + Settings.shortcut_theme (global) + theme::shortcut_themes() / shortcut_color() appliquent une couleur (violet par defaut propose, 8 themes) aux libelles, teinte d'icone, tuiles de repli et surbrillances de selection des raccourcis dans les conteneurs classiques, Details, Android et panneau Android ; selecteur global dans Themes Manager et par conteneur dans Colors. (2) DiscordSettings gagne source_filter_mode (all/blacklist/whitelist), source_blacklist, source_whitelist + source_blocked() ; le filtrage coupe visible/idle dans la preparation de presence ; UI avec cases des sources SMTC detectees et champ liste. Cover : suppression du small_image dans la branche cover externe, artworkUrl600 prioritaire, fallback Deezer. (3) Private Box : relock_container(idx) re-chiffre shortcuts avec le mot de passe garde en RAM (unlocked_pw) puis vide le clair ; Entree dans le champ deverrouille ; icone cadenas du header cliquable quand deverrouille ; update_auto_lock utilise dwm::last_input_idle_ms() borne par le temps depuis le deblocage ; slider aussi dans la fiche conteneur. (4) Renommage conteneur : edit_focus_pending + start_title_edit, selection de tout le texte, persistance de edit_buf dans editing_title a chaque frame, Entree valide / Echap annule (classique et curtain lateral). (5) SMTC : session_for(manager, pinned) cible uniquement la source epinglee pour Toggle/Next/Previous/Seek et read_state sans repli sur une autre app. (6) Post-it : TextEdit dans ScrollArea vertical + painter clip au contenu. (7) Dashboard : drag manuel via dash_drag/dash_pos et ViewportCommand::OuterPosition au lieu de StartDrag modal ; position memorisee. (8) update_auto_hide considere search_open comme actif (conteneurs classiques, Android, curtains) pour ne pas replier/fermer pendant la recherche.

Raison : liste de bugs/demandes utilisateur (themes violet des raccourcis, Discord personnalisable + cover absent, Private Box clavier/verrouillage idle, renommage conteneur, source Now Playing epinglee, scroll Post-it, deplacement dashboard, recherche qui ferme le conteneur).

Consequence : nouveaux champs config optionnels avec serde default (compatibilite configs existantes) ; 187 tests verts (+ 3 ignores dont 1 live cover) ; version 0.3.71.

## ADR-123 - Themes personnalisables, Private Box auto-unlock, Now Playing instantane, animations desactivables (2027-01-02, accepte)

Decision : (1) Theme de raccourcis etendu : `Settings` et `Container` gagnent `shortcut_color`, `shortcut_hue`, `shortcut_saturation`, `shortcut_brightness` (serde default) ; `theme::resolve_shortcut_color` applique couleur custom + ajustements HSV ; entrees Custom / Off / Use global ; editeur dashboard avec color picker, hex et sliders Teinte/Saturation/Luminosite. (2) Private Box : `Settings.private_box_auto_unlock` (defaut vrai) verifie le mot de passe a chaque modification du champ et deverrouille sans Entree quand actif ; `Container.locked_path_hashes` (SHA-256 des chemins de raccourcis, `crypto::hash_path`) masque les icones du bureau tant que la boite est verrouillee ; `relock_container` remplit les empreintes avant de vider le clair ; tout depot (raccourci, icone bureau, fichier externe) sur un Private Box verrouille est refuse. (3) SMTC : le worker recoit un slot `Arc<Mutex<Option<egui::Context>>>` pour reveiller l'UI a chaque etat pousse et repolle toutes les 70 ms pendant 900 ms apres une commande (play/pause instantane). (4) Menus : les entrees Coller (conteneurs, raccourcis, bureau, Android) et le bouton Coller des champs texte ne sont construits que si `shell::clipboard_has_files()` / `clipboard_has_text()`. (5) `Settings.disable_animations` : interrupteur global `anim::set_disabled` qui neutralise `Fx`, `Tween`, `HeightAnimator`, `ExpandAnimator`, `bool_time`/`value_time`, style egui, fondus menu/dashboard/paste/delete, et fige le temps des scenes Ambient + reduit leur cadence.

Raison : demandes et bugs utilisateur (themes full personnalisables, Coller masque si vide, Private Box raccourcis visibles sur l'overlay quand verrouille + auto-unlock optionnel, Now Playing play/pause lent, option PC lent sans animations).

Consequence : configs existantes compatibles (serde default) ; 191 tests verts (+ 3 ignores) ; version 0.3.72.

## ADR-124 - Le mode sans animations couvre tout l'overlay et les widgets (2027-01-02, accepte)

Decision : `anim::disabled()` devient le point de passage unique de toutes les animations restantes. Sont neutralises : impulsions/bobbing de `paint_shortcut_interactions` (selection conteneur, cible de depot, marqueur d'insertion, fantome de drag), levitation des icones bureau en drag, pulsation du rectangle de selection, anneau/pop/fondus du toast de collage (simple maintien fixe + un seul timer de fin), repli des menus (`menu::draw_closing` vide l'etat et `menu::show` ne memorise plus la fermeture), egaliseurs Radio et Island (barres fixes, plus de repaint 110 ms), rotation du spinner Football, toast dashboard (etat final fixe, un seul timer de fin), `scroll_animation` egui remis a `none` quand desactive, transitions et temps Ambient deja figes. Toute boucle `request_repaint()` purement decorative est conditionnee a `!anim::disabled()`.

Raison : l'option 0.3.72 ne coupait que les fx recents ; l'utilisateur voyait encore des animations dans l'overlay (pulses, drag, menus) et les widgets.

Consequence : aucune boucle de rendu decorative quand l'option est cochee ; 191 tests verts (+ 3 ignores) ; version 0.3.73.

## ADR-125 - Tri auto du bureau : uniquement les raccourcis externes, jamais creations/renommages (2027-01-02, accepte)

Decision : `autosort::sort_new_file` n'accepte plus que les fichiers `.lnk` / `.url` (les dossiers et fichiers classiques crees sur le bureau restent sur le bureau). Le watcher identifie les renommages par identifiant stable du fichier (`GetFileInformationByHandle` : volume + index) : un nouveau chemin portant un ID deja connu est un renommage, pas un nouvel element. Les ecritures faites par Palisades sur le bureau (nouveau fichier/dossier, renommage inline, collage, raccourci cree ou deplace vers le bureau) sont marquees dans un `IgnoreSet` partage (`autosort::IgnoreSet`, TTL 15 s) ignore par le watcher et par `poll_channels`.

Raison : bug utilisateur : creer un fichier/dossier ou renommer un element du bureau l'envoyait automatiquement dans le conteneur cible du tri auto ("All Apps").

Consequence : seuls les raccourcis `.lnk`/`.url` apparus sur le bureau depuis une appli externe sont tries ; 194 tests verts (+ 3 ignores) ; version 0.3.74.