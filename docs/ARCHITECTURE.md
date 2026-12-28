# Architecture

## Principe

Un seul binaire Windows (`palisades.exe`, sous-système GUI sans console), écrit en Rust avec egui/eframe (backend glow). Aucun runtime .NET, aucune WebView. Le thread UI ne fait jamais d'IO bloquante : réseau, audio, COM et menus shell vivent dans des workers qui communiquent par channels mpsc.

Toutes les décisions structurantes sont tracées dans [DECISIONS.md](DECISIONS.md) ; le budget et les règles de performance dans [PERF.md](PERF.md).

## Fenêtres et rendu

| Fenêtre | Rôle |
|---|---|
| `Palisades Host` | Viewport racine eframe 1x1, sans contenu. Sert de point de réveil au thread UI (ne jamais le masquer : la boucle UI s'arrêterait). |
| `Palisades Overlay` | Viewport immédiat transparent couvrant le bureau virtuel complet (multi-écrans). `WS_EX_LAYERED` posé dès la création (chemin bitblt compatible alpha sur GPU AMD), style `WS_EX_TOOLWINDOW`, sous-classement WndProc anti-minimisation (Win+D / Win+M), `WM_NCHITTEST` → `HTTRANSPARENT` quand la souris est en mode clic-traversant. |
| Dashboard | Viewport immédiat séparé (1100×720, minimum 900×550), sans chrome Windows : barre de titre dessinée en egui, contenu du dashboard. |
| Dynamic Island | Viewport immédiat séparé, pilule toujours au premier plan ou épinglée devant la barre des tâches. |
| Now Playing bar | Viewport immédiat séparé pour la barre fine au-dessus/en face de la barre des tâches. |
| `Palisades Ambient Overlay` | Fenêtre opaque dédiée aux scènes Ambient ciblant l'overlay : rendu 30 FPS max, 10 FPS après 60 s d'inactivité, placée juste derrière l'overlay. Les scènes transparentes et la carte média restent rendues dans l'overlay. |
| Fenêtres utilitaires | Recherche radio, suivi d'équipes Football, import/export, dialogues plein écran Ambient. |

L'overlay est maintenu juste au-dessus de la fenêtre hôte du bureau (`Progman`/`WorkerW`), avec l'Ambient intercalé derrière si présent. Après un événement de premier plan ou une minimisation (Win+D), le placement est réaffirmé à 180 / 440 / 700 ms via `request_repaint_after` pour suivre la fin de la transition du shell.

Le rendu est événementiel : pas de boucle à 60 FPS au repos. Le tick de secours (horloge, réveil des workers, z-order, résolution, tray) est à 1 Hz ; 2 s pour les contrôles lourds (plein écran). Un hook souris global bas niveau ne réveille l'UI que lorsque le curseur entre ou sort d'une zone interactive.

## Modules (`src/`)

| Module | Responsabilité |
|---|---|
| `app.rs`, `app/` | Boucle eframe, housekeeping, viewports, overlay, dashboard (pages, sommaires de catégories, recherche), menus contextuels, logique d'auto-update et de relance. |
| `core/config.rs` | Modèle de configuration serde, sauvegarde atomique (`config.json.tmp` → rename), sauvegardes automatiques, export/import compatible .NET. |
| `core/container.rs` | Modèle des conteneurs et raccourcis, modes normal / curtain / Android / SVG, géométrie. |
| `core/theme.rs` | Presets de thèmes, thèmes `.xaml`, matériaux verre, couleurs. |
| `core/encoding.rs` | Réparation du mojibake UTF-8/CP1252 (y compris chinois, contrôles C1), chemins réels vérifiés. |
| `core/autosort.rs` | Tri automatique des nouveaux éléments du bureau par catégorie. |
| `core/import_legacy.rs` | Import des configurations et données de l'ancien Palisades .NET. |
| `core/anim.rs`, `core/framestats.rs` | Animations (tweens, ease, springs) et instrumentation frame time (`PALISADES_FRAMESTATS`). |
| `window/ambient.rs` | 9 scènes procédurales + scènes personnalisées, planning horaire, fondus, textes, carte Now Playing. |
| `window/island.rs`, `window/overlay.rs`, `window/tray.rs` | État et rendu de l'Island, géométrie overlay, icône et menu tray. |
| `gadgets/` | Clock, Sysmon, Post-it, Now Playing, Radio, Football. |
| `icons/` | Extraction d'icônes shell/`.lnk` (plafonnée à 96 px) et cache textures borné avec cache négatif des échecs. |
| `net/` | Workers réseau : Radio Browser, Football ESPN, mise à jour GitHub (`update.rs`). |
| `platform/dwm.rs` | Z-order et ancrage au bureau, sous-classement anti-minimisation, hooks WinEvent/souris, multi-écrans, géométrie virtuelle. |
| `platform/shell.rs`, `shellmenu.rs` | Lancement de fichiers/URL, autostart, presse-papiers, drag & drop, menu contextuel shell natif sur worker STA. |
| `platform/smtc.rs` | Windows SMTC (session média, pochette, position) sur un thread COM dédié. |
| `platform/hotkeys.rs`, `input.rs` | Hooks clavier/souris bas niveau pour macros, touches ponctuation via `VkKeyScanW`, injection `SendInput`. |
| `platform/discord.rs` | Rich Presence via IPC Discord (worker, reconnexion, pochettes, boutons). |
| `platform/crypto.rs` | Chiffrement des conteneurs Private Box (AES-CBC, PBKDF2/SHA-256). |
| `platform/dialogs.rs`, `notify.rs`, `screenshot.rs`, `instance.rs` | Dialogues Win32, notifications tray, capture écran PNG, mutex d'instance unique et journal de crash. |
| `i18n.rs`, `assets/localization/` | Traductions EN/FR (dictionnaires .NET + compléments Rust). |

## Threads et flux de données

- **Thread UI** : boucle eframe/winit, rendu egui et logique Win32 uniquement sur événement/repaint demandé.
- **Workers réseau** : Radio Browser (recherche + flux), Football ESPN, mise à jour GitHub. Requêtes courtes avec timeouts, résultats envoyés par channel mpsc, jamais d'appel bloquant sur l'UI.
- **Audio** : décodage/streaming radio via rodio dans son propre thread, reconnexion avec backoff.
- **SMTC** : appartement COM STA dédié, une seule requête `RequestAsync` en vol, attente sans polling et backoff sur échec.
- **Discord IPC** : thread worker, reconnexion automatique, requêtes de pochettes hors UI.
- **Menu shell** : thread éphémère STA par ouverture, le temps du `TrackPopupMenuEx` bloquant.
- **Autosort** : `FindFirstChangeNotificationW` + attente bloquante sur thread dédié, debounce avant diff.
- **Auto-update** : worker GitHub (vérif au démarrage puis toutes les 6 h), téléchargement dans `%TEMP%`. L'installation et la relance sont pilotées par `App::logic()` (sauvegarde config, lancement silencieux de l'installeur, fermeture) ; l'installeur Inno relance `Palisades.exe --autostart --restart`.

Flux typique : événement (souris, clavier, worker, tray) → mise à jour de l'état/config → `dirty` → sauvegarde atomique → repaint ciblé → retour au repos. Voir [PERF.md](PERF.md).

## Persistance

- Configuration : `%APPDATA%\Palisades\config.json` (écriture atomique, sauvegardes dans `backups/` toutes les 5 min, 20 fichiers max).
- Snapshots : métadonnées dans la config, captures du bureau en PNG dans `%APPDATA%\Palisades\snapshots\`.
- Thèmes `.xaml`, plugins, données de l'ancienne version : import séparé, jamais de modification des fichiers .NET source.
- Marqueur d'auto-update : `%APPDATA%\Palisades\update_attempt.json` (version + date de tentative, cooldown 30 min).
- Crash : `%APPDATA%\Palisades\crash.log` (hook de panique avec backtrace).

## Points durs / garde-fous

1. **Transparence overlay sur AMD/Windows** : `WS_EX_LAYERED` doit exister avant la création de la surface GL ; l'hôte racine reste 1x1 (ADR-016).
2. **Win+D** : ne jamais laisser l'overlay minimisé ; sous-classement WndProc + placement recollé au bureau et réaffirmé après la transition du shell (ADR-015, ADR-079, ADR-085).
3. **Pas de threading UI** : tout appel réseau/COM/audio bloquant part dans un worker (ADR-002).
4. **Multi-écrans/DPI** : positions mémorisées par signature d'écran (moniteur × résolution × scaling), rebasées si l'origine virtuelle change.
5. **Mémoire** : icônes plafonnées à 96 px, caches LRU, pas de runtime async lourd.
6. **Auto-update** : ne jamais boucler ; le marqueur de tentative bloque une même version pendant 30 min et l'échec de lancement affiche une erreur dans App Settings → Updates.
