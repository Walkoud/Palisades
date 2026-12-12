# Architecture

## Principe

Un seul binaire Windows. Une fenêtre overlay transparente par écran, derrière les icônes du bureau, qui héberge les containers. Les gadgets vivent soit dans l'overlay, soit dans la Dynamic Island (fenêtre séparée). Le thread UI ne fait jamais d'IO bloquante.

## Modules (src/)

| Module | Responsabilité |
|---|---|
| app | Boucle principale : messages Win32 + rendu egui, dispatch des events, repaint à la demande |
| core/container | Modèle container/item, modes normal/curtain/android, géométrie par écran-résolution |
| core/config | Config Rust (serde), chargement, sauvegarde atomique |
| core/theme | Thèmes prédéfinis traduits des presets .NET (pas de XAML) |
| core/import_legacy | Lecture Palisades_config_*.json -> modèle Rust (docs/IMPORT.md) |
| window/overlay | Fenêtres plein écran par moniteur, ancrage WorkerW, hit-test |
| window/island | Dynamic Island : pill always-on-top, pagination, expand |
| window/tray | Icône tray, menu, autostart |
| platform/dwm | Flou derrière fenêtre (DwmEnableBlurBehindWindow), composition |
| platform/shell | Lancer/ouvrir, runas, drag&drop, menu contextuel shell |
| platform/smtc | Windows SMTC : session média, events, pochette |
| icons | Extraction icônes (.lnk, fichiers, URLs) + cache textures borné |
| gadgets | Implémentations par gadget, trait commun |
| net | Workers réseau : Radio Browser, foot. Résultats via channels |

## Threads

- Thread UI : fenêtre(s) Win32, boucle de messages, rendu egui uniquement sur repaint demandé.
- Workers réseau : un thread par source (radio, foot), requêtes bloquantes courtes, résultats envoyés par channel mpsc.
- Thread audio : décodage/streaming radio, jamais sur UI.
- Thread STA COM : SMTC impose un appartement single-thread ; events traduits en messages vers UI.

## Flux de données

Event (souris, SMTC, worker, timer gadget) -> état core modifié -> flag dirty -> repaint egui ciblé -> retour au repos (zéro repaint, zéro polling). Voir docs/PERF.md.

## Persistance

Config dans %APPDATA%/Palisades/config.json. Écriture atomique : écrire config.json.tmp puis rename. Import legacy séparé : ne jamais modifier le fichier .NET source.

## Points durs / risques

1. Ancrage derrière les icônes bureau : méthode Progman/WorkerW, fragile selon version de Windows et présence de widgets tiers. À prototyper en premier en phase 1, avec fallback : fenêtre HWND_BOTTOM simple au-dessus du wallpaper.
2. Flou frosted glass : egui ne fait pas de backdrop blur natif. Piste : DwmEnableBlurBehindWindow sur la fenêtre overlay ; fallback remplissage translucide.
3. Menu contextuel shell : forwarding du menu natif Explorer sur l'overlay, bug connu en FHD près de la barre des tâches dans le .NET actuel. Prévoir menu Win32 natif propre en repli.
4. SMTC/COM : appartements COM, lifetime des sessions, thread STA. Isoler dans platform/smtc.
5. Multi-écrans/DPI : positions stockées par profil (moniteur x résolution x scaling), jamais un seul X/Y global.
