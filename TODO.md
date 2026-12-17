# TODO — roadmap par phases

Source de vérité de l'avancement. Cocher au fur et à mesure. Une phase est finie quand sa définition de "fait" est vérifiée (build + test manuel), pas avant.

## Phase 0 — Squelette docs + code

- [x] Arborescence créée (src/, docs/, .md racine)
- [x] Cargo.toml avec profil release optimisé
- [x] Docs : architecture, décisions, perf, import, workflow IA, gadgets
- [x] Squelette Rust compilable (cargo build vert, modules vides documentés)
- [x] git init + premier commit (branche rust_dev poussée sur origin)

Fait = cargo build passe, arbre de fichiers conforme à README.md.

## Phase 1 — Overlay + containers (core)

- [x] Import legacy : lire Palisades_config_*.json (docs/IMPORT.md), écrire config Rust — vérifié par test unitaire sur le vrai fichier (12 containers, 2 gadgets) + capture écran
- [x] Fenêtre overlay transparente par écran — fait : écran principal, fenêtre TOOLWINDOW en bas de z-order quand une autre app a le focus (bureau-only vérifié par captures + clic réel ; SetParent/WorkerW écarté, ADR-010)
- [x] Rendu egui des containers : titre, icônes, couleurs, opacité, rayon
- [x] Hit-test souris : interactif sur containers, transparent ailleurs (MousePassthrough dynamique)
- [x] Déplacer / redimensionner un container, persistance immédiate
- [x] Positions restaurées par écran et par résolution après reboot — profiles `resolution_positions` basculés au changement de signature écran (dwm::screen_signature, tick 500 ms), positions courantes mémorisées au drag/resize, tests unitaires
- [x] Extraire les icônes shell avec cache (core/icons)
- [x] Persistance atomique JSON (fichier temporaire + rename)

Fait = overlay visible sur FHD et 1440p, containers importés déplaçables, état restauré après reboot, RAM repos mesurée < 50 Mo.
Écart mesuré 2026-12-12 : RAM privée release @2560x1440 = 181 Mo (budget non atteint, docs/PERF.md) ; multi-écran non fait. Design aligné sur le .NET (header 34px vectoriel, grille fixe, dégradés, idle/active opacity, dashboard Arctic Shelter sidebar+pages+customization) vérifié par captures.

Risques connus (docs/ARCHITECTURE.md) : ancrage WorkerW, flou DWM, menu shell.

## Phase 2 — Interactions bureau

- [x] Drag and drop Explorer vers containers (dropped_files egui)
- [x] Lancer/ouvrir, exécuter en admin (ShellExecuteW runas)
- [x] Menu contextuel applicatif egui (item + container)
- [x] Forwarding menu shell Explorer sur l'overlay — `platform/shellmenu.rs` (IContextMenu/2/3 COM sur thread worker STA + fenêtre hôte cachée, TrackPopupMenuEx, mode sombre uxtheme, confirmation de suppression), activé par `use_shell_context_menu` du container, à vérifier en runtime
- [x] Curtain mode (onglet au bord, ouverture au survol, pin possible)
- [x] Android Folders (tuile, panneau expand au clic)
- [x] Snapshots : sauver/restaurer layout complet
- [x] Auto-organize par type de fichier — `core/autosort.rs` (catégories .NET Programs/Documents/Images/Videos/Music/Archives/Links/Folders, watcher FindFirstChangeNotification + debounce 1,2 s sans polling, auto-sort des nouveaux fichiers .lnk/.url/dossiers, « Import matching » par container, « Sort all », destination globale ou par catégorie dans Dashboard App Settings), à vérifier en runtime
- [x] Tray icon (clic = dashboard), autostart registre (--autostart), dashboard
- [x] Menu tray contextuel — 9 entrées exactes du .NET (Open/Suspend/Disable Discord presence/New Container/Show-Hide All/Toggle Desktop Icons/Install Desktop Context Menu/Restart/Exit) via muda, à vérifier en runtime

Fait = toutes actions courantes faisables sans ouvrir l'ancien .NET, FHD menu shell OK près de la barre des tâches.

## Phase 3 — Dynamic Island + gadgets locaux

- [ ] Framework gadget par trait (implémentation actuelle : enum GadgetKind + match dans app.rs, fonctionnelle)
- [x] Gadget horloge
- [x] Gadget système (CPU/RAM via compteurs natifs)
- [x] Gadget post-it (persistance Notes)
- [x] Dynamic Island dans la fenêtre overlay : pill, pagination scroll/boutons, expand au clic, thème (ADR-008)
- [ ] Dynamic Island en fenêtre séparée épinglable taskbar (abandonné pour la CPU, ADR-008)

Fait = island fonctionnelle, gadgets locaux sans polling agressif, RAM repos toujours < 50 Mo avec island active.
Écart : RAM mesurée 184 Mo (voir docs/PERF.md).

## Phase 4 — Now Playing + Discord

- [ ] SMTC Windows : worker thread + polling 2 s en place, non vérifié en lecture réelle dans cette session (à tester Spotify/navigateur lancé)
- [x] Thread dédié SMTC (events/polled hors UI, ADR-002)
- [ ] Widget Now Playing épinglable en barre taskbar, auto-hide plein écran — barre au-dessus de la taskbar + auto-hide plein écran codé (dwm::foreground_is_fullscreen), à vérifier en runtime
- [ ] Discord Rich Presence pipe IPC en place, non vérifié Discord ouvert dans cette session
- [x] Import des réglages Discord legacy (docs/IMPORT.md)

Fait = Now Playing suit Spotify/navigateur, Discord presence correcte, aucun thread UI bloqué.

## Phase 5 — Radio + Football (réseau)

- [x] Worker Radio Browser : recherche, stations, favoris persistés en mémoire de session (favoris runtime, persistance disque à brancher sur config)
- [x] Lecture audio streaming dans thread dédié (rodio Player, stream non-seek, ADR-009)
- [x] Gadget football : scores ESPN publics par ligue, liste défilante, actualiser manuel
- [x] Crests en textures (téléchargées en worker, affichées via texture_from_bytes, cache 256)
- [ ] Suivi de clubs favoris — favoris ☆ par équipe persistés dans settings.football_favorites, matchs favoris triés en tête, à vérifier en runtime
- [x] Gestion hors-ligne propre (erreurs affichées, pas de crash)

Fait = radio et foot utilisables, réseau jamais sur thread UI, cache images borné.

## Phase 6 — Packaging / release

- [x] Exe portable unique : dist/palisades-rust-portable.zip généré depuis le build release (non commité, voir .gitignore)
- [ ] Traçabilité version affichée dans le binaire/dashboard — v{CARGO_PKG_VERSION} affichée dans sidebar dashboard + App Settings, à vérifier en runtime
- [x] Décider installateur — ADR-012 : Inno Setup (script .iss à produire en phase packaging)
- [x] Mesure RAM/CPU au repos consignée dans docs/PERF.md (181 Mo / 0,006 cœur @2560x1440, dashboard fermé, release)
- [ ] Budget RAM < 50 Mo non atteint (181 Mo mesurés) — piste : ADR rendu natif Direct2D

Fait = livraison testée de bout en bout sur machine sans outils dev.
