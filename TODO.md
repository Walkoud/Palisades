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

- [ ] Import legacy : lire Palisades_config_*.json (docs/IMPORT.md), écrire config Rust
- [ ] Fenêtre overlay transparente par écran, derrière les icônes bureau (WorkerW)
- [ ] Rendu egui des containers : titre, icônes, couleurs, opacité, rayon
- [ ] Hit-test souris : interactif sur containers, transparent ailleurs
- [ ] Déplacer / redimensionner un container, persistance immédiate
- [ ] Positions restaurées par écran et par résolution après reboot
- [ ] Extraire les icônes shell avec cache (core/icons)
- [ ] Persistance atomique JSON (fichier temporaire + rename)

Fait = overlay visible sur FHD et 1440p, containers importés déplaçables, état restauré après reboot, RAM repos mesurée < 50 Mo.

Risques connus (docs/ARCHITECTURE.md) : ancrage WorkerW, flou DWM, menu shell.

## Phase 2 — Interactions bureau

- [ ] Drag and drop Explorer vers containers (WM_DROPFILES / IDropTarget)
- [ ] Lancer/ouvrir, exécuter en admin (ShellExecuteW runas)
- [ ] Menu contextuel natif Win32 + forwarding menu shell si faisable
- [ ] Curtain mode (panneau coulissant au bord de l'écran)
- [ ] Android Folders (tuiles, panneau expand au clic)
- [ ] Snapshots : sauver/restaurer layout complet
- [ ] Auto-organize par type de fichier
- [ ] Tray icon + menu, autostart registre (--autostart), dashboard sobre

Fait = toutes actions courantes faisables sans ouvrir l'ancien .NET, FHD tactile menu shell OK près de la barre des tâches.

## Phase 3 — Dynamic Island + gadgets locaux

- [ ] Framework gadget (trait draw/tick/event, config par instance, doc docs/GADGETS.md)
- [ ] Gadget horloge
- [ ] Gadget système (CPU/RAM via compteurs natifs)
- [ ] Gadget post-it (persistance Notes)
- [ ] Dynamic Island : pill, pagination scroll, expand au clic/hover, thème

Fait = island fonctionnelle, gadgets locaux à Zéro polling agressif, RAM repos toujours < 50 Mo avec island active.

## Phase 4 — Now Playing + Discord

- [ ] SMTC Windows : session média active, titre/artiste, pochette, contrôles
- [ ] Thread STA dédié SMTC, events (pas de polling)
- [ ] Widget Now Playing épinglable en barre taskbar, auto-hide plein écran
- [ ] Discord Rich Presence (pipe IPC), options vie privée/priorité par app
- [ ] Import des réglages Discord legacy (docs/IMPORT.md)

Fait = Now Playing suit Spotify/navigateur, Discord presence correcte, aucun thread UI bloqué.

## Phase 5 — Radio + Football (réseau)

- [ ] Worker Radio Browser : recherche, stations, favoris persistés
- [ ] Lecture audio streaming dans thread dédié (dépendance à valider par ADR)
- [ ] Gadget football : scores directs, fixtures, résultats, crests en cache
- [ ] Suivi de clubs favoris, détail au clic
- [ ] Gestion hors-ligne propre (erreurs affichées, pas de crash, pas de retry agressif)

Fait = radio et foot utilisables, réseau jamais sur thread UI, cache images borné.

## Phase 6 — Packaging / release

- [ ] Exe portable unique (zip), test Windows propre sans .NET
- [ ] Traçabilité version dans le binaire
- [ ] Décider installateur (Inno Setup MSI/nonce) — ADR requis
- [ ] Mesure finale RAM/CPU au repos vs budget docs/PERF.md, consigner dans CHANGELOG.md

Fait = livraison testée de bout en bout sur machine sans outils dev.
