# Inventaire exhaustif des menus — Palisades .NET → Palisades Rust

Date : 2026-12-19.
Source .NET : `C:\Users\volka\Desktop\Palisades\Palisades.Application` (commit `88d3f78`, v2.0.4).
Source Rust : ce dépôt, `src/app.rs`, `src/app/menu.rs`, `src/app/dashboard.rs`, `src/window/tray.rs`.

But : recenser **toutes** les options de menus de l'ancienne application (.NET) et vérifier leur présence dans le port Rust. Les entrées absentes ont été intégrées côté Rust le 2026-12-19 (commit associé).

Pourquoi des menus manquaient : le port initial avait repris le menu contextuel container, le menu hamburger, le menu d'item dans un container et le menu tray, mais les menus propres à `DesktopOverlayWindow` (icône bureau, fond de bureau, multi-sélection, tracé), `WidgetSettingsMenu` / `PluginGadgetWrapper` (réglages widgets), `NowPlayingBarWindow`, `DynamicIslandControl` et les palettes Post-it n'avaient pas été portés (la matrice `docs/COVERAGE_DOTNET_RUST.md` les marquait `[ ]` ou `[~]`). Ce document sert de référence unique.

Légende : `[x]` présent et câblé ; `[~]` présent mais comportement différent/partiel ; `[ ]` absent (justifié).

---

## 1. Menu contextuel d'un container (clic droit sur une barre de titre)

Référence .NET : `Views/Controls/ContainerControl.xaml` L26-34 (et `Views/ContainerWindow.xaml` L107-113).
Rust : `src/app.rs` (bloc `ctxmenu`, `apply_container_menu`).

| Option .NET | Rust |
|---|---|
| Lock | [x] |
| Auto-Hide | [x] |
| Curtain Mode (cochable) | [x] |
| — séparateur — | [x] |
| Edit Properties | [x] |
| Duplicate | [x] |
| Delete Container | [x] |

---

## 2. Menu hamburger d'un container (bouton ☰)

Référence .NET : `Views/Controls/ContainerControl.xaml` L414-498 (standard) et L1174-1250 (Android, identique).
Rust : `src/app.rs` (bloc `hamburgermenu`).

- Créer un raccourci (`Create shortcut`)
- **Display / Affichage**
  - Filter ▸ All / Programs / Documents / Folders
  - Show counters (cochable)
  - View mode ▸ Icons / Details
  - Icon size ▸ Small (24) / Medium (36) / Large (48) / X-Large (64)
- **Options**
  - Auto-hide
  - Lock
  - SVG Button Mode
  - Rounded corners
  - Title bar highlight
  - Border
  - Animation speed ▸ Fast (200ms) / Normal (400ms) / Slow (600ms)
- **Actions**
  - Sort all
  - Refresh
  - Rename
- **Configuration**
  - Settings
  - Sort rules
  - Set as default
- — séparateur —
- Delete

Statut Rust : **[x]** toutes les entrées et sous-entrées sont présentes et branchées (`HamburgerAction`).

---

## 3. Menu contextuel d'un raccourci dans un container

Référence .NET : `Views/Controls/ContainerControl.xaml.cs` `ShowWindowsContextMenu` L2584-2802, et `ShowNativeShellContextMenu` L2804+.
Rust : `src/app.rs` (bloc `itemmenu`, `apply_item_menu`).

| Option .NET | Condition .NET | Rust |
|---|---|---|
| Edit SVG Button... | container mode bouton SVG | [x] |
| — séparateur — | idem | [x] |
| Open | cible non vide | [x] |
| Open file location | fichier `.lnk` | [x] (`.lnk`/`.url`) |
| Run as administrator | fichier existant | [x] (fichier existant ou `.exe`) |
| — séparateur — | cible non vide | [x] |
| Copy path | cible non vide | [x] |
| Copy | cible non vide (presse-papiers fichiers `CF_HDROP`) | [x] (interne + `CF_HDROP`) |
| Delete | toujours ; SVG = retire le raccourci ; sinon dialogue « container ou bureau ? » | [~] retire du container avec Ctrl+Z, ne supprime pas le fichier (le dialogue .NET n'est pas repris) |
| — séparateur — | cible non vide | [x] |
| Properties | cible non vide (le .NET ouvre Explorer `/select` ; Rust ouvre la vraie boîte Propriétés Windows) | [x] |
| Menu shell natif Windows | option par container `UseShellContextMenu` | [x] (`use_shell_context_menu`, worker COM, interception Suppr → dialogue) |

---

## 4. Menu contextuel d'une icône du bureau (overlay)

Référence .NET : `Views/DesktopOverlayWindow.xaml.cs` `ShowOverlayIconContextMenu` L710-807, `HandleRightButtonDown` L1861-1931, `ShowMultiSelectMenu` L5683-5769.
Rust : `src/app.rs` (bloc `desktop_icon_menu`, `apply_desktop_icon_menu`, `create_container_with_paths`).

### 4.1 Sélection simple

| Option .NET | Rust |
|---|---|
| Open | [x] Ouvrir (Entrée) |
| Rename (inline) | [x] Renommer (F2) |
| Run as administrator (si fichier existant) | [x] |
| Copy (CF_HDROP) | [x] Copier (Ctrl+C) |
| Cut (CF_HDROP + Preferred DropEffect) | [x] Couper (Ctrl+X) |
| Paste (actif si presse-papiers contient des fichiers ; colle sur le bureau) | [x] Coller (Ctrl+V) — colle dans le dossier ciblé, sinon sur le bureau |
| — séparateur — | [x] |
| Delete | [x] Supprimer vers la corbeille (Suppr) |
| More shell options... | [x] Afficher plus d'options (menu natif Explorer) |
| *Compléments Rust* | Ouvrir l'emplacement du fichier, Ouvrir avec ▸, Copier le chemin / le nom / le nom sans extension, Propriétés (Alt+Entrée) |

### 4.2 Sélection multiple (clic droit sur une icône avec N > 1 sélectionnées)

Référence .NET : `single` désactive Open/Rename/admin/More ; `ShowMultiSelectMenu` (fin de sélection rectangle) ajoute Open all (N) et Create container with selection.
Rust :

- Ouvrir tout (N) [x]
- Créer un conteneur avec la sélection [x] (conteneur 320×220 au curseur, raccourcis déplacés dedans)
- — séparateur —
- Couper / Copier / Coller (désactivé si presse-papiers vide) [x]
- — séparateur —
- Supprimer [x]

Différence : le menu multi-sélection .NET apparaissait automatiquement après un lasso rectangle ; en Rust il s'ouvre par clic droit sur la sélection (le lasso sélectionne sans ouvrir de menu).

---

## 5. Menu contextuel du bureau (clic droit sur une zone vide)

Référence .NET : `Views/DesktopOverlayWindow.xaml.cs` `ShowDesktopContextMenu` L3082-3127 et `ShowDesktopShellMenu` L3129-3175.

| Option .NET | Rust |
|---|---|
| Display settings (`ms-settings:display`) | [x] Paramètres d'affichage (ajouté au menu de création) |
| Personalize (`ms-settings:personalization`) | [x] Personnaliser |
| — séparateur — | [x] |
| Desktop menu. (menu shell natif du bureau, entrées Display/Personalize injectées) | [x] Menu du bureau (menu shell natif `background=true` ; les entrées Display/Personalize ne sont pas réinjectées dans le menu natif car elles sont déjà dans notre menu) |

Note : le menu de création (Palisades, conteneurs, widgets, voir §6) est conservé dans le même menu (demandé côté Rust), au-dessus des entrées bureau du .NET. Le .NET n'auto-ouvre pas le renommage après création d'un fichier via « Nouveau » du menu natif ; Rust rescanne les icônes du bureau (nouvelle icône placée sur la grille).

---

## 6. Menu de création par tracé rectangle (draw-to-create)

Référence .NET : `DesktopOverlayWindow.xaml.cs` `ShowDrawToCreateMenu` L5519-5681.
Rust : `src/app.rs` (bloc `draw_create_menu`, `create_from_rect`).

| Option .NET | Rust |
|---|---|
| Palisades | [x] (ouvre le dashboard) |
| — séparateur — | [x] |
| Standard Container | [x] |
| SVG Button Container | [x] |
| Folder Portal | [x] |
| Android Folder | [x] |
| Widget ▸ (deuxième écran avec « ← Back » + liste des gadgets des plugins activés) | [x] sous-menu Widgets : Clock Gadget, System Monitor, Post-it Note, Now Playing, Radio, Football |

---

## 7. Menu tray

Référence .NET : `Services/TrayService.cs` `UpdateMenuText`.
Rust : `src/window/tray.rs`.

| Option .NET | Rust |
|---|---|
| Open Palisades | [x] |
| Suspend Palisades (coché) | [x] |
| — séparateur — | [x] |
| Disable Discord presence (coché) | [x] |
| — séparateur — | [x] |
| New Container | [x] |
| Show / Hide All | [x] |
| — séparateur — | [x] |
| Toggle Desktop Icons | [x] |
| — séparateur — | [x] |
| Install Desktop Context Menu... | [x] |
| — séparateur — | [x] |
| Restart | [x] |
| — séparateur — | [x] |
| Exit | [x] |

Différence : .NET ouvre le dashboard au double-clic gauche tray ; Rust le toggle au clic gauche simple (comportement existant).

---

## 8. Menu contextuel d'un widget (gadget) sur le bureau

Référence .NET : `Views/Controls/PluginGadgetWrapper.xaml.cs` `CreateContextMenu` L409-497 + `Views/Controls/WidgetSettingsMenu.cs` L15-90.
Rust : `src/app.rs` (`widget_settings_entries`, `radio_settings_entries`, `np_media_settings_entries`, `sysmon_settings_entries`, `apply_widget_menu`, `apply_np_global_menu`).

### 8.1 Tronc commun

- Rename Widget [x]
- Show Header Bar (coché) [x]
- Lock Widget / Unlock Widget [x]
- Pin to taskbar (coché, Now Playing uniquement) [x]
- — séparateur — (ajouté par les réglages spécifiques)
- Edit Properties... [x] (ouvre le dashboard sur le widget)
- — séparateur — [x]
- Delete Widget [x]

### 8.2 Réglages par type

| Type | Options .NET | Rust |
|---|---|---|
| **Clock** | Clock Settings... ▸ Show Seconds ; 24-Hour Format ; Clock Color ▸ Ice Blue / White / Matrix Green / Amber Orange / Cyber Red ; Font Size ▸ Small (24pt) / Medium (36pt) / Large (48pt) / Huge (64pt) | [x] |
| **System Monitor** | System Monitor Settings... ▸ Show CPU Utilization ; Show Memory Utilization ; Refresh Rate ▸ Fast (0.5s) / Normal (1.0s) / Medium (1.5s) / Slow (2.0s) / Very Slow (5.0s) | [x] (`interval` dans `custom`, timer `sysmon.update()` calé dessus) |
| **Now Playing** | Media Source ▸ Automatic (active app) + sessions SMTC ; Media Settings... ▸ Design ▸ Classic / Compact / Fluent / Taskbar / Taskbar Slim ; Show Seek Bar ; Show Controls ; Show App Label ; Show Album Cover ; Dark mode ; Accent color ▸ 12 couleurs ; Buttons color ▸ Default + 12 couleurs ; Text color ▸ Default + 12 couleurs | [x] (champs `settings.nowplaying_*`, `NpOptions`, 5 layouts) |
| **Radio** | Radio Settings... ▸ Show in Now Playing ; Show on Discord ; Artwork ▸ Station logo / iTunes cover ; Accent color ▸ 12 couleurs | [x] (champs `settings.radio_*` persistés ; accent/artwork non encore rendus dans le widget, voir §12) |
| **Football** | Refresh now ; Favorites. | [x] |
| **ContainerPortal** | Portal Settings... ▸ Display ▸ Grid / Compact / List / Details ; Show labels ; Icon size ▸ 24 / 32 / 40 / 48 / 64 ; Columns ▸ Auto / 2 / 3 / 4 / 5 / 6 ; Spacing ▸ 4 / 6 / 8 / 12 / 16 ; Background opacity ▸ 0 / 25 / 50 / 75 / 100 % | [ ] Rust n'a pas de gadget `ContainerPortal` (le portail est un type de container `folder_portal_path`, pas un widget paramétrable) |
| **Post-It** | (Dans le .NET : deux boutons d'en-tête ouvrant Note Color ▸ Yellow / Pink / Green / Blue / Purple / Dark / Dark Blue / Dark Purple / Dark Green Notes et Text Color ▸ Black / Red / Blue / Green / White Text) | [x] repris dans le menu contextuel du widget : sous-menus Note Color (9) et Text Color (5) qui écrivent `custom.bg_color` / `custom.text_color` |

---

## 9. Menu contextuel de la barre Now Playing (épinglée taskbar)

Référence .NET : `Views/NowPlayingBarWindow.xaml.cs` `Frame_PreviewMouseRightButtonUp` L603-740.
Rust : `src/app.rs` (`np_bar_menu_entries`, `apply_np_global_menu`) + `src/app/dashboard.rs` (`draw_nowplaying_bar` détecte le clic droit, le menu est dessiné dans l'overlay plein écran pour ne pas être tronqué par la petite fenêtre).

| Option .NET | Rust |
|---|---|
| Design ▸ Classic / Compact / Fluent / Taskbar / Taskbar Slim | [x] |
| Media Source ▸ Automatic (active app) + sessions | [x] |
| — séparateur — | [x] |
| Show Album Cover (coché) | [x] |
| Dark mode (coché) | [x] |
| Show Seek Bar (coché) | [x] |
| Show Controls (coché) | [x] |
| Show App Label (coché) | [x] |
| Accent color ▸ 12 couleurs | [x] |
| Buttons color ▸ Default + 12 couleurs | [x] |
| Text color ▸ Default + 12 couleurs | [x] |
| — séparateur — | [x] |
| Show resize handle (coché) | [x] (poignée dessinée à droite) |
| Full width (coché) | [x] (viewport plein largeur) |
| Hide in fullscreen (coché) | [x] (conditionne le masquage plein écran) |
| Unpin from taskbar | [x] |
| Edit Properties... | [x] (dashboard sur le widget Now Playing) |

---

## 10. Menus de la Dynamic Island

Référence .NET : `Views/Controls/DynamicIslandControl.xaml.cs` `OnPreviewMouseRightButtonUp` L597-650 ; `Views/DynamicIslandBarWindow.cs` `OnRightClick` L213-240.
Rust : `src/app.rs` (`island_widget_menu_entries`, `apply_island_menu`) + `src/app/dashboard.rs` (`draw_island` détecte le clic droit ; menu dessiné dans l'overlay).

### 10.1 Pilule repliée (clic droit)

| Option .NET | Rust |
|---|---|
| Edit Properties... | [x] (dashboard > Dynamic Island) |
| — séparateur — | [x] |
| Pin to taskbar (coché) | [x] (persisté `settings.island_pin_taskbar`) |
| Expand upwards (coché) | [x] (inverse placement Top ↔ Bottom de l'île) |
| Expand on hover (coché) | [x] (autorise/désactive l'ouverture au survol) |

### 10.2 Widget déployé (clic droit dans le panneau étendu)

| Option .NET | Rust |
|---|---|
| Réglages du widget courant (mêmes sous-menus que §8.2 : Clock, Sysmon, NowPlaying, Radio, Football, PostIt, Portal) | [x] sauf Portal : Clock/Sysmon lisent le premier gadget du même type, NowPlaying/Radio/Football utilisent les réglages globaux |
| — séparateur — | [x] |
| Remove from island | [x] (retire de `island_widgets`) |
| Edit Properties... | [x] (dashboard > Dynamic Island) |

### 10.3 Barre d'île épinglée

| Option .NET | Rust |
|---|---|
| Unpin Dynamic Island | [ ] Rust n'a pas de fenêtre « barre d'île épinglée » séparée : l'île est un viewport toujours-au-dessus. L'option `island_pin_taskbar` est stockée mais ne crée pas de barre dédiée. |

---

## 11. Autres menus / boutons contextuels .NET

| Menu .NET | Référence | Rust |
|---|---|---|
| Clic droit sur une icône d'un dossier Android | `DesktopOverlayWindow.xaml.cs` `AndroidIcon_MouseRightButtonUp` L4871-4892 → menu shell natif Windows | [ ] le dossier Android Rust n'a pas de menu natif par icône (pas de rendu Android complet sur overlay) |
| Post-it : Note Color / Text Color (9 + 5) | `Plugins/PostItGadgetPlugin.cs` L274-363 | [x] repris dans le menu contextuel du widget (§8.2) |
| Dialogue d'édition bouton SVG | `Views/SvgButtonEditWindow` (`Edit SVG Button...`) | [x] ouvre le dashboard sur l'éditeur SVG (pas de fenêtre modale séparée) |
| Menu tray natif Windows (clic droit sur fond de bureau « Create Palisades Container ») | `App.xaml.cs` / registre `DesktopBackground\Shell\Palisades` | [x] entrée registre installée par le tray ; ouvre un container via `--create-container` |

---

## 12. Écarts de comportement restants (options présentes mais effet partiel)

- Radio : `radio_accent_color` et `radio_artwork_source` sont persistés mais le widget Radio Rust n'affiche pas encore la pochette et garde sa palette fixe.
- `nowplaying_dark_mode` bascule entre les couleurs configurées et un fond sombre dédié ; les couleurs Buttons/Text pilotent le texte des boutons/le texte selon le layout.
- Dynamic Island : `island_pin_taskbar` n'a pas de barre épinglée séparée (l'île reste toujours-au-dessus, `always_on_top`).
- ContainerPortal : absent en tant que gadget Rust (seulement container Folder Portal).
- Android Folder : pas de menu shell par icône au clic droit.
- Rename Widget (menu contextuel) ouvre le dashboard au lieu d'un renommage inline dans la barre de titre.
