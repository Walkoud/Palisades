# Palisades Rust

Portage Rust de Palisades (.NET/WPF) : containers d'icônes sur le bureau Windows, gadgets épinglés sur le fond d'écran, Dynamic Island, thèmes. Objectif principal : léger — pas de WebView, pas de runtime .NET, RAM privée au repos cible **< 50 Mo**, CPU ~0 % au repos.

## Statut

Phases 1-5 implémentées (overlay, containers importés du .NET, gadgets, island, tray). Limites connues : écran principal uniquement, RAM privée mesurée 181 Mo au repos en release @2560x1440 (budget <50 Mo non atteint — voir docs/PERF.md), fenêtre bureau-only TOOLWINDOW bas de z-order, SMTC/Discord/radio en place mais à valider en lecture réelle. Détail des cases restantes dans TODO.md.

## Stack cible

- Rust 2021, egui + egui-winit + backend glow (rendu natif, pas de WebView)
- crate windows (Win32, DWM, COM, SMTC)
- Threads workers + channels mpsc (pas de runtime async lourd)
- Persistance JSON (serde), écriture atomique

## Arborescence

    src/
      main.rs          entrée binaire
      app.rs           boucle principale, assemblage
      core/            modèle métier : containers, config, thèmes, import legacy
      window/          fenêtres Win32 : overlay bureau, Dynamic Island, tray
      platform/        API Windows : DWM/flou, shell, SMTC
      icons/           extraction icônes shell + cache textures
      gadgets/         gadgets : horloge, sysmon, post-it, Now Playing, Discord, radio, foot
      net/             workers réseau (Radio Browser, scores foot), hors thread UI
    docs/              architecture, décisions, perf, import, workflow IA, gadgets, écart .NET (MISSING_VS_DOTNET.md), couverture fichier par fichier (COVERAGE_DOTNET_RUST.md)
    TODO.md            roadmap par phases (source de vérité avancement)
    ATTEMPTS.md        journal anti-boucle des échecs (à lire avant tout debug)
    AGENTS.md          règles pour les IA qui développent ce projet

## Commandes

    cargo build
    cargo run
    cargo build --release

Projet développé uniquement par IA : chaque session commence par AGENTS.md puis TODO.md et ATTEMPTS.md. Détail dans docs/WORKFLOW_IA.md.
