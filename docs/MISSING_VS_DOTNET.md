# Écart Palisades .NET → Palisades Rust et objectif 240 Hz

Date : 2026-12-18.
Sources inspectées :
- .NET : `C:\Users\volka\Desktop\Palisades` (branche main, commit `88d3f78`, version 2.0.4), 100 fichiers `.cs`/`.xaml` hors bin/obj, 50 382 lignes, 783 clés de traduction (`Localization/translations.en.json`).
- Rust : ce dépôt (`src/`, `docs/`, `TODO.md`), commit `49606f6` + WIP non commité (overlay transparent, ADR-016).

Méthode : comparaison fichier par fichier des modèles, services, plugins, vues et clés de traduction du .NET avec le code Rust. Chaque point cite le fichier/méthode .NET de référence et l'état Rust constaté. Les éléments présents dans le .NET mais jamais atteints (code mort) sont isolés en section 3 : ne pas les reprendre.

Légende : `[ ]` absent, `[~]` partiel ou coquille, `[x]` présent et fonctionnel, `[mort]` code mort côté .NET.

---

## 1. Objectif fluidité absolue (240 Hz → 240 fps)

### 1.1 Ce que le .NET fait et ce qu'il a mesuré

Références : `AGENT_HANDOFF_ANIMATIONS.md`, `PALISADES_ANIM_DEBUG_REPORT.txt`, `ViewModels/ContainerViewModel.cs`, `Views/Controls/ContainerControl.xaml.cs`.

- **Boucle d'animation** : `CompositionTarget.Rendering` (WPF, appelé à chaque frame du moniteur, donc 240 Hz sur écran 240 Hz). Animations **basées sur le temps** : `elapsed = (UtcNow - start).TotalMilliseconds`, `t = min(1, elapsed / duration)`, easing `smoothstep = t*t*(3-2*t)`, puis `ClipHeight = from + (to-from)*eased`. Jamais de nombre de frames fixe.
- **Animations existantes** :
  - `StartHeightAnimation` / `StartWidthAnimation` : ouverture/fermeture des containers, rideaux (curtains), auto-hide. Pendant l'animation, seule la découpe (`ClipHeight`/`ClipWidth`) change ; la hauteur/largeur réelle est épinglée à `max(from, to, FullHeight)` pour éviter tout re-layout.
  - Garde-fous : pas de redémarrage si déjà à la cible ; une seule animation de taille active à la fois (`_activeHeightAnimOwner` / `_activeWidthAnimOwner`), le container précédent saute à son état final ; changement d'opacité différé (`SchedulePendingOpacity`) pendant une animation de taille.
  - `StartOpacityAnimation` : remplacé par un **snap** (`CurrentOpacity = to`) — l'animation d'alpha frame par frame sur la grande surface layered coûtait ~30 ms par changement.
  - `UpdateContentCache` : `BitmapCache` (RenderAtScale = DPI) posé sur le contenu pendant une découpe partielle pour ne pas re-rasteriser les icônes à chaque frame, retiré quand le contenu redevient entier.
  - `UpdateClip` : géométrie `RectangleGeometry` réutilisée (pas d'allocation par frame).
  - `DropShadowEffect` : coûteux (blur software re-calculé à chaque frame) ; le supprimer rendait les animations fluides. À ne pas refaire en per-frame.
  - Android : `AnimateAndroidOpen` / `AnimateAndroidClose` / `StartAndroidGrow` / `FinishAndroidOpen` / `FinishAndroidClose` / `OnAndroidRenderFrame`, backdrop `ApplyAndroidBackdropAsync` + `BoxBlur`/`BlurAxis`, styles `Scale`, `Zoom`, `SlideUp`, `Fade`, `Elastic`.
  - Dynamic Island : `AnimateExpand`, `PlayOpenAnim` / `PlayCloseAnim`, `AnimateWidgetSwitch`, `ExpandMs` / `FadeMs`, `ExpandOnHover`, `HoverOpen` / `HoverClose`, `ExpandUp`.
- **Cause racine du plafond ~60 Hz dans le .NET** : l'overlay était une fenêtre **layered enfant** du WorkerW (`GWLP_HWNDPARENT`). Windows/DWM ne compose pas correctement les layered child → présentation plafonnée ~60 Hz quel que soit le nombre d'updates UI. En top-level layered, la présentation suit la fréquence écran (240 Hz mesuré).
- **Limite restante non résolue dans le .NET** : une **seule grande surface layered** (4480×1440) ; chaque changement d'opacité/couche alpha coûte ~30 ms, et le survol d'un autre container pendant une fermeture provoque des gaps de 33-34 ms. Recommandation du rapport : **une fenêtre par container** (ou par écran) pour que chaque animation ne recompose qu'une petite surface (~500×400), ou overlay opaque avec wallpaper en fond (casse Wallpaper Engine).

### 1.2 Ce que le Rust fait aujourd'hui

Références : `src/app.rs` (`update_impl`, `overlay_frame`, `logic`), `src/app/dashboard.rs` (`draw_island`, `draw_nowplaying_bar`), `src/platform/dwm.rs`, `docs/DECISIONS.md` ADR-016.

- **Rendu** : egui + glow (OpenGL), mode immédiat. L'overlay est un **viewport enfant top-level** `Palisades Overlay` plein écran (2560×1440), `WS_EX_LAYERED` posé avant la surface GL (ADR-016), hôte racine `Palisades Host` 1×1. Dashboard, Island (340×56 repliée, 380×300 étendue, `src/app.rs` `update_impl`) et barre Now Playing sont des viewports séparés.
- **Animations réellement implémentées** :
  - Curtain : `ctx.animate_bool_with_time(Id::new(("curtain_anim", idx)), curtain_open, animation_speed_ms/1000)` puis interpolation linéaire du rect (`src/app.rs:1211-1221`).
  - Collapse/expand container (ajouté 2026-12-18) : tween temporel `src/core/anim.rs` (smoothstep sur `animation_speed_ms`, clip sans re-layout, `container_anims` dans `overlay_frame`) ; repaint par frame uniquement pendant l'animation.
  - Island expand/collapse (ajouté 2026-12-19) : `IslandState::viewport` (`ExpandAnimator`, ease-out-cubic, `island_expand_duration_ms`) pilote la taille du viewport 340×56 ↔ 380×300 et sa position centrée ; contenu basculé à progression > 0,9 (fenêtre presque à taille finale), rayon interpolé, repaint par frame pendant l'animation ; les frames comptent dans les rafales framestats.
  - Panneau Android (ajouté 2026-12-19) : ouverture/fermeture temporelle (fade + slide-up 18 px + backdrop dim, `android_animation_duration_ms`) ; panneau démonté une fois le repli terminé.
  - Transitions hover (ajouté 2026-12-19) : opacité idle↔active, bordure, teinte du header et boutons du header en fondu 180 ms (`animate_bool_with_time`).
  - Toujours absents : animation de switch de widget Island, styles d'ouverture Android `Scale`/`Zoom`/`Elastic` + blur/darkening, ombre sous les containers (le menu en a une, `src/app/menu.rs:148`).
  - Tests headless (ajouté 2026-12-19) : `cargo test --offline` (24 tests) exécute le rendu egui en mémoire sans fenêtre ni worker (overlay, dashboard, Island, barre Now Playing, animations collapse/Android, géométrie du viewport Island) ; n'exécute pas `update_impl`, les vrais viewports ni le redimensionnement réel : la validation visuelle et la mesure 240 Hz restent runtime.
- **Boucle de repaint** : `ctx.request_repaint_after(1000 ms)` au repos, `100 ms` si `passthrough`, `250 ms` si horloge/sysmon, `500 ms` si média en lecture (`src/app.rs:1136-1145`), plus un tick z-order/restauration toutes les 500 ms (`src/app.rs:1100-1129`). `animate_bool_with_time` et le tween de collapse/expand demandent un repaint par frame pendant l'animation. Instrumentation ajoutée : `src/core/framestats.rs` (`PALISADES_FRAMESTATS=1`, une ligne par animation terminée dans `%TEMP%\palisades_frames.log` — seules les frames actives sont mesurées, le repos est ignoré — : fps, p50/p95/p99, max, slow8, drop16 ; voir `docs/PERF.md`). Pas de réglage explicite de vsync/swap interval (défaut eframe) ; mesure runtime sur écran 240 Hz pas encore faite.
- **Coût par frame** : redraw complet de l'overlay (tous les containers, icônes, textes) + présentation d'une surface layered plein écran. C'est la même architecture « une seule grande surface layered » que le .NET, donc le même risque de hitch ~30 ms sur changement d'alpha/survol. À mesurer sur cette machine (240 Hz, RX 6900 XT).

### 1.3 Cible et plan pour 240 fps

Budget frame à 240 Hz : **4,17 ms** (p99 < 4,17 ms idéalement, < 6 ms toléré).

1. **Mesurer d'abord (porte de décision)**
   - Instrumenter : compteur de frames interne (feature debug ou variable d'env) — frames, FPS présentés, p50/p95/p99, max gap, slow > 8 ms, dropped > 16 ms, durée d'animation. Équivalent `[AnimPerf]` du .NET. Compléter par PresentMon/ETW DXGI pour confirmer les FPS réellement présentés à 240 Hz. (Livré : `src/core/framestats.rs`, `PALISADES_FRAMESTATS=1`, voir `docs/PERF.md`.)
   - Mesurer le chemin actuel (overlay layered plein écran) pendant : ouverture/fermeture container, expand Island, ouverture Android, curtain, survol d'un autre container pendant une animation.
   - Si p99 < 4,17 ms et 0 frame > 16 ms : garder la surface unique et passer à l'étape 3. Sinon : étape 2 obligatoire.
2. **Architecture de présentation (si la mesure l'exige)**
   - **Une fenêtre layered par container** (ou par gadget), chacune petite (~500×400), avec `WS_EX_LAYERED` précoce (ADR-016), `HTTRANSPARENT` sur les zones vides, immunité Win+D par fenêtre (ADR-015), z-order bas. Chaque animation/alpha/survol ne recompose alors que sa petite surface. Garder l'overlay plein écran uniquement pour le fond transparent et le hit-test global, ou le supprimer.
   - Alternative : DirectComposition / Direct2D avec un visual par container (ADR requis, sort du cadre egui/glow).
   - Ne pas passer par `SetParent`/WorkerW (ADR-010 : rendu gelé) ni par une fenêtre layered enfant (plafond ~60 Hz, cf. rapport .NET).
3. **Moteur d'animation central, basé sur le temps**
   - Chaque animation = `{ id, start: Instant, duration, easing, from, to }`. À chaque frame, `t = (now - start) / duration`, easing `smoothstep` (ou cubic-bezier configurable), valeur = `lerp(from, to, eased)`. Fin exacte à `t >= 1`, suppression de l'animation, arrêt des repaints.
   - Pendant qu'au moins une animation est active : `ctx.request_repaint()` (frame suivante, vsync). Au repos : aucun repaint (hors timers gadgets déjà bornés).
   - Easing par défaut : `smoothstep` comme le .NET ; ajouter `ease_out_cubic` pour l'expand Island et `ease_out_back` pour `Elastic` Android si repris.
   - Respecter `AnimationSpeedMs` (container), `AndroidAnimationDurationMs`, `IslandExpandMs`/`FadeMs`, `ThemeSettings.AnimationSpeed` et `EnableAnimations`.
   - Garde-fous .NET à reprendre : ne pas relancer une animation déjà à la cible ; une seule animation de taille par container ; snap d'opacité (pas d'alpha animé sur la grande surface) ; pas de changement de layout pendant l'animation (animer un clip/scale, pas la taille réelle).
4. **Supprimer le polling de repaint**
   - Le repaint 100 ms quand `passthrough` (`src/app.rs:1138-1140`) est un polling à 10 Hz. Le remplacer par un événement : `WM_NCHITTEST` / sous-classement WndProc ou hook souris bas niveau qui ne réveille le thread UI que sur entrée/sortie d'une zone interactive. Idem pour le tick 500 ms z-order : garder un timer de secours large (2 s) + événements (Win+D hook, foreground change, `WM_WINDOWPOSCHANGING`).
   - Objectif : 0 repaint au repos, 0 % CPU, pas de réveil périodique pendant les animations.
5. **Hygiène de rendu par frame**
   - Icônes : textures déjà en cache (`src/icons/cache.rs`) ; ne jamais re-téléverser une texture par frame ; pendant un clip/scale, réutiliser la texture (équivalent `BitmapCache`).
   - Textes : éviter de reconstruire les galley/layouts à chaque frame ; éviter les `format!`/allocations par frame dans `overlay_frame` (le code clone `Container` et `Vec<Item>` par container à chaque frame : `let c = self.config.containers[idx].clone()` `src/app.rs:1207`, `display_items` cloné `src/app.rs:1335-1347` — à supprimer pendant les animations).
   - Pas de blur/drop shadow software par frame ; si ombre voulue, texture pré-rendue ou SDF dans le shader.
   - Éviter les changements d'alpha globaux sur la surface plein écran (snap ou par fenêtre).
   - Éviter les `request_repaint_after` courts dans les gadgets pendant une animation (les laisser à 1 s).
6. **Tests**
   - Tests headless (`cargo test --offline`) : rendu egui en mémoire sans fenêtre (overlay, dashboard, Island, barre, animations collapse/Android, géométrie du viewport Island) ; n'exécute pas `update_impl` ni de vraies fenêtres, ne remplace donc pas la validation visuelle ni la mesure 240 Hz.
   - Tester sur l'écran 240 Hz : 240 fps présentés pendant toutes les animations, 0 frame perdue, pas de hitch au survol d'un autre container, Win+D OK, clic-traversant OK, CPU repos ~0 %, RAM mesurée.
   - Tester aussi 60/120/144/165 Hz (l'animation doit suivre le refresh sans être capée à 60).

**Critères d'acceptation fluidité** :
- [ ] 240 fps présentés sur écran 240 Hz pendant toutes les animations (mesure instrumentée).
- [ ] p99 frame time < 4,17 ms (ou < 6 ms) ; 0 frame > 16 ms pendant une animation.
- [ ] Aucun hitch quand un autre container est survolé pendant une animation.
- [ ] Repaint uniquement pendant les animations/événements ; 0 repaint au repos.
- [ ] Win+D, clic-traversant, z-order bas et transparence AMD toujours OK après le changement d'architecture.
- [ ] RAM mesurée et consignée (budget < 50 Mo toujours visé, voir docs/PERF.md).

---

## 2. Fonctionnalités manquantes par domaine

### 2.1 Bureau, overlay et icônes

| État | Fonction | Référence .NET | État Rust |
|---|---|---|---|
| [ ] | Icônes du bureau non assignées rendues sur l'overlay quand les icônes Windows sont masquées : position libre, snap grille, multi-sélection (Ctrl/Shift), sélection rectangle, drag groupé, cut/copy/paste, suppression, renommage inline, menu shell, drag overlay → container, retour au bureau, positions mémorisées par résolution | `DesktopOverlayWindow.xaml.cs` : `RebuildDesktopIcons`, `AddIconElement`, `FindFreeDesktopIconSlot`, `HandleDragEnd`, `HandleRectSelect*`, `CutOverlayIconsToSystemClipboard`, `CopyOverlayIconsToSystemClipboard`, `PasteIntoDesktopAt`, `DeleteSelectedOverlayIcons`, `RenameIconInline`, `ShowOverlayIconContextMenu`, `MoveToContainer`/`ReturnToUnassigned` (ContainerManager), `Models/DesktopIconPosition.cs` | `src/platform/desktop.rs` ne fait que masquer/afficher les icônes ; aucune icône non assignée rendue, aucune position, aucune multi-sélection |
| [ ] | Corbeille sur l'overlay (`ShowRecycleBin`) : icône « Recycle Bin » ajoutée aux icônes non assignées de l'overlay | `DesktopOverlayWindow.xaml.cs:832-846` (`RebuildDesktopIcons`), `MainViewModel.ShowRecycleBin` (`ViewModels/MainViewModel.cs:142-147`) | Réglage `show_recycle_bin` présent dans le modèle Rust mais aucun rendu dans `src/app.rs` ; le réglage par container (`ShowRecycleBin`) est inutilisé dans les deux codebases (le .NET lit `Defaults.ShowRecycleBin`) |
| [ ] | Snap/magnétisme entre containers et bords d'écran (seuil 25 px, Alt pour désactiver), anti-collision, feedback visuel | `ContainerControl.xaml.cs` : `CheckSnap`, `ShowSnapFeedback`, `ClearSnap` ; `DesktopOverlayWindow.xaml.cs` : `SnapToGrid`, `ResolveCollisions` | Aucun (`snap_enabled` absent du modèle Rust) |
| [ ] | Resize sur multiples d'icônes (grille 60 px) | `ContainerViewModel.ResizeToIconMultiples` | Absent |
| [ ] | Clamp du drag dans l'écran (marge 40 px) | `ContainerControl.xaml.cs:1280-1281` | Absent |
| [x] | Recenter container | `ContainerViewModel` / bouton Recenter | `src/app/dashboard.rs:1432-1438` (centre sur l'écran principal) |
| [ ] | Création de container par tracé rectangle (drag-to-create) sur le bureau quand les icônes sont masquées + entrée « Palisades » dans le menu contextuel natif du bureau | `DesktopOverlayWindow.xaml.cs` : `ShowDrawToCreateMenu`, `StartRubberBand`, `FinishContainerDrag` | Seulement `--create-container` via le menu de registre (`src/app.rs:2486-2519`) ; pas de tracé rectangle ni de sous-menu natif Windows |
| [ ] | Fusion de containers (drag du header sur un autre + confirmation) | `DesktopOverlayWindow.xaml.cs` (merge), `Dialog_MergeConfirm` | Absent |
| [ ] | Hotkeys par raccourci (`ShortcutItem.Hotkey`) et par bouton SVG : enregistrement global `RegisterHotKey` + `WM_HOTKEY` | `DesktopOverlayWindow.RefreshGlobalHotkeys`, `ParseHotkeyString`, `WM_HOTKEY` (`DesktopOverlayWindow.xaml.cs:5395-5460, 2732-2749`) | Champ `hotkey` éditable dans le dashboard (`src/app/dashboard.rs:1162`) mais aucun `RegisterHotKey` dans `src/` |
| [ ] | Watchdog redémarrage d'explorer.exe (réappliquer l'overlay / le parentage) | `DesktopOverlayWindow.xaml.cs` : `CheckExplorerRestart`, `OnExplorerRestarted`, `StartExplorerWatchdog` | Absent |
| [ ] | Pause globale quand une app plein écran a le focus (`PauseWhenFullscreen`, timer 2 s) | `App.xaml.cs` (`_fullscreenTimer`), `Services/FullscreenDetector.cs`, `ContainerModel.PauseWhenFullscreen` | Seule la barre Now Playing se masque en plein écran (`src/app.rs:1070`) ; pas de pause globale |
| [x] | Menu contextuel du bureau « Create Palisades Container » | `App.xaml.cs` / `DesktopOverlayWindow` | `install_desktop_context_menu` (`src/app.rs:2486`) ; équivalent fonctionnel du menu « Palisades » sur le bureau via clic-traversant (menu Windows natif), pas un manque bloquant |
| [ ] | Instance unique (mutex global + `KillExistingInstance` qui tue les autres processus Palisades) + journaux `crash.log` / `debug.log` | `App.xaml.cs` : `Global\Palisades_SingleInstance`, `KillExistingInstance`, `crash.log` | Absent |
| [ ] | Auto-backup toutes les 5 min : tous les `*.json` de `%LOCALAPPDATA%\Palisades` copiés dans `backups/` (20 derniers conservés) | `App.xaml.cs` : `StartAutoBackup` / `StopAutoBackup` | Absent |
| [ ] | Export / Import config JSON (avec avertissements de version) | `ArcticShelterWindow` : `Sidebar_Export`, `Sidebar_Import`, `Dialog_Import*` | Seulement « Restore Configuration » = import legacy (`src/app/dashboard.rs:2152`) ; pas d'export ni d'import du format Rust |
| [ ] | Vérification des mises à jour (API GitHub releases + lien de téléchargement) | `ArcticShelterWindow.CheckUpdate_Click`, `DownloadUpdate_Click`, `CompareVersions` | Absent ; texte « Local build - no update server configured. » (`src/app/dashboard.rs:2178`) |
| [ ] | Langue EN/FR (783 clés, `language.json`, changement dynamique) | `Services/TranslationService.cs`, `Localization/translations.en.json` / `.fr.json` | Interface anglaise en dur ; sélecteur figé sur English (`src/app/dashboard.rs:2077-2083`) |
| [ ] | Afficher les extensions de fichiers (`ShowFileExtensions`) | `Models/ShortcutItem.cs` (`ShowFileExtensions`), `Db_ShowFileExtensions` | Absent |
| [~] | Vue Détails avec colonnes Icône / Nom / Type / Chemin cible | `ContainerControl.xaml.cs` (`ViewMode`, `IsDetailsView`, `ShortcutItem.DisplayType`) | Vue Détails minimale : icône + nom seulement (`src/app.rs:1542-1560`) |
| [x] | Flèche de raccourci, noms sur 2 lignes, compteur d'items | `ContainerControl` | `draw_item_cell` (`src/app.rs:327-420`), `show_counter` |
| [ ] | Renommage inline du titre (double-clic sur le titre) | `ContainerViewModel.BeginEditTitle` / `CommitEditTitle` / `CancelEditTitle`, `ContainerControl.TitleEdit_*` | Absent (renommage uniquement via dashboard / menu) |
| [ ] | Réordonnancement des icônes par drag dans le container **et déplacement entre containers** (multi-sélection) | `Views/Controls/ShortcutReorderHandler.cs` (`Drop`, `FindContainerForShortcut`), `ContainerControl.ReorderAtCanvasPoint` | Absent (`reorder` = 0 occurrence dans `src/`) |
| [ ] | Multi-sélection + rubber band dans un container, 8 poignées de resize (bords + coins, actives même poignée masquée), dialogue « Add shortcut » (`.lnk`/`.url`), bouton « + » SVG dans le container | `ContainerControl.xaml.cs` : `StartRubberBand`/`UpdateRubberBand`/`EndRubberBand`, `_selectedShortcuts`, `ResizeLeft/Right/Top/Bottom/TopLeft/TopRight/BottomLeft/BottomRight`, `OnRequestCreateShortcut`, `AddSvgButton_MouseDown` ; `ContainerControl.xaml:1557-1586` | Sélection unique (`selected_item`, `src/app.rs:144`), une seule poignée coin bas-droit 18×18 (`src/app.rs:1591-1600`), pas de sélecteur `.lnk` (ouvre le dashboard), ajout SVG via dashboard seulement |
| [x] | Cut / copy / paste / undo suppression de raccourcis (Ctrl+Z) | `ContainerViewModel.CopySelectedShortcuts` / `CutSelectedShortcuts` / `PasteShortcuts` / `UndoLastDelete` | `clipboard` + `undo_delete` dans `src/app.rs:145-146, 583, 906-948` |
| [~] | Recherche dans le header | `ContainerControl.SearchBox_*`, `StartSearchIdleTimer`/`CancelSearchIdleTimer` | `search_open` / filtre (`src/app.rs:139, 1449-1520`) ; pas d'auto-fermeture après inactivité |
| [x] | Drag & drop Explorer → container, lancement, runas, menu shell natif | `DesktopOverlayWindow`, `ShellContextMenu` | `handle_dropped`, `platform/shell.rs`, `platform/shellmenu.rs` |
| [~] | Curtain mode (onglet au bord, survol, pin) | `ContainerViewModel.SetCurtainOpen`, `ContainerControl.DockCurtainToScreenEdge`, `AutoDetectCurtainDirection`, `CurtainHeaderMode` (Vertical/Stacked/Hidden) | `open_curtains` + animation `animate_bool_with_time` (`src/app.rs:1169-1221`) ; auto-détection de direction et dock au bord absents (vérifié) |
| [~] | Folder portal : miroir d'un dossier, synchro temps réel, « Change Folder », « Sync All Portals » | `ContainerManager` (`FileSystemWatcher`), `FolderPortal_*`, `PopulateFolderShortcuts` | `portal_cache` avec TTL 10 s (`src/app.rs:1335-1347`) : pas de watcher, pas de Change Folder / Sync All ; `read_folder_items` et `handle_dropped` ne parsent ni `.lnk` ni `.url` et ne trient pas les dossiers en premier |
| [~] | Auto-sort : catégories, destination, « Import matching », « Sort all », « Keep originals after sort », notification toast, toggle global | `Services/AutoSortManager.cs`, `ContainerModel.KeepOriginalsAfterSort`, `TrayService.ShowNotification` | `src/core/autosort.rs` (watcher `FindFirstChangeNotification`, catégories, destination, import matching, sort all) ; pas de `KeepOriginalsAfterSort`, pas de toast ; `AutoSortCategories` n'est pas importé par `import_legacy.rs` et la catégorie Rust « Applications » diffère de « Programs » (.NET) |
| [~] | Snapshots : capture manuelle + auto sur changement de résolution, type Manual/Auto, max snapshots, notes + thème + opacité globale inclus, renommer/supprimer/restaurer | `Services/SnapshotManager.cs`, `Models/SnapshotModel.cs`, `Db_AutoSnapshot`, `Db_MaxSnapshots` | Capture manuelle seulement, containers + gadgets seulement (`src/core/config.rs:92-97`, `src/app/dashboard.rs:1596-1709`) ; pas de notes, thème, type Auto, max, auto-snapshot |
| [~] | Thèmes : 8 presets + fichiers `.xaml` personnalisés (dossier Themes), créer un thème depuis un container, supprimer, ouvrir le dossier, appliquer à tous / à un container | `Services/ThemeService.cs`, `Themes/*.xaml`, `Db_Theme_*`, `CreateThemeFromContainer_Click`, `DeleteTheme_Click`, `OpenThemesFolder_Click` | 8 presets + lecture seule des `.xaml` (`src/core/theme.rs:184-222`), application à tous / spécifique ; « Create theme from container » est un texte mort (`src/app/dashboard.rs:1875-1882`) ; pas de suppression ni d'ouverture du dossier |
| [ ] | Copier les propriétés d'un container vers un autre | `ArcticShelterWindow` (`Db_CopyPropertiesFrom`, `Db_CopyProperties`) | Absent |
| [ ] | Reset Database / Hard Reset | `Db_ResetDatabase`, `Sidebar_HardReset` | Absent |
| [ ] | Live preview dans le dashboard, vue Containers en Cards / Simple list | `LivePreviewToggle`, `ContainerCardView`, `ContainerListView` | Absent (liste simple uniquement) |
| [ ] | Réglages desktop globaux (DeskPanel) : `ShowDesktopShortcutArrow`, `ShowRecycleBin`, `ShowDesktopResizeHandle`, `OnlyShellContextMenu`, `SnapEnabled`, `WidgetScrollbarMode` (Auto/Fade/Hidden/Overlay), `WidgetHeaderOnHover` ; changer ces défauts s'applique aux containers existants | `MainViewModel.cs:128-201`, `DesktopOverlayWindow.xaml.cs:2281-2292`, `Services/WidgetChrome.cs` | Pas de page de réglages desktop globaux ; en Rust les défauts ne s'appliquent qu'aux nouveaux containers (`src/app/dashboard.rs:1524-1525`) ; scrollbar/header hover absents |
| [ ] | Carte Contributors (API GitHub) + liens GitHub / Buy Me a Coffee | `Models/ContributorModel.cs`, `MainViewModel.FetchContributorsAsync`, `ArcticShelterWindow.xaml:2856`, `GithubLink_Click`, `BuyMeACoffeeLink_Click` | Absents |

### 2.2 Containers (modèle et comportement)

Champs présents dans `Models/ContainerModel.cs` (.NET) et absents ou non exploités dans `src/core/container.rs` (Rust) :

- `FullHeight` (hauteur mémorisée avant repli) — absent ; `PositionSnapshot.FullHeight` absent de `resolution_positions` (`[f32; 4]`).
- `AutoHideOnEdge` — absent.
- `HideAddSvgButton`, `SvgImageSize`, `SvgButtonSize`, `SvgButtonShowBg` — absents.
- `AndroidPanelGradientEndColor`, `AndroidPanelBackgroundOpacity`, `AndroidOpenOpacity`, `AndroidClosedOpacity`, `AndroidPanelShowBorder`, `AndroidTitleTwoLine`, `AndroidOpenAnimation`, `AndroidBackdropMode` — absents.
- `KeepOriginalsAfterSort`, `IsAutoSortManaged` — absents.
- `AutoSnapshotEnabled`, `MaxSnapshots` — absents.
- `PauseWhenFullscreen` — absent.
- `SnapEnabled` — absent.
- `PrivateBoxAutoLockSeconds` — absent.
- Tous les champs Discord hérités par container (`DiscordPresenceEnabled`, `DiscordClientId`, `DiscordSourcePriority`, `DiscordShowWhenIdle`, `DiscordShowWhenPaused`, `DiscordShowTitle`, `DiscordShowArtist`, `DiscordShowApp`, `DiscordShowElapsed`, `DiscordShowCover`, `DiscordLargeImage`, `DiscordSmallImage`, `DiscordPrivateMode`, `DiscordButtonsEnabled`, `DiscordButton1Label`, `DiscordButton1Url`, `DiscordButton2Label`, `DiscordButton2Url`, `DiscordStateUrl`, `DiscordDetailsUrl`, `DiscordLargeUrl`) — absents du modèle Rust (seuls 6 réglages globaux dans `DiscordSettings`).
- `ContainerThemeName` — présent dans le modèle Rust mais jamais appliqué (aucune occurrence hors import/modèle). Liste .NET : `Global`, `Custom`, les 8 presets, et les thèmes `.xaml` personnalisés (`ContainerViewModel.ContainerThemeNames`, `ContainerViewModel.cs:1325-1346`).
- `ShowFileExtensions` (statique) — absent.

Comportements manquants :

- [ ] **Auto-hide réel** : repli au header après `AutoHideDelayMs`, restauration au survol, animation de hauteur. Rust : `auto_hide` ne fait qu'afficher les contrôles du header (`src/app.rs:1428`) ; `auto_hide_delay_ms` n'est jamais lu. `AutoHideOnEdge` (.NET) est un aimant au bord d'écran à 15 px pendant le drag (`ContainerControl.xaml.cs:1376-1385`), absent de Rust.
- [x] **Animation collapse/expand** : `StartHeightAnimation` (smoothstep, `AnimationSpeedMs`, clip) ; Rust : tween temporel `src/core/anim.rs` (smoothstep sur `animation_speed_ms`, clip sans re-layout) ; garde-fou .NET « une seule animation de taille à la fois » non repris (chaque container a son tween).
- [~] **Animation d'ouverture/fermeture Android** : `AnimateAndroidOpen` / `AnimateAndroidClose` (`Scale`, `Zoom`, `SlideUp`, `Fade`, `Elastic`), `AndroidOpenOpacity` / `AndroidClosedOpacity`, backdrop `Panel` / `Full`, styles `Color` / `Blur` / `Darkening` (`DesktopOverlayWindow.xaml.cs:3811-3812, 4105, 4632`), `BoxBlur` ; Rust : ouverture/fermeture temporelle fade + slide-up 18 px + backdrop dim (`android_animation_duration_ms`) ; manquent les 5 styles .NET, `AndroidOpenOpacity`/`AndroidClosedOpacity`, backdrop `Panel`/`Full`/`Blur`/`Darkening` et `BoxBlur`.
- [ ] **Ombre sous les containers** (`DropShadowEffect` .NET) — absente côté Rust (le menu a une ombre, `src/app/menu.rs:148`).
- [~] **Effets hover** : fade des boutons du header, tint de bordure, `TitleHoverEffect` ; Rust : fondu 180 ms de l'opacité idle/active, de la bordure, de la teinte du header et des boutons du header ; pas de fondu des autres contrôles. Scrollbars : egui utilise par défaut des scrollbars flottantes qui s'estompent au survol/scroll (`ScrollStyle::floating`), le .NET a un fade temporisé 1,2 s — pas un manque bloquant.
- [ ] **Drag reorder des icônes** dans le container (voir 2.1).
- [ ] **Private Box** : auto-lock après N secondes (`ResetAutoLockTimer`, `PrivateBoxAutoLockSeconds`), bouton « Lock » manuel dans le dashboard (`LockContainer_Click`), et sécurité Rust à corriger : sel/IV générés par xorshift (temps + PID) au lieu d'un CSPRNG, comparaison de hash non constante (`src/platform/crypto.rs`).
- [ ] **SVG buttons** : rendu vectoriel (`Helpers/SvgRenderer.cs` : viewBox, paths, rect, circle, ellipse, polygon/polyline, line, g, transforms translate/scale/matrix/rotate/skew, fill/stroke, currentColor), éditeur complet (`Views/SvgButtonEditWindow.xaml.cs` : Browse File/Folder, aperçu live, 8 presets, import `.svg`, capture hotkey clavier, validation nom/target, clear) + bouton « + » dans le container ; Rust : édition de texte XML seulement (`src/app/dashboard.rs:1121-1180`), aucun rendu du `svg_content`.
- [ ] **Container themes prédéfinis** (`Global`, `Custom`, 8 presets, `.xaml`) appliqués au container (`ApplyThemePreset`).

### 2.3 Gadgets

Modèle `Models/PluginGadgetItem.cs` (.NET) vs `GadgetInstance` (`src/core/container.rs`) :

- Rust stocke déjà dans `custom` (JSON) : `margin_left/top/right/bottom`, `padding_left/top/right/bottom`, `bg_color`, `border_color`, `border_width`, `radius`, `hide_header`, `title_color`, `text_color`, `font_size`, `text`, `is_24hour`, `show_seconds`, `show_cpu`, `show_mem` (`src/app.rs:2073-2102`). `opacity` et `locked` sont utilisés (`src/app.rs:2098, 2171`).
- [ ] Champs typés manquants : `PluginId`, `HeaderBgColor`, `HeaderBorderColor`, `TitleFontSize`, `DockToTaskbar`, `BarLeft`, `BarTop`, `BarShowResizeHandle`, `BarFullWidth`, `BarHideFullscreen` (`BgOpacity`/`BorderThicknessValue` sont portés par `opacity`/`border_width` dans `custom`).
- [ ] **Widget chrome** (`Services/WidgetChrome.cs`, `Views/Controls/PluginGadgetWrapper.xaml(.cs)`, `WidgetSettingsMenu.cs`) : barre de titre, drag, poignée de resize, lock, renommer inline, bouton ✕, header au survol, mode de scrollbar global (`auto`/`hidden`/`overlay`/`fade` dans `widget_chrome.json`), menu de réglages par widget. Rust : drag basique + header minimal (`src/app.rs:2067-2200`), menu widget partiel (`src/app.rs:2196-2340`) et `draw_customization` (`src/app/dashboard.rs:2199-2532`) ; pas de resize handle, pas de renommage inline, pas de modes de scrollbar.
- [ ] **GadgetTypeDefaults** : mémorise le dernier `CustomData` par type de gadget (sauf PostIt) dans `gadget_type_defaults.json` pour les nouveaux widgets ; absent de Rust.
- [ ] **IslandDiag** : log de debug `island_debug.on` (rotation 300 Ko) ; debug seulement, absent de Rust.

Détail par gadget :

- **Horloge** (`Plugins/ClockGadgetPlugin.cs`) : 12 couleurs prédéfinies (Ice Blue, Matrix Green, Cyber Red, White, Amber Orange, Gold, Lime, Orange, Purple, Rose, Teal, Kawaii Pink), 24 h, secondes, taille de police. Rust (`src/gadgets/clock.rs`) : 24 h, secondes, taille, couleur passée en paramètre ; 5 couleurs seulement, dans le dashboard et le menu widget (`src/app.rs:2285-2291`) ; date en français codée en dur (`clock.rs:4-5`) au lieu de suivre la langue.
- **System Monitor** (`Plugins/SystemMonitorPlugin.cs`) : CPU/RAM on/off, intervalle 0,5 / 1 / 1,5 / 2 / 5 s. Rust (`src/gadgets/sysmon.rs`) : CPU/RAM on/off, mise à jour 1 s (`src/app.rs:850-852`), repaint 250 ms (`src/app.rs:1138-1141`), pas de réglage d'intervalle.
- **Post-it et notes** : le .NET a deux systèmes distincts.
  - Gadget Post-it (`Plugins/PostItGadgetPlugin.cs`) : texte riche (FlowDocument XAML), B/I/U, listes, cases à cocher, 9 fonds, 5 couleurs de texte, taille A+/A- (clamp 8–72), toolbar au survol, auto-save 800 ms dans `CustomData` (`XamlText`, `BackgroundColor`, `TextColor`, `FontSize`, `FontFamily`).
  - Notes séparées (`Models/NoteItem.cs`, `Views/Controls/NoteControl.xaml(.cs)`, `DesktopOverlayWindow.AddNote/RemoveNote/GetNotes/SaveNotesToDisk/RebuildNotes`) : titre éditable inline, contenu, position/taille, 9 couleurs de fond, 5 tailles (10/12/16/20/40), 5 couleurs de texte, mode sombre, drag, resize, suppression, auto-save 5 s, `notes.json`, incluses dans snapshots et export/import.
  - Rust : seul le gadget Post-it existe (`src/gadgets/postit.rs` : texte + taille + `bg_color`/`text_color` via `custom`, boutons B/I/U inertes). Bug : l'édition réécrit `g.custom = {text, font_size}` et efface `bg_color`/`text_color`/marges (`src/app.rs:2184-2192`) ; `mark_dirty` à chaque frappe réécrit `config.json`. Pas de système de notes séparé, pas de titre, pas de resize handle, pas de mode sombre.
- **Now Playing** (`Plugins/NowPlayingPlugin.cs`, `Views/NowPlayingBarWindow.xaml.cs`, `Services/ExternalNowPlaying.cs`) :
  - [ ] 5 layouts : Classic, Compact, Fluent, Taskbar, Taskbar Slim (`BuildClassicLayout`, `BuildCompactLayout`, `BuildFluentLayout`, `BuildTaskbarLayout`, `BuildTaskbarSlimLayout`). Rust : un seul layout (`src/gadgets/nowplaying.rs`).
  - [ ] Couleur d'accent (12 couleurs), couleur du texte et des boutons (13 couleurs chacune), mode sombre, afficher/masquer cover, seek bar, contrôles, label d'app.
  - [ ] Barre de progression + libellés position/durée (non interactive : `_seekBar` est une `ProgressBar` d'affichage, aucun drag), timer de position.
  - [ ] Liste des sources SMTC + source épinglée **persistée** dans `CustomData` (`ForcedSourceAppId`). Rust : `PinSource` existe dans le menu contextuel (`src/app.rs:683`) et `sources` est affiché (`src/app.rs:2257`), mais `pinned` reste en mémoire du worker SMTC (`src/platform/smtc.rs:22,57`), non persisté.
  - [ ] Pont `ExternalNowPlaying` : la **radio** (seule ; pas le foot) alimente le widget Now Playing et ses boutons play/next/prev.
  - [ ] Pin par gadget (`DockToTaskbar`) : le widget Now Playing est masqué dans l'overlay quand il est épinglé (`DesktopOverlayWindow.xaml.cs:2398-2400`) ; en Rust le pin est global (`settings.now_playing_bar`) et le widget reste dessiné en même temps que la barre (`src/app.rs:2162`).
  - [ ] Barre taskbar : pleine largeur (`BarFullWidth`), masquer en plein écran (`BarHideFullscreen`), poignée de resize (`BarShowResizeHandle`), fermer, drag (double-clic = full width), placement selon le bord de la taskbar, style du gadget, menu clic droit complet, position/taille persistées. Rust : viewport fixe 580×52 (`src/app.rs:1074-1082`), masquée en plein écran (`src/app.rs:1070`), pas de resize/pleine largeur/réglages.
- **Radio** (`Plugins/RadioPlugin.cs`, `Services/RadioBrowserService.cs`) :
  - [ ] Lecture HLS/ICY/AAC robuste via LibVLC dans le .NET ; Rust : rodio sur flux HTTP (`src/net/radio_browser.rs`), à valider sur les stations HLS ; pas de pause/reprise (play/stop seulement), pas de dernière station persistée, pas d'événements buffering/erreur.
  - [ ] Artwork (favicon station ou cover iTunes), couleur d'accent, opacité des cartes, thème, cache favicons.
  - [ ] Précédent / suivant favori (`StepFavorite`), recherche debounced, recherche par tag fusionnée (`SearchAsync` nom + tag), `ReportClick`, champs `uuid`/`codec`/`votes`/`language`, recherche Google. Rust : favoris persistés dans `settings.radio_favorites`, volume, play/stop, recherche par nom, et top stations déjà chargé quand la requête est vide (`src/net/radio_browser.rs:119-121`).
  - [ ] Intégration Now Playing (`ShowInNowPlaying`, pont `ExternalNowPlaying`) et Discord (`ShowOnDiscord`).
  - [ ] Volume radio non persisté en Rust (`RadioState.volume` en mémoire, `src/gadgets/radio.rs:21,33`).
- **Football** (`Plugins/FootballPlugin.cs`, `Services/EspnService.cs`) :
  - [ ] Ligues suivies multiples (`Subscribed leagues`), favoris équipes + ligues (`IsLeagueFavorite`), tri favoris en tête.
  - [ ] Sections Today / Tomorrow / Yesterday / Upcoming / Finished, `FinishedHours`, `FinishedPosition` (top/bottom), `FinishedTextColor`, `ShowFinishedHeader`, `ShowFinishedDates`, `MaxMatches`, `DateFormat` (texte / numérique / jour+numérique).
  - [ ] Style de cartes : Dark cards / Classic rows (`RenderDarkCards`, `RenderMatches`).
  - [ ] Clic sur match : détails (`OpenMatchDetails`, buteurs `BuildScorers`, compositions `EnsureRosterAsync`, logos ligue `EnsureLeagueLogoAsync`) ou recherche Google.
  - [ ] Intervalle de rafraîchissement configurable, `ShowCrests`, filtres rapides, cache rosters disque, Discord live pour équipe suivie (`ReportLiveToDiscord`).
  - Rust (`src/gadgets/football.rs`, `src/net/football_api.rs`) : un seul slug de ligue saisi à la main, liste de matchs, favoris équipes (☆), crests, bouton Refresh. Le reste manque.
- **Discord** (`Services/DiscordPresenceService.cs`, `Services/DiscordArtUploader.cs`) :
  - [ ] Boutons cliquables (2 boutons + URLs), liens state/details/large image, petites/grandes images, `ShowTitle/Artist/App/Elapsed/Cover`, priorité par app avec fallback, mode privé complet, timer écoulé, présence radio et football live, rapports multi-apps + priorité, envoi debouncé/espacé, `ReaderLoop` sur le pipe, retry 20 s, marqueur `⏸ Paused`.
  - [ ] Artwork : aucun upload (uploads abandonnés) ; `DiscordArtUploader` résout des URL directes via instances Piped (vignette YouTube pour navigateur) et l'API Apple Search/iTunes (`artworkUrl100` → `600x600bb`), avec cache et détection navigateur. Pas de Deezer.
  - Rust (`src/platform/discord.rs`) : pipe IPC, titre/artiste/privé, `client_id`, `timestamps.start` en lecture, `show_when_idle`/`show_when_paused` utilisés (`src/app.rs:828-832`), pas de boutons/URLs/priorité/art/élapsed/retry. `src/gadgets/discord.rs` est du code mort jamais appelé.
- **Dynamic Island** (`Views/Controls/DynamicIslandControl.xaml.cs`, `Services/DynamicIslandService.cs`, `Views/DynamicIslandBarWindow.cs`, `ViewModels/DynamicIslandViewModel.cs`) :
  - [x] Thème existant côté Rust : 10 presets (`island_theme`, `src/core/theme.rs:41-54`, sélection `src/app/dashboard.rs:1999-2022`).
  - [ ] Widgets : Now Playing, Clock, System Monitor, Radio, Football, PostIt, **Container Portal** (`ContainerPortal:<id>`, styles Grid/Compact/List/Details, IconSize, Columns, Gap, ShowLabels, BgOpacity, clic lance, synchro live). Rust : 5 widgets en dur (Horloge, Système, Now Playing, Radio, Football), pas de Post-it, pas de portail.
  - [ ] Ordre des widgets configurable, cases à cocher + hauteur par widget (`IslandWidgetOption`, `WidgetHeights`, resize 120–700), prompt « réutiliser les réglages du widget du bureau », index de widget persisté, état `Minimized`.
  - [ ] Position : 7 placements (`TopCenter`, `TopLeft`, `TopRight`, `BottomCenter`, `BottomLeft`, `BottomRight`, `Custom`), position custom, `OffsetX/Y`, `ExpandUp`, `MaxWidth`, `Width`, opacité, corner radius ; épinglée devant la barre des tâches (`PinTaskbar`) ou libre (drag, Alt+drag), barre dédiée (`BarLeft`/`BarTop`, Unpin au clic droit, masquage plein écran, collage bas, recentrage, multi-écrans).
  - [~] Animations : expand/collapse animé (ease-out-cubic, `island_expand_duration_ms`, resize + recentrage du viewport, contenu basculé à mi-course) et hover open/close avec réveil à échéance ; manquent `PlayOpenAnim`/`PlayCloseAnim`, `AnimateWidgetSwitch`, `ExpandMs`/`FadeMs`, `ExpandOnHover`, garde d'occlusion (`IsOccludedByForeignWindow`), `Alt` suspend l'expand.
  - [ ] Pagination scroll centrée, auto-pause plein écran, background timer gating (`island_enabled`).
  - Rust (`src/app/dashboard.rs` `draw_island`) : viewport 340×56 replié / 380×300 étendu (`src/app.rs` `update_impl`) en haut centré, 5 widgets, expand/collapse animé ease-out-cubic et hover open/close ; pas de drag/pin/resize/réglages par widget ; le dashboard liste les widgets mais sans cases ni ordre.
- **Plugins** (`Services/PluginService.cs`, `Plugins/IPlugin.cs`, `Plugins/PluginContext.cs`) :
  - [ ] Plugins DLL externes : chargement depuis `Plugins/`, `IPlugin` (`OnLoad(PluginContext)`, `OnUnload`), `RegisterGadget`, `AddMenuAction`, dossier plugins, refresh, ajout de widget.
  - Rust : plugins intégrés uniquement (enum `GadgetKind`), pas de chargement DLL, pas de bouton Open Plugins Folder / Refresh Plugins.
- [ ] **Framework gadget par trait** : `GadgetKind` + match dans `app.rs` au lieu d'un trait (TODO phase 3 non coché, sans impact visible).

### 2.4 Dashboard, réglages, packaging

Réglages spécifiques (les points communs avec 2.1 — langue, updates, backup/export, reset, copier propriétés, live preview, Cards/List — sont listés une seule fois en 2.1) :

- [ ] **Réglages Discord avancés** : priorité par app (ajout/suppression/monter/descendre), boutons 1/2 (label + URL), URLs state/details/large, images large/small, show title/artist/app/elapsed/cover, idle/paused, client ID, private mode.
- [ ] **Réglages Football** : ligues suivies, favoris, date format, finished (heures, position, couleur, header, dates), max matches, refresh interval, card style, match click (details/Google), show crests, Discord live.
- [ ] **Réglages Radio** : panneau dashboard complet (volume, artwork favicon/iTunes, accent, card opacity, Discord, Now Playing) ; Rust : volume et favoris présents mais volume non persisté.
- [ ] **Réglages Clock** : panneau dashboard complet (12 couleurs, 24 h, secondes, taille) ; Rust : 24 h, secondes, taille et 5 couleurs présents.
- [ ] **Réglages System Monitor** : show CPU, show RAM, intervalle 0,5–5 s.
- [ ] **Réglages Post-it** : 9 couleurs de fond, 5 couleurs de texte, 5 tailles, mode sombre.
- [~] **Réglages widget** : partiellement présents dans `draw_customization` (`src/app/dashboard.rs:2199-2532`) et le menu widget (`src/app.rs:2196-2340`) : hide header bar, lock widget, opacité, bordure/rayon, largeur/hauteur/position, marges/paddings, pin barre Now Playing, horloge (secondes/24 h/5 couleurs/4 tailles), sysmon CPU/RAM, taille police post-it, favoris football, rename/delete. Manquent : renommage inline, poignée de resize, réglages Now Playing (layout/couleurs/source/toggles), Radio, Portal, Post-it couleurs, intervalle SysMon, 12 couleurs horloge, pin taskbar par gadget.
- [ ] **SVG Button Editor** : presets, import `.svg`/image, aperçu vectoriel live, capture hotkey, validation, clear.
- [ ] **Thèmes** : créer depuis un container, supprimer, ouvrir le dossier Themes, appliquer à un container.
- [~] **App Settings** : présents = restart/exit, version, performance, autostart, auto-sort. Manquent : auto-snapshot, max snapshots, snap containers, pause fullscreen, show file extensions, reset database, hard reset, GUI Theme (couleurs fond/texte du dashboard), liens GitHub / Buy Me a Coffee. Auto-save config : réglage absent, comportement équivalent (sauvegarde immédiate sur `mark_dirty`).
- [ ] **Dashboard** : recherche (`MainViewModel.SearchFilter`), preview de snapshot au clic, « Apply options to all containers », « Import defaults from container », « Refresh all containers », « Sync all folder portals », copie de propriétés, lock manuel Private Box.
- [ ] **Installateur Inno Setup** (ADR-012) : seul `dist/palisades-rust-portable.zip` existe.
- [ ] **Budget RAM < 50 Mo** : 129–181 Mo mesurés au repos (docs/PERF.md) ; objectif non atteint.
- [x] **Version affichée** : `v{CARGO_PKG_VERSION}` dans la sidebar et App Settings (`src/app/dashboard.rs:2176, 2189`).
- [~] **Tray** : 9 entrées du .NET (`src/window/tray.rs`), clic gauche = dashboard. Manquent : notifications balloon (démarrage, auto-sort, menu contexte installé), icône `icon.ico` (icône générée 32×32), double-clic = afficher, tooltip « (suspended) ».
- [x] **Autostart** : clé registre Run (`platform/shell.rs:set_autostart`).
- [~] **Import legacy** : `src/core/import_legacy.rs`, 12 containers + 2 gadgets. `AutoSortCategories` n'est pas importé ; la catégorie Rust « Applications » diffère de « Programs » (.NET).

### 2.5 Limites connues déjà documentées

- Multi-écrans : overlay sur l'écran principal seulement (`dwm::screen_size` = écran principal) ; le .NET couvre tout le virtual screen et mémorise les positions par résolution.
- DPI autre que 100 % non testé.
- SMTC, Discord et radio jamais validés en conditions réelles (station jouée, Discord ouvert, média en cours).
- Win+D : validé par l'utilisateur après ADR-016.

### 2.6 Écarts complémentaires (détail fichier par fichier dans `docs/COVERAGE_DOTNET_RUST.md`)

- **Démarrage/sortie** : aucun appel à `desktop::hide_icons()` dans `src/` (les icônes ne sont jamais masquées au démarrage et rien n'est restauré à la sortie ; seul `show_icons()` est appelé en suspend, `src/app.rs:774`) ; suspend ne stoppe ni auto-sort, ni Discord, ni workers radio/SMTC, ni timers ; événements `OnSessionSwitch` et snapshot auto à la sortie absents ; migration `MigrateShortcutIconPaths` absente ; logs `crash.log`/`debug.log` absents ; aucun container « All Apps » 500×400 centré au premier lancement (Rust : « Bienvenue » 420×320 à (80,80) sans thème).
- **Entrées** : hook clavier global `WH_KEYBOARD_LL` (.NET : Delete, Ctrl+C/X sans focus) probablement inopérant en Rust car l'overlay est `WS_EX_NOACTIVATE` (`src/platform/dwm.rs:74-130`, à vérifier en runtime) ; panneau Android ouvert hors hit-test (`src/app.rs:1182-1186` ne couvre que le rect container/tuile, pas le panneau) ; interactions Android manquantes (drag reorder, sélection rectangle, menu shell, renommage inline du titre, fermeture par clic backdrop, tuile 2×2, frost).
- **Recentering** : .NET centre sur `WorkingArea`, Rust sur `screen_size()`.
- **Champs éditables non appliqués** : `TitleFontFamily` et `TitleAlignment` sont dans le dashboard Rust mais jamais utilisés au rendu ; `SetShortcutArrow`/`SetResizeHandle` ne s'appliquent qu'aux nouveaux containers.
- **Thèmes / snapshots** : 5 `.xaml` .NET non livrés ; parseur Rust limité aux `SolidColorBrush` (pas `ImageBrush`/`DrawingBrush`) ; `ThemeSettings` (dark mode, accent, auto-hide taskbar, show titles, animation speed, enable animations, couleurs GUI) absents ; snapshot PNG par snapshot, import de snapshots, limite max au chargement, deep copy absents.
- **ContainerManager** : `notes.json`, `desktop_icons_positions.json`, `UnassignedShortcuts`, `SyncDeletedShortcuts`, `MoveAllToContainer`, `FindFreePosition`, `KeepOriginalsAfterSort` absents.
- **PluginService** : `plugins.json`/`plugingadgets.json` séparés, `OnUnload` à la désactivation, hook `GadgetTypeDefaults` absents.
- **FullscreenDetector** : exclusions `Shell_SecondaryTrayWnd`/`XamlExplorerHostIslandWindow`, `IsIconic`, écran de la fenêtre manquants. **AtomicFile** : pas de retry/backoff.
- **Football/ESPN** : favoris par ID ESPN + favoris de ligue (`Kind = "team" | "league"`), recherche d'équipes, filtres rapides, `TuneTimer`, backfill des matchs terminés, détection ligues féminines, logos de ligue, `CardScale`, fenêtre détails (moments clés, buteurs, stats, venue), 6 ligues par défaut, refresh 10 min ; crests téléchargés séquentiellement dans le worker Rust. **Radio** : pas de HLS, pas de cache favicons, pas d'événements buffering/erreur. **Now Playing** : SMTC en polling 2 s, visibilité des boutons selon `Controls.*Enabled`, bouton 📻, rapport Discord, décodage 144 px, nettoyage AUMID. **SysMon** : ligne « Palisades (this process) » ajoutée par Rust.
- **Faux code mort** : `RequestShowContainer` / `ShowContainerWindow` (`ViewModels/MainViewModel.cs:2206,2219`, branchés dans `App.xaml.cs:150` qui ajoute le container à l'overlay) sont bien vivants ; seul `ContainerWindow` est mort.

---

## 3. Code mort .NET (ne pas reprendre)

Vérifié dans le code .NET : ces éléments existent dans les sources mais ne sont jamais atteints à l'exécution.

- **4 fichiers entièrement morts** : `Views/MainWindow.xaml`, `Views/MainWindow.xaml.cs`, `Views/ContainerWindow.xaml`, `Views/ContainerWindow.xaml.cs`.

- **Win+Shift+H / Win+Shift+N** : enregistrés dans `Views/MainWindow.xaml.cs:50-52`, mais `MainWindow` est créé sans être affiché (`App.xaml.cs:209-210`, commentaire « legacy, kept for compatibility ») ; `ShowMainWindow()` (`App.xaml.cs:449-467`) ouvre `ArcticShelterWindow`, pas `MainWindow`. Les hotkeys ne sont donc jamais actifs.
- **« Dashboard hotkey »** : `DashboardHotkeyTextBox` (`ArcticShelterWindow.xaml.cs:1633, 1714`) édite le `Hotkey` du bouton SVG sélectionné, pas un raccourci du dashboard.
- **Mica backdrop** : présent seulement dans `Views/ContainerWindow.xaml.cs:186-209` ; `new ContainerWindow` n'a aucun appelant. `ContainerWindow` est du code mort.
- **Auto-hide plein écran du widget Now Playing** : `Plugins/NowPlayingPlugin.cs` ne contient aucune occurrence de fullscreen ; seules `NowPlayingBarWindow.xaml.cs:383` et `DynamicIslandBarWindow.cs:401` se masquent en plein écran.
- **`Views/MainWindow.xaml.cs`** : ancienne fenêtre principale legacy, non utilisée (contient aussi les dialogues Private Box, renommage snapshot et live preview jamais atteints).
- **`Services/DesktopService.cs`** : `EmbedInDesktop` (appel commenté dans `ContainerWindow`), `ScanDesktopShortcuts` et `GetDesktopWallpaper` n'ont aucun appelant.
- **`Views/Controls/PluginGadgetWrapper.xaml.cs`** : `BuildClockCustomMenu`, `BuildSysMonCustomMenu`, `BuildNowPlayingSourceMenu` et `BuildNowPlayingMenu` (lignes 528-949) ne sont jamais appelées ; le menu vivant est `WidgetSettingsMenu.Build`.

---

## 4. Priorisation proposée

### P0 — Fluidité 240 Hz (objectif produit)
1. Instrumentation frame time/FPS + mesure du chemin de présentation actuel à 240 Hz.
2. Décision d'architecture : surface unique si la mesure suffit, sinon une fenêtre layered par container (ou DirectComposition/Direct2D) ; garder Win+D, clic-traversant, z-order, transparence AMD.
3. Moteur d'animation central basé sur le temps (smoothstep, durée, garde-fous, arrêt des repaints).
4. Suppression du polling 100 ms / 500 ms ; repaint uniquement sur événement/animation.
5. Animations : collapse/expand container, auto-hide, Android open/close, Island expand/switch, hover transitions, curtain (déjà là) — sans allocation par frame.

### P1 — Fonctionnalités visibles manquantes
1. Icônes du bureau non assignées sur l'overlay + multi-sélection + drag + positions par résolution + corbeille.
2. Snap/anti-collision/resize grille + clamp + drag-to-create.
3. Hotkeys par raccourci/SVG (`RegisterHotKey`).
4. Auto-hide réel + collapse/expand animé + Private Box auto-lock.
5. Dynamic Island complète (widgets, ordre, drag/pin, resize, animations, réglages).
6. Now Playing : 5 layouts, couleurs, seek, barre taskbar complète, pont radio.
7. Football : ligues, favoris, sections, styles, détails, réglages.
8. Radio : prev/next favori, artwork, accent, Discord/Now Playing.
9. Discord : boutons/URLs, priorité, elapsed, art, show toggles, retry.
10. Post-it : couleurs, titre, resize, mode sombre, notes.json.
11. Snapshots complets (notes, thème, auto, max) + auto-backup + export/import config.
12. Langue EN/FR.
13. Pause plein écran globale + watchdog explorer.
14. SVG : rendu + éditeur complet.

### P2 — Confort et parité secondaire
1. Thèmes : création/suppression/ouverture dossier, container themes prédéfinis.
2. Update checker GitHub.
3. Plugins DLL externes.
4. Folder portal : watcher temps réel, Change Folder, Sync All.
5. Auto-sort : KeepOriginals, toast.
6. Détails : colonnes complètes, renommage inline, drag reorder.
7. Fusion de containers, copier propriétés, reset database, live preview, Cards/List.
8. Ombre sous les containers, effets hover.
9. Instance unique + crash.log.
10. Installateur Inno Setup.

### P3 — Interne / dette
1. Framework gadget par trait.
2. Réduction RAM < 50 Mo (ADR rendu natif si nécessaire).
3. Multi-écrans et DPI.

---

## 5. Checklist de vérification

Fluidité : voir les critères d'acceptation en 1.3 (une seule liste de référence).

Fonctionnel :
- [ ] Chaque ligne P1 ci-dessus testée manuellement (capture ou test ciblé) et cochée dans TODO.md.
- [ ] `cargo build --release` vert, CHANGELOG.md mis à jour, ADR si décision structurante, ATTEMPTS.md si échec.
