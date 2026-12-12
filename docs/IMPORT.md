# Import de l'ancienne config .NET

Source de référence inspectée : Palisades_config_20260923.json (224 Ko, 12 containers, 2 gadgets). Fichier généré par le .NET actuel ; champs PascalCase. Le module core/import_legacy lit ce format en lecture seule et produit le modèle Rust (snake_case). Ne jamais modifier le fichier source.

## Clés racine

| Clé .NET | Contenu | Destination Rust |
|---|---|---|
| AppVersion | version .NET qui a écrit le fichier | métadonnée import (log seulement) |
| Containers | liste des containers | core/container |
| Defaults | container template valeurs par défaut | valeurs par défaut du modèle Rust |
| Notes | notes/post-its | gadget postit (phase 3) |
| Plugins | map id -> bool activé | gadgets activés par défaut |
| Gadgets | instances de gadgets | gadgets (phase 3+) |
| Snapshots | snapshots de layout | phase 2 (snapshots) |

Plugins connus : com.palisades.plugin.clock, .sysmon, .postit, .nowplaying, .football, .radio.

## Container -> core/container::Container

Géométrie : X, Y, Width, Height ; ResolutionPositions (dict par profil écran/résolution — format exact à confirmer à l'implémentation phase 1, ne pas supposer) ; IsVisible, IsLocked, SortOrder.

Apparence : Name, ShowTitle, TitleFontFamily, TitleFontSize, TitleAlignment, HeaderColor, BodyColor, TitleColor, LabelsColor, GradientEndColor (nullable), GradientAngle, HeaderGradientEnabled, BodyGradientEnabled, CornerRadius, RoundedCorners, ShowBorder, Opacity, IdleOpacity, ActiveOpacity, BodyOpacity, ContainerThemeName, ShowCounter, TwoLineShortcuts, ViewMode, HeaderIconSize, ShortcutIconSize, ShowShortcutArrow, ShowResizeHandle, ShowRecycleBin, AnimationSpeedMs.

Couleurs .NET au format #AARRGGBB (ex. #FF202020, #F21E3A5F) : parser en (a,r,g,b) u8, convertir en couleur egui au rendu. Opacités legacy en 0..100 : convertir en 0.0..1.0.

Modes : AutoHide/AutoHideDelayMs/AutoHideOnEdge ; curtain : IsCurtainMode, CurtainHeaderMode, CurtainOpenWidth, CurtainOpenHeight, CurtainShortcutIconSize, CurtainDirection, IsCurtainPinned ; android folder : IsAndroidFolderContainer + tous champs Android* ; dossier portail : FolderPortalPath (nullable) ; filtre : FilterPattern, FilterEnabled, FilterType ; auto-sort : AutoSortCategories, booleans associés (phase 2) ; divers : OpenOnDoubleClick, IsExpanded, CollapsedHeight, FullHeight, UseShellContextMenu, OnlyShellContextMenu, SnapEnabled, TitleHoverEffect.

## Shortcuts -> core/container::Item

Champs par item : Name, TargetPath, Arguments, WorkingDirectory, IsUrl, UrlTarget, IconPath, IconIndex, ShortcutPath, SvgContent, Hotkey. Les items SVG (SvgContent) se rendent comme icônes custom si présents, sinon icône shell classique.

## Gadgets -> gadgets

Champs : Id, PluginId, GadgetType (valeurs vues : PostIt, Football), Title, X, Y, Width, Height, CustomData (données gadget-spécifiques : à conserver opaque tant que le gadget n'est pas implémenté), HideHeader, Opacity, Margins/Paddings, couleurs/bordures (BgColor, BgOpacity, BorderColor, CornerRadiusValue, TitleColor, TitleFontSize...), champs barre : IsLocked, DockToTaskbar, BarLeft, BarTop, BarShowResizeHandle, BarFullWidth, BarHideFullscreen.

## Discord (dans Defaults, hérité par containers)

Réglages présents dans le template legacy (DiscordPresenceEnabled, DiscordClientId, DiscordSourcePriority, options d'affichage, boutons, URLs). À importer tels quels dans la config Rust phase 4 ; le ClientId vu dans l'exemple est un identifiant public d'app Discord, pas un secret.

## Exclusions volontaires V1

- PasswordHash, EncryptedShortcuts, IsPasswordLocked, PrivateBoxAutoLockSeconds : fragments chiffrés/verrouillés. Ne pas importer en V1 (pas de déchiffrement côté Rust sans décision explicite). Les containers concernés s'importent déverrouillés avec leurs raccourcis non chiffrés, ou sont signalés à l'utilisateur.
- Toute clé inconnue : ignorer silencieusement (tolérance serde), ne jamais faire échouer l'import pour un champ surplus.

## Règles d'implémentation

- serde avec rename exact des clés PascalCase ; types nullable legacy en Option.
- Test d'import sur une copie de l'ancienne config avant tout merge phase 1.
- Après import réussi, écrire la nouvelle config Rust ; l'ancienne reste intacte.
