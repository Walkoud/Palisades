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
