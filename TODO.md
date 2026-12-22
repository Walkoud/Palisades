# TODO — roadmap par phases

Source de vérité de l'avancement. Cocher au fur et à mesure. Une phase est finie quand sa définition de "fait" est vérifiée (build + test manuel), pas avant.

## Suivi par parties — cocher une case à chaque partie livrée

Ce chantier transverse (demandé par l'utilisateur) est prioritaire sur les cases restantes des phases 3-6 ; les phases restent la vue macro, cette section est le journal fin de livraison. Une partie = un incrément codé ou documenté livré (codé + check/tests verts ; la validation runtime ou le link release bloqué est suivie dans la partie dédiée). Cocher ici dès qu'elle est faite, en plus de la case de phase quand elle existe, et l'indiquer dans la réponse (`- [x] Partie N — ...`).

### Fait
- [x] Partie 102 - Correctifs 0.3.18 : macros (relachement AltGr generic VK_MENU/VK_CONTROL apparié par famille de modificateurs, touches fantomes nettoyees au debut/fin de capture et via GetAsyncKeyState quand un keyup est perdu, tests AltGr generique + F8/Space seuls) ; rendu Ambient sans bandes ni anneaux (vgrad en mesh lisse, soft_ellipse/radial blobs en mesh degrade, aurore 64 segments) ; nouvelle scene Rain 2 hyper realiste (ciel d'orage, bancs de nuages volumiques multicouches sombres/eclaires, rideaux de pluie, 4 plans de gouttes, eclaboussures, sol mouille et reflets) ; option « Transparent background (keep wallpaper) » pour laisser le fond d'ecran Windows visible sous la pluie/les scenes en cible Overlay ; Animation FPS debloquee jusqu'a 240 (slider 10..240, repaint en microsecondes sans plafond 60) - 142 tests verts (+ 2 tests reels ignores), release 0.3.18
- [x] Partie 101 - Correctifs 0.3.17 : touches ponctuation/symboles des macros selon la disposition clavier active (AZERTY/QWERTY via `VkKeyScanW` : `:` `!` `;` et symboles Shifts enregistres et declenches, jetons VK inconnus conserves, champ Trigger accepte ces caracteres, fallback egui etendu a Colon/Exclamation/Question/Asterisk) ; lancement des macros URL fiabilise (`rundll32 url.dll,FileProtocolHandler` en processus separe, fallback ShellExecuteW) ; aurore refaite en rubans fluides (mesh degrade, ourlet lumineux, plusieurs rideaux 1..5, plus de colonnes "brosse a cheveux") ; nouvelles options de scene : couleur secondaire, afficher/masquer nuages, afficher/masquer etoiles, nombre de rubans d'aurore, cadence d'animation reglable (10..60 FPS, defaut 30) et rendu allege ; macros/raccourcis globaux traites meme quand le mode Performance suspend Palisades pour une app plein ecran au premier plan (reveil via la fenetre hote, reprise du controle plein ecran toutes les 2 s) - 140 tests verts (+ 2 tests reels ignores), release 0.3.17
- [x] Partie 100 - Correctifs 0.3.16 : capture macro fiabilisee (hook : identite physique scan+etendu pour apparier down/up malgre les VK generiques, Echap annule au keydown, aucune I/O dans le callback du hook ; capture egui de secours dans le dashboard quand le hook ne recoit rien, champ Trigger masque pendant la capture pour ne plus taper dedans, tests headless Ctrl+K/F9/Echap + tests reels F24) ; Ambient Scene : interrupteur de la page et menu clic droit coupent uniquement la scene (`ambient_scene_enabled`) sans desactiver le plugin (page toujours accessible, Plugins Manager reste seul a couper le plugin) ; rendu des 7 scenes modernise (aurore rideaux multicouches/ourlet lumineux/etoiles, pluie/orage avec nuages, eclairs ramifies et reflets, brouillard volumique, neige 3 profondeurs, voie lactee/etoiles filantes, braises avec traînees) ; multi-ecrans (Partie 99) : overlay etendu sur le bureau virtuel complet, containers/gadgets/icones deplaces sur tous les ecrans, aimant sur les bords de chaque moniteur, Island/Now Playing restant sur le moniteur principal, positions par signature multi-ecrans et rebase si l'origine virtuelle change - 139 tests verts (+ 2 tests reels ignores), release 0.3.16
- [x] Partie 99 - Multi-ecrans : bureau virtuel = union des moniteurs (`dwm::monitors_with_primary`/`virtual_desktop`), overlay couvrant tous les ecrans (creation + profils + restauration), coordonnees locales au bureau virtuel, Island/barre Now Playing/radio/football ancrees au moniteur principal, snap entre ecrans adjacents (`snap_position_monitors`), `desk_origin` persiste pour rebaser containers/gadgets/icones quand l'origine change
- [x] Partie 98 - Correctifs 0.3.15 : touches fantômes du hook clavier (état des touches par jeton canonique + suivi des touches de la capture indépendant, keyup générique/spécifique Ctrl/Alt/Shift, capture qui ne se bloque plus) ; SMTC Windows : timeout 1,5 s + retry toutes les 2 s si `RequestAsync` reste bloqué (service média Windows figé), mise à jour de la position pendant la lecture et vidage quand plus aucune session ; fermer le plein écran Ambient ne désactive plus le plugin (bouton « Show fullscreen now », page toujours accessible) ; entrées de plugins masquées dans le menu clic droit du bureau quand le plugin est désactivé (Ambient Scene, Ambient Settings, widgets/gadgets, barre Now Playing) - 134 tests verts, release 0.3.15 buildée et relancée
- [x] Partie 97 - Onglets de plugins masqués quand le plugin est désactivé (Dynamic Island, Macros, Ambient + recherche filtrée + redirection) ; triggers clavier complets par hook global `WH_KEYBOARD_LL` (combinaisons arbitraires, deux touches sans modificateur, AltGr, Win, jusqu'au relâchement complet, touche seule, Échap annule) ; macro commande avec choix shell CMD/PowerShell ; Themes Manager « Apply to Checked Containers » fiabilisé (retour visuel, repaint overlay, conteneurs curtain exclus de la liste et de l'application) ; nouveau plugin Ambient Scene (7 scènes procédurales pluie/orage/brouillard/aurore/neige/étoiles/braises, fond, intensité/vitesse/vent/teinte/vignette, zone d'effet, textes libres police/couleur/taille/ombre, carte Now Playing avec contrôles et seek, cible overlay ou fenêtre plein écran avec choix du moniteur, Échap/X pour fermer, menu clic droit du bureau) ; refonte visuelle Now Playing 2026 (barre des tâches verre + halo + contrôles vectoriels + seek cliquable, widgets overlay verre + pochettes stylisées + progression lumineuse) - 132 tests verts, release 0.3.14 buildée et relancée
- [x] Partie 96 - Barre des tâches : overlay 1 px plus court que l'écran (Shell ne le prend plus pour un plein écran et garde la taskbar `WS_EX_TOPMOST`) + overlay renvoyé en `HWND_BOTTOM` après le focus clavier et à chaque tick, même quand le Dashboard Palisades a le focus -> clic sur un icône de la taskbar au 1er coup - 125 tests verts, release 0.3.13 buildée et relancée, validé en runtime
- [x] Partie 95 - Plugin Macro (page Macros : enregistrement clavier, actions application/raccourci/fichier/dossier/URL/commande + admin, désactivé par défaut) ; Dynamic Island en plugin désactivé par défaut ; île masquée en plein écran sans fermer Palisades ; clic gauche hors menu de création = nouveau tracé direct sans clic mort - 125 tests verts, release 0.3.13 buildée et relancée
- [x] Partie 94 - Traductions FR/EN réelles de l'interface (dictionnaires .NET + compléments Rust, bascule immédiate) ; Ctrl+C/X/V sur l'overlay (sélection multiple, presse-papiers fichiers Windows, collage dans les conteneurs, icônes bureau) ; drag/drop et collage de fichiers dans un conteneur curtain (géométrie réelle ouverte/fermée) - 123 tests verts, release 0.3.12 buildée et relancée
- [x] Partie 93 - Search all : scroll direct jusqu'à la carte puis raffinement sur le libellé exact (les widgets hors viewport ne sont pas peints par egui 0.38, donc l'ancien ciblage par texte échouait avant scroll) + README anglais façon dépôt .NET (badges, hero, features, médias) - 121 tests verts, release 0.3.11 buildée et relancée
- [x] Partie 92 - Search all (sidebar) : clic sur un résultat = navigation + scroll et surbrillance animée du réglage exact comme la recherche de page ; Themes Manager : aperçu des thèmes XAML avec dégradé (couleur de fin, angle, flags en-tête/corps lus et écrits dans le XAML, appliqués par le thème) ; Discord Rich Presence : bouton GitHub (https://github.com/Walkoud/Palisades) par défaut + migration unique des configs sans bouton - 120 tests verts, release 0.3.10 buildée et relancée
- [x] Partie 91 - Themes Manager : aperçu identique à celui de Defaults (`paint_default_preview`), choix d'un thème (presets + XAML) dans Defaults pour le défaut du type sélectionné, application d'un thème aux conteneurs cochés (Check all / Uncheck all / compteur) ; sélection d'un thème XAML sans appliquer automatiquement à tous - 117 tests verts, release 0.3.9 buildée et relancée
- [x] Partie 90 - Snapshots : correctif de l'aperçu agrandi qui se fermait instantanément à l'ouverture (le clic d'ouverture était relu comme clic de fermeture dans la même frame ; garde `snap_preview_guard` pour ignorer cette frame) - 117 tests verts, release 0.3.8 buildée et relancée
- [x] Partie 89 - Defaults : sélecteur du type de conteneur ciblé (Standard Container, Android Folder, SVG Button Container, Folder Portal), aperçu schématique en direct du défaut sélectionné (couleurs, coins, en-tête, icônes, tuile Android), reprise des réglages d'un conteneur existant via « Use as default », défauts par type (`type_defaults`) utilisés à la création, Reset to Defaults, Save Defaults et Set as default - 117 tests verts, release 0.3.8 buildée et relancée
- [x] Partie 88 - Discord : suppression de « Palisades » dans la ligne de statut via `status_display_type = 2` (Details) et `details` = « Titre • Artiste », infobulles sans Palisades, pause/privé/idle sans Palisades - 117 tests verts
- [x] Partie 87 - View mode : nouveau mode « Details + Date » (icône, nom, date de modification ; cache de dates, « Link » pour les URLs) dans les conteneurs classiques et le panneau Android ; Discord Rich Presence : en-tête `Listening to {titre}` / `Watching {titre}` via `name`, `details` = titre, `state` = artiste (pause/privé/idle/clear), cover dynamique iTunes/Piped en worker, timer sur la position, boutons http(s), reconnexion auto, réglage Show cover art - 117 tests verts
- [x] Partie 86 - Menu hamburger ancré à sa position d'ouverture (ne descend plus quand le conteneur/curtain se ferme), curtain maintenu ouvert pendant le menu ; Discord Rich Presence : type `Listening` (musique) ou `Watching` (vidéos/navigateur) selon l'app (l'ancien .NET utilisait toujours `Listening`) - 114 tests verts
- [x] Partie 85 - Correctif menus imbriqués : les sous-menus (hamburger > Display > Filter, etc.) restent ouverts quand le curseur quitte le menu de base ; le conteneur/dossier Android auto-hide reste déployé tant que son menu est ouvert ; clic dans un sous-menu Android sans fermer le panneau - 111 tests verts
- [x] Partie 84 - Correctif clavier : suppression du hook clavier global `WH_KEYBOARD_LL` (Win+D) qui laissait W/D bloqués ; Win+D natif, overlay toujours protégé par le WndProc no-minimize - 109 tests verts
- [x] Partie 83 - Drag and drop : dossier/raccourci déposé dans un dossier (dossier du bureau, Folder Portal, Android Folder, autre conteneur) ou dans la Corbeille, déplacement réel des fichiers et création de raccourcis ; Football : plus d'abonnement automatique aux ligues par défaut lors de l'import .NET (seuls Teams ligue/équipe font favori) + migration unique des configs existantes ; Containers : copie des réglages d'un autre conteneur sans ses raccourcis depuis Edit Properties - 109 tests verts
- [x] Partie 82 - App Settings : carte Performance au-dessus d'Updates ; Football : défauts .NET pour les nouveaux utilisateurs sans favoris (DateFormat daynumeric) ; Snapshots : capture PNG du bureau (GDI BitBlt) affichée en miniature/aperçu agrandi et nettoyée avec le snapshot (+ import ScreenshotPath .NET) ; Export config au format .NET PascalCase avec `RustConfig` pour l'aller-retour et import des exports .NET/ancien Rust/nouveau - 105 tests verts
- [x] Partie 80 - App Settings : bas de page façon capture .NET (carte Palisades logo + Version v0.3.0 · Walkoud, boutons ronds GitHub et Buy Me a Coffee, section Contributors avec avatars Walkoud/Xstoudi) + mise à jour auto (vérif démarrage + toutes les 6 h, téléchargement silencieux de l'installeur, bouton Check for updates, bouton Restart & update) + suppression des releases Rust existantes - 101 tests verts
- [x] Partie 81 - Lancement sans fenêtre console : binaire en sous-système Windows GUI en release (double-clic, raccourci, autostart), version 0.2.1 publiée - 97 tests verts
- [x] Partie 79 - Installeur Windows Inno Setup (Palisades_setup.exe par utilisateur, raccourci menu Démarrer + bureau optionnel, désinstalleur) + migration automatique de l'ancien Palisades .NET (désinstallation silencieuse, autostart réécrit vers Rust, import containers/gadgets/snapshots/defaults/notes/plugins depuis %LOCALAPPDATA%\Palisades + îlot) + version 0.2.0 publiée avec l'installeur - 97 tests verts, install/désinstall isolés vérifiés
- [x] Partie 78 - Radio : design refait (icônes vectorielles, carte now playing, égaliseur animé, statut coloré, puces favoris actives/défilantes, volume avec infobulle, fenêtre Find stations avec focus auto/Échap/station en cours) + auto-relance du flux (fin de flux, échec, gel 15 s ; backoff 1,5→12 s ; pause respectée) et suppression du timeout global ureq qui coupait le son après 15 s - 96 tests verts
- [x] Partie 77 - Dynamic Island : vrais widgets Radio/Football/Clock/System Monitor/Post-it (mêmes vues et options que les gadgets du bureau), portails conteneurs/dossiers avec lecture du dossier + filtres + scroll, options par widget sans gadget bureau (Settings.island_widget_custom + éditeur dashboard, sections Now Playing/Radio), import unique des réglages .NET dynamic_island.json + gadget_type_defaults.json, fenêtres Radio Search / Football Follow Teams en viewports dédiés - 90 tests verts
- [x] Partie 76 - Dynamic Island : transition fade + slide latéral 24 px au changement de widget (comme .NET) et sélecteur de têtes de widgets qui passe à la ligne (tous visibles même quand il y en a beaucoup) - 88 tests verts
- [x] Partie 75 - Dynamic Island : molette réparée (seuil 1 cran = 1.0 au lieu de > 1.0) et menu clic droit dans une popup always-on-top au-dessus de l'îlot - 88 tests verts
- [x] Partie 74 - Dynamic Island : suppression de tout le verre/acrylique/blur/thèmes verre, Bottom* entièrement inversé (grip, host, contrôles, header, sélecteur en bas), molette réveillée par message du hook global - 88 tests verts
- [x] Partie 73 - Dynamic Island : placement Bottom* déplié vers le haut (pastille et widgets en bas), molette globale (hook WM_MOUSEWHEEL) pour changer de widget sans focus, vrai rendu Liquid Glass / Acrylic : port CPU du shader Wacisland sur capture GDI du bureau derrière la fenêtre (WDA_EXCLUDEFROMCAPTURE) - 92 tests verts
- [x] Partie 72 - Dynamic Island AMOLED redevenu opaque : matériau îlot par défaut Solid + migration unique de la config (l'option Material reste dispo) - 89 tests verts
- [x] Partie 71 - Verre/thèmes ajoutés mais opt-in : matériau global par défaut Solid, les thèmes verre n'appliquent que les couleurs, le matériau se choisit séparément (global, conteneur, Android Folder) - 89 tests verts
- [x] Partie 70 - Verre, blur et thèmes pour tout (y compris Android Folder : combos Theme + Material dédiés dans Android Folder Appearance, tuile et panneau en verre, backdrop Blur → verre) : matériau global Solid/Acrylic/Liquid Glass appliqué aux conteneurs (override par conteneur), dossiers et panneaux Android, gadgets, barre Now Playing, dashboard, cartes et menus ; flou OS acrylique sur les fenêtres Îlot / Now Playing / Dashboard ; 5 nouveaux thèmes verre (Liquid Glass, Acrylic, Aurora Glass, Neon Glass, Frosted Blur) qui appliquent aussi le matériau, sélecteur Theme + Material dans chaque conteneur et réglages verre globaux dans Global Theme - 89 tests verts
- [x] Partie 69 - Dynamic Island parité .NET complète (thèmes, placement 7, Length/Max width, Roundness 8..32, Opacity, Expand upwards, Pin in front of taskbar + masquage plein écran, Hover open/close, Expand/Fade, liste widgets avec Edit/▲/▼/✕/Height/Add, portails conteneurs Grid/Compact/List/Details + labels/icônes/colonnes/spacing/opacité, menu clic droit Unpin/Portal settings, drag libre) + verre inspiré Wacisland : matériaux Solid/Acrylic/Liquid Glass (flou OS acrylique, reflets spéculaires, réfraction/biseau, dispersion cyan/magenta, brillance au survol) et animation ressort (stiffness/bounce) - 88 tests verts
- [x] Partie 68 - Recherche de page Containers : les cartes conditionnelles (Android Folder Settings/Appearance, Configure SVG Buttons) ne sont incluses que si le conteneur sélectionné est du bon type ; « idle » sur un conteneur classique n'affiche plus Android - 85 tests verts
- [x] Partie 67 - Dashboard Containers : combo « Editing container » fixe en haut de la page (toujours visible en défilant), pour voir et changer le conteneur édité sans remonter - 85 tests verts
- [x] Partie 66 - Dashboard Containers : nom du conteneur sélectionné affiché dans Behavior et Android Folder Settings + champ Exact delay (ms) pour saisir le délai précis ; test headless du délai 3000 ms respecté après sortie de la souris (0 = immédiat) - 85 tests verts
- [x] Partie 65 - Conteneurs classiques Auto-close : restent ouverts tant que la souris est dessus (plus de fermeture par inactivité pendant le survol, corrige « Médias ») ; repli après le délai quand la souris sort (0 = immédiat) - 85 tests verts
- [x] Partie 64 - Recherche dashboard : navigation 1/5 par réglage (et non par carte), scroll et surbrillance animée du libellé exact du réglage (+ sélection auto du conteneur Android/SVG si la carte est conditionnelle) ; idle close à 0 = fermeture immédiate (plus de repli sur 1000 ms) pour conteneurs classiques et Android Folder - 85 tests verts
- [x] Partie 63 - Resize des conteneurs classiques par bords de 6 px (gauche/droite/haut/bas + coin) avec surbrillance au survol et taille continue ; idle time close des conteneurs classiques (Auto-close when idle + Idle close delay, même logique d'activité que l'Android Folder) ; recherche de page du dashboard : bouton Strict (chaque mot dans le titre/label) qui masque toutes les cartes sans rapport (y compris Snapshots/Themes/Plugins) + navigation ◀ ▶ 1/5, 2/5... avec scroll et surbrillance animée de la carte - 85 tests verts
- [x] Partie 62 - Resize des conteneurs classiques réparé (taille accumulée depuis le début du drag avant l'aimant grille, poignée masquée n'empêche plus le resize) ; corbeille Windows affichable sur l'overlay (Settings > Desk Settings / Defaults, icône virtuelle non supprimable) ; « Duplicate without shortcuts » dans les menus contextuels et le dashboard ; contrôle des boutons du header par conteneur (hamburger, loupe, chevron) pour conteneurs classiques et Android Folder ; suppression du contour bleu de sélection des conteneurs sur l'overlay - 84 tests verts
- [x] Partie 61 - Post-it : A+/A- toujours visibles sur note étroite + redimensionnement de la sélection conservé quand le clic sur la barre fait perdre le focus au texte ; Android Folder : mode d'affichage « Details » ligne par ligne (menu hamburger, réglage dashboard View mode), menu hamburger + loupe/recherche inline dans le panneau ouvert, auto-fermeture après inactivité (Auto-close panel when idle + délai) ; Suppr supprime partout (sélection multi de raccourcis classiques/Android, conteneur sélectionné sur l'overlay, icônes bureau même si un ancien raccourci était sélectionné, fichiers/dossiers portail) ; drag dans le panneau Android ne dessine plus le rectangle du bureau ; dashboard : recherche de la page courante déplacée en haut de la page et filtrage des cartes/sections sans rapport (la recherche globale reste dans le menu Palisades) - 80 tests verts
- [x] Partie 60 - Post-it : correction multi-notes (le 2e Post-it n'écrase plus le menu ouvert du 1er) + toggle idempotent par frame ; Folder Portal actif aussi sur Android Folder (panneau + tuile, chemin prioritaire sur les raccourcis stockés) ; Football : gaps négatifs (parsing -64..64 / -32..32 / -40..40, sliders -max..max, hauteurs/positions bornées) ; conteneurs classiques : « Shortcut names max lines » 1/2/3 ; dashboard : barre de recherche (All / This page) avec navigation + scroll vers la carte ; sélection rectangle + drag multi-raccourcis dans les conteneurs classiques ET le panneau Android Folder (dépôt sur un autre conteneur ou sur le bureau, création de raccourci .lnk/.url si besoin) - 74 tests verts
- [x] Partie 59 - Post-it : popup couleurs A/☰ dans une Area Tooltip (ne se ferme plus directement, clic couleur/outside press/Échap) ; Android Folder nouveau = tuile 96×96 centrée sur le clic + normalisation des anciens dossiers trop grands ; Football : couleurs Finished (passé) et Live dans la liste des couleurs, couleur passée appliquée aux équipes dark, 6 réglages d'espacements (RowGap, CardGap, LineGap, VsGap, TeamGap, DateGap) ; bouton actualiser : repaint immédiat + rotation minimale 700 ms - 67 tests verts
- [x] Partie 58 - Réglages : single-click par cible (overlay et/ou containers, y compris le panneau Android Folder) ; lignes max 1/2/3 des noms de raccourcis Android (au lieu du titre) ; taille des logos Football (0 = auto, classic/dark) ; fusion des scoreboards mensuels web.api ESPN (matchs finis 48 h et futurs visibles) ; spinner continu du bouton actualiser Football ; listes de réglages Football alignées .NET - 65 tests verts
- [x] Partie 57 - Lot de 11 correctifs : icônes bureau stables malgré les containers ; pause auto plein écran (Settings > Performance, watcher 2 s) ; ouverture 1 clic des icônes bureau (Settings > Desk Settings) ; bouton New + peint sur mesure + Android Folder 96×96 ; snapshots en taille logique + aperçu schématique Android/curtains/dégradés ; Football entièrement personnalisable (format noms, couleurs et tailles des textes) ; titre Android 1/2/3 lignes avec ellipsis ; tuile/aperçu Android avec dégradé du panneau ; réglages Backdrop conditionnels ; properties Android en 2 cartes + grille visuelle des raccourcis ; containers en couche Middle au-dessus des tuiles Android - 63 tests verts
- [x] Partie 1 — Doc : matrice exhaustive .NET → Rust (100 fichiers, `docs/COVERAGE_DOTNET_RUST.md`) + écart consolidé (`docs/MISSING_VS_DOTNET.md`)
- [x] Partie 2 — Overlay transparent AMD : viewport enfant + hôte 1x1 + `WS_EX_LAYERED` précoce (ADR-016)
- [x] Partie 3 — Moteur d'animation temporel `src/core/anim.rs` (`Tween`, `HeightAnimator`, tests)
- [x] Partie 4 — Animation repli/dépli des containers (smoothstep, clip sans re-layout, repaint pendant l'animation)
- [x] Partie 5 — Instrumentation frame time `PALISADES_FRAMESTATS=1` (rafales actives, une ligne par animation dans `%TEMP%\palisades_frames.log`)
- [x] Partie 26 — Tests headless egui (`cargo test --offline` : overlay, dashboard 9 pages, Island, barre Now Playing, animations collapse/Android, géométrie du viewport Island ; sans fenêtre ni worker ; ne couvre pas `update_impl` ni les vrais viewports)
- [x] Partie 27 - Menus .NET complets portés dans Rust (inventaire docs/MENUS_DOTNET_RUST.md, widgets/barre Now Playing/Island/multi-sélection bureau, tests verts)
- [x] Partie 28 - Ouverture des dossiers (explorer.exe, lignes Détails cliquables), menu Nouveau (Dossier/Texte/ZIP) bureau + Folder Portal, dashboard Arctic Shelter fidèle (logo/icônes XAML réels, titre, boutons, cartes), tests verts
- [x] Partie 29 - Correctifs dashboard (marges panneau latéral, en-tête sans étirement) + création nouveau à la position du clic droit et dans les dossiers, tests verts
- [x] Partie 30 - Fix sous-menus (pont padding/chevauchement) + largeur bornée des cartes Containers (Shortcuts sans débordement), tests verts
- [x] Partie 31 — Dashboard responsive (pages pleine largeur, lignes wrap, champs bornés) + Themes Manager / Plugins Manager / App Settings refaits, dialogues Windows natifs, logo fenêtre + tray, UI 100 % anglaise — tests verts
- [x] Partie 32 — Wrapper widgets fidèle .NET (header 28, ✕, drag header, resize 12×12, menu contextuel, renommage inline) + Post-it/Clock/Sysmon/NowPlaying/Radio/Football anglais — tests verts
- [x] Partie 33 — Containers : loupe hybride (3 s d'inactivité), chevron exact, curseurs/onglets curtain déplaçables, clic droit fiabilisé — tests headless verts (34 tests)
- [x] Partie 34 — Post-it cases cochables + Entrée intelligente, Radio fidèle .NET + recherche/favoris/favicons, Football fidèle .NET (config custom héritée, ESPN multi-ligues, thèmes classic/dark, filtres, clics), icônes `.lnk` d'origine, Dynamic Island extérieur fidèle (pilule + panneau étendu + seek média), colonne droite dashboard 340 px — 37 tests headless verts
- [x] Partie 35 — Fix icônes `.lnk` (PrivateExtractIconsW plein format), glyphes Segoe UI Symbol (fin des carrés tofu), ligne blanche Island/barre supprimée (région 1 px) — 37 tests verts
- [x] Partie 56 - Fixes : Follow teams filtre « Following only » ; collision/snap des containers fermés basée sur la hauteur visible ; tuiles Android Folder sous les containers ; fenêtre Follow teams exclue du tracé bureau - 57 tests verts
- [x] Partie 55 - Football Follow teams : fenêtre de recherche (typebox, accents/alias FR, ligues à cocher, équipes ESPN chargées à la demande, Refresh/Close) ; Settings > Desktop : Show resize handle (masque la poignée, resize actif) ; menus contextuels overlay : fermeture à 120 px + fade-out 180 ms - 57 tests verts
- [x] Partie 54 - Edit Properties : dashboard restauré et mis au premier plan (Focus + fallback Win32) ; Football Card Size appliqué aussi au thème classic (hauteur, polices, écussons, score) - 56 tests verts
- [x] Partie 53 - Football : logos/écussons nets (textures distantes préréduites à 128 px + mipmaps linéaires au lieu d'un downscale 500→18 px sans mipmaps) — 56 tests verts
- [x] Partie 52 — Curtains latéraux : header (bande verticale) avec le dégradé du thème (header_gradient_enabled / gradient_end_color / gradient_angle) comme le corps, au lieu d'un aplat — 55 tests verts
- [x] Partie 51 — Fix presse-papiers dashboard/overlay : bridge Ctrl+C/X/V + écriture Windows des copies sur chaque viewport immédiat (raw_input_hook/output_hook eframe ne voient que le root), fallback `CF_TEXT`/`CF_HDROP` pour coller un chemin copié dans l'Explorateur — 54 tests verts
- [x] Partie 50 — Post-it : Entrée intelligente listes numérotées (`1.` → `2.` → `3.`) / puces / cases, taille de texte par sélection ou ligne (`char_sizes`), boutons de liste qui rendent le focus au texte, menu ☰/A toujours cliquable et persistant jusqu'au choix ou clic extérieur — 54 tests verts
- [x] Partie 49 — Android Folder fidèle .NET : tuile 96×96 avec aperçu 2×2, hover/drag/clic droit, panneau centré ou au clic borné à l'écran, titre renommable inline, grille icônes (clic lance+ferme, clic droit shell menu), animations Scale/Fade/Zoom/SlideUp/Elastic + fermeture miroir, backdrop Panel/FullScreen Color/Blur/Darkening, réglages dashboard complets, aperçu carte corrigé — 54 tests verts
- [x] Partie 48 — Presse-papiers texte (Ctrl+C/X/V via `raw_input_hook`/`output_hook`, ADR-019) + menus contextuels Cut/Copy/Paste/Select All sur les champs, drag des widgets header masqué et containers sans titre, aperçu schématique des snapshots (miniature + modal agrandi, sans capture écran) — 54 tests verts
- [x] Partie 47 — Curtains : resize continu (fin du snap par frame qui bloquait la largeur du curtain bas), bords gauche/droite + bord haut/bas, curtains latéraux redimensionnables (bord intérieur = `curtain_open_width`, haut/bas = hauteur) — 47 tests verts
- [x] Partie 46 — Curtain bas redimensionnable : poignée active quand ouvert/épinglé, redimensionne `curtain_open_height` et la largeur, bandes de 6 px haut (hauteur) / droite (largeur) — 46 tests verts
- [x] Partie 45 — Curtain bas : header standard .NET (titre centré semi-gras, boutons, header transparent fermé, contenu masqué) + drag horizontal (titre non bloquant, bande ancrée en bas, ré-ancrage aux bonnes dimensions) — 45 tests verts
- [x] Partie 44 — Curtains BottomToTop ancrés au-dessus de la barre des tâches (work area `SPI_GETWORKAREA` comme .NET WorkingArea.Bottom, fermé/ouvert/ré-ancrage) — 43 tests verts
- [x] Partie 43 — Perf animations : cache négatif des icônes en échec (extraction shell/COM plus retentée chaque frame) + profilage `PALISADES_PROFILE=1` — 27-48 fps → 77-115 fps, dashboard 10→2 ms, conteneurs 8→0,5 ms, 42 tests verts
- [x] Partie 42 — Titre du header centré horizontalement sur le header et verticalement (17 px), police semibold, troncature à la largeur dispo — 42 tests headless verts
- [x] Partie 41 — Coins bas arrondis des conteneurs repliés même quand la hauteur repliée ≈ hauteur du header (49 px) : header replié = coque visible, 4 coins arrondis hors animation — 41 tests headless verts
- [x] Partie 40 — Fermeture au clic du chevron pour tous les conteneurs ouverts (curtains ET conteneurs normaux/auto-hide, `container_suppressed` anti-réouverture au survol) + hauteur 34 px restaurée des conteneurs repliés (coins bas arrondis conservés) — 40 tests headless verts
- [x] Partie 39 — Curtain épinglé refermé au clic sur le chevron (même souris dessus, `curtain_suppressed` jusqu'à sortie de zone) + coins bas arrondis des conteneurs repliés (header borné au cadre) — 39 tests headless verts
- [x] Partie 38 — Curseur main au survol des boutons du header (flèche, loupe, hamburger, titre), bande curtain, entrées de menus ; curseur resize sur la poignée — 39 tests verts
- [x] Partie 37 — Chevron des conteneurs repliés cliquable (poignée resize masquée/désactivée tant que le contenu n'est pas déployé) — 39 tests headless verts
- [x] Partie 36 — Curtains fidèles .NET (bande verticale + titre tourné 90° selon le côté, barre contrôle chevron extrême droite, clic bande ouvre, drag libre + ré-ancrage au bord le plus proche/Alt) + picker de couleurs visuel egui et `border_color` par conteneur — 38 tests headless verts

### À faire (ordre indicatif)
- [x] Partie 99 - Conteneurs multi-écrans : overlay sur tous les moniteurs (ou overlay secondaire) avec écran par conteneur, positions mémorisées par écran/résolution, snap entre écrans adjacents, island/barre Now Playing restant sur l'écran principal
- [x] Partie 6 — Lier le build release (fermer l'instance qui verrouille `target/release/palisades.exe`)
- [ ] Partie 7 — Mesurer 240 Hz un repli/dépli (`PALISADES_FRAMESTATS=1`) et consigner dans docs/PERF.md
- [x] Partie 8 — Expand/collapse animé de l'Island (ease-out-cubic, `island_expand_duration_ms`, resize du viewport)
- [x] Partie 9 — Panneau Android animé (ouverture/fermeture) et transitions hover
- [x] Partie 10 — Supprimer le polling 100 ms passthrough (repaint sur événement) et réduire le tick 500 ms — CI verte (run 50492940879 : `cargo check --locked --all-targets` + `cargo test --locked`)
- [x] Partie 11 — Auto-hide réel : repli après `auto_hide_delay_ms`, restauration au survol, animé — CI verte
- [x] Partie 12 — Private Box : auto-lock après N s, bouton Lock dashboard, CSPRNG + comparaison constante — CI verte
- [x] Partie 13 — Snap/anti-collision + clamp du drag (marge 40 px) + resize sur multiples d'icônes — CI verte
- [x] Partie 14 — Hotkeys globaux par raccourci et bouton SVG (`RegisterHotKey`) — CI verte
- [x] Partie 15 — Auto-backup 5 min (20 backups) + instance unique + `crash.log` — CI verte
- [x] Partie 16 — Export/Import config JSON + auto-snapshot/max snapshots — CI verte
- [x] Partie 17 — Dynamic Island : placements, offsets, hauteurs par widget, opacité/rayon (pin/barre taskbar : voir ADR-008) — CI verte
- [x] Partie 18 — Now Playing : 5 layouts, couleurs (12/13), progression + libellés, source persistée — CI verte
- [ ] Partie 19 — Post-it : corriger l'effacement des couleurs/marges, B/I/U, titre, `notes.json` — partiel : bug custom couleurs/marges + titre (reste B/I/U, notes.json)
- [ ] Partie 20 — Radio : pause/reprise, prev/next favori, tag search, volume persisté, artwork — partiel : pause/reprise, prev/next favori, tag search, volume persisté (reste artwork)
- [ ] Partie 21 — Discord : boutons/URLs, priorité, artwork (Piped + Apple Search/iTunes), retry — partiel : boutons/URLs, show elapsed/app, limite 2 boutons (reste priorité, artwork, retry)
- [ ] Partie 22 — Football : ligues/favoris, sections, styles de cartes, détails match — partiel : ligues favorites, sections Favoris/Autres, styles de cartes, refresh auto, toggle crests (reste détails match)
- [ ] Partie 23 — Thèmes/snapshots/live preview/copier propriétés/reset database — partiel : création/suppression thème XAML, ouverture dossier, reset database (reste live preview, copier propriétés)
- [ ] Partie 24 — Langue EN/FR, update checker, tray notifications, GUI theme/Contributors — partiel : langue persistée, tooltip tray suspendu, update checker auto + bouton, contributors (reste dictionnaire, tray notifications, GUI theme)
- [x] Partie 80 — App Settings : bas de page façon capture .NET — carte Palisades (logo, Version v0.3.0 + Walkoud), boutons ronds GitHub et Buy Me a Coffee (café), section Contributors avec avatars (Walkoud, Xstoudi) ; mise à jour auto (vérif démarrage + 6 h, téléchargement silencieux de l'installeur, bouton Check for updates, bouton Restart & update) — 101 tests verts
- [ ] Partie 25 — Multi-écrans + DPI, RAM < 50 Mo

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
