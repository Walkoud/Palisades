# Changelog

### Tri auto du bureau : ne touche plus aux créations ni aux renommages (2027-01-02, 0.3.74)
- **Créer un fichier ou un dossier sur le bureau** ne l'envoie plus automatiquement dans un conteneur : le tri auto ne prend désormais que les raccourcis `.lnk` / `.url` (les dossiers et fichiers classiques restent sur le bureau).
- **Renommer un élément du bureau** ne déclenche plus le tri auto : les renommages sont reconnus par l'identité du fichier (même ID après renommage), y compris depuis l'Explorateur Windows.
- **Actions Palisades** : les raccourcis créés, collés, déposés ou renommés par l'application elle-même (sortie d'un conteneur vers le bureau, collage sur le bureau, glisser-déposer, nouveau dossier/fichier) ne sont plus repris par le tri auto.
- « Import matching » et « Sort all » restent disponibles quand on les demande explicitement.
- Vérifié : 194 tests verts (+ 3 ignorés) + build release OK.

### Désactiver toutes les animations : vraiment tout (2027-01-02, 0.3.73)
- **Mode PC lents complété** : l'option « Désactiver toutes les animations » coupe désormais aussi tout ce qui restait animé dans l'overlay et les widgets : impulsions de sélection de conteneur / cible de dépôt / marqueur d'insertion, flottement du fantôme de drag et des icônes du bureau, pulsation du rectangle de sélection, anneau et pop du toast de collage, menu qui se replie à la fermeture, égaliseurs Radio et Island, rotation du bouton Actualiser Football, toasts du dashboard (plus de rafraîchissement 60 i/s), animations de défilement egui, et transitions/fondus Ambient.
- Quand l'option est active, les éléments restent à leur état final fixe et les boucles de rafraîchissement décoratives s'arrêtent (moins de CPU sur PC faible).
- Vérifié : 191 tests verts (+ 3 ignorés) + build release OK.

### Thèmes personnalisables, Private Box auto-unlock, Now Playing instantané (2027-01-02, 0.3.72)
- **Thèmes des raccourcis personnalisables** : en plus des presets, color picker complet, champ hexadécimal et réglages Teinte / Saturation / Luminosité ; thème « Custom », possibilité de désactiver le thème par conteneur (« Off ») ou d'utiliser le thème global. Le violet reste dispo en un clic et s'applique à tous les raccourcis.
- **Private Box** :
  - Déverrouillage automatique dès que le bon mot de passe est tapé (sans Entrée), activable/désactivable via la case « Déverrouiller automatiquement si le mot de passe est correct » (fiche du conteneur et réglage global).
  - Correction : les raccourcis du Private Box ne réapparaissent plus sur le bureau / l'overlay quand la boîte est verrouillée (empreintes des chemins masquées), et déposer un raccourci sur une boîte verrouillée n'envoie plus l'élément sur le bureau ni en clair dans le conteneur.
- **Now Playing** : l'état Lecture/Pause se met à jour quasi instantanément après le clic (réveil immédiat de l'interface + rafraîchissement SMTC accéléré pendant 1 s après une commande).
- **Menus clic droit** : le bouton « Coller » n'apparaît plus quand le presse-papiers est vide (conteneurs, raccourcis, bureau, panneau Android, champs de texte).
- **PC lents** : nouvelle option « Désactiver toutes les animations » dans App Settings → Performance : coupe transitions, fondus, effets (menus, dashboard, conteneurs, suppression, collage, Ambient) et fige l'animation des scènes Ambient.
- Vérifié : 191 tests verts (+ 3 ignorés) + build release OK.

### Thèmes de raccourcis, Discord filtrable, Private Box et correctifs (2027-01-02, 0.3.71)
- **Thèmes des raccourcis** : nouveau thème global dans Themes Manager (Default, Violet, Bleu, Cyan, Vert, Ambre, Rose, Rouge, Monochrome) qui recolore tous les libellés, icônes et sélections des raccourcis ; surcharge possible par conteneur dans Colors → Shortcut theme. Le violet s'applique à tous les raccourcis d'un coup.
- **Discord Rich Presence** : filtre des sources (Toutes / Liste noire / Liste blanche) avec cases pour les sources détectées et saisie libre séparée par des virgules ; les sources masquées coupent aussi la présence (plus de « No music playing »). Cover : suppression du `small_image` qui pouvait empêcher l'image externe de s'afficher, résolution iTunes renforcée (artwork 600px), fallback Deezer.
- **Private Box** : Entrée valide le mot de passe et déverrouille ; le cadenas du header devient cliquable une fois déverrouillé pour re-verrouiller immédiatement ; auto-verrouillage après le délai d'inactivité configuré (réglable aussi dans la fiche du conteneur), et les raccourcis sont re-chiffrés puis retirés de la config au verrouillage.
- **Renommage** : double-clic sur le titre d'un conteneur (y compris nouveau) focus le champ, sélectionne le nom existant pour taper directement, Entrée valide et Échap annule ; la saisie n'est plus perdue entre deux frames.
- **Now Playing** : quand une source de lecture est épinglée, Précédent / Lecture-Pause / Suivant / Seek et l'affichage ciblent uniquement cette source (plus de reprise d'une autre app).
- **Post-it** : le contenu défile verticalement au lieu de déborder quand le texte est long.
- **Dashboard** : déplacement de la fenêtre par glissement manuel (plus de boucle modale StartDrag) et position mémorisée d'une ouverture à l'autre.
- **Recherche conteneur** : un conteneur (classique, Android ou curtain) reste ouvert tant que la recherche est active même si la souris en sort.
- Vérifié : 187 tests verts (+ 3 ignorés) + build release OK.

### Ambient plein écran, listes filtrées, halo thème ajusté (2027-01-02, 0.3.70)
- **Themes Manager** : cliquer une carte de thème dans la liste Themes Manager n'affiche plus le balayage lumineux (retiré à la demande). Le balayage reste sur le menu déroulant du dashboard et sur Apply to Checked Containers.
- **Ambient plein écran** : ouverture en fondu (0,45 s) et fermeture en fondu (0,22 s, Esc / X) au lieu d'un changement sec.
- **Recherche / filtre** : la liste des raccourcis (conteneur classique et panneau Android) réapparaît en fondu (0,16 s) quand le filtre change ou se ferme.
- Vérifié : 181 tests verts + build release OK.

### Thème visible, rebond de lancement, lévitation drag, toast dashboard (2027-01-02, 0.3.69)
- **Thèmes** : l'application d'un thème (menu déroulant du dashboard, liste Themes Manager, Apply to Checked Containers) déclenche maintenant un balayage lumineux cyan diagonal + une teinte du panneau + une bordure qui pulse (0,55 s), bien visible. Le déclencheur manquait sur le menu déroulant.
- **Lancement** : l'icône d'un raccourci (conteneur, menu contextuel, bureau) fait un petit rebond d'enfoncement au lancement.
- **Renommage inline** : halo cyan animé sur le champ du titre de conteneur, le titre du panneau Android et le renommage d'une icône du bureau.
- **Recherche** : halo cyan qui s'étend à l'ouverture du champ de recherche d'un conteneur ou du panneau Android.
- **Drag & drop** : le fantôme de raccourci flotte (lévitation, ombre, halo pulsé) ; les icônes du bureau soulevées avec ombre, zoom et liseré cyan pendant le déplacement.
- **Dashboard** : fantôme de suppression local pour les cartes snapshot et les thèmes personnalisés ; toast de confirmation animé (pop + coche verte) pour export/import/restauration de config et sauvegarde/application/suppression de thème ; pulse + point animé du statut de la carte Updates.
- **Ambient** : hover animé des boutons média en plein écran.
- **Suivi** : TODO animations mis à jour (reste Ambient plein écran, résultats filtrés, puis les widgets à la fin).
- Vérifié : 181 tests verts + build release OK.

### Animations de suppression, clic de menu, mot de passe et snapshots (2027-01-02, 0.3.68)
- **Suppression** : supprimer un raccourci (touche Suppr, coupe Ctrl+X, menu contextuel, panneau Android, portail), une icône du bureau ou un conteneur affiche un fantôme qui rétrécit, s'efface avec une croix rouge et un halo, pendant que la croix se dessine et que l'anneau s'étend.
- **Menu contextuel** : l'entrée cliquée flashe en cyan à l'appui, puis le menu se replie vers l'entrée cliquée et s'efface en 0,16 s (au lieu de disparaître sec).
- **Mot de passe** : saisir un mauvais mot de passe dans un conteneur verrouillé fait trembler le conteneur.
- **Snapshots** : flash blanc à la capture, halo cyan + bordure qui pulse à la restauration.
- **Thèmes** : halo cyan à l'application d'un thème depuis le dashboard.
- **Autres** : intro en fondu + glissement du dashboard à l'ouverture, pulse du marqueur d'insertion de drag et du conteneur quand un raccourci est retiré depuis le dashboard.
- **Suivi** : liste détaillée des animations dans `TODO.md` (fait / à faire / widgets à la fin).
- Vérifié : 181 tests verts + build release OK.

### Pack d'animations : pop, wiggle, transitions de pages, menus et hover (2027-01-02, 0.3.67)
- **Collage** : les raccourcis collés dans un conteneur et les icônes collées sur le bureau apparaissent avec un pop (échelle ressort), un wiggle amorti et un halo lumineux ; le popup `Copied` fait un pop + wiggle avant son fondu ; le conteneur cible pulse d'une bordure cyan.
- **Bureau overlay** : survol d'icône avec zoom doux, sélection en fondu, rectangle de sélection et cible de drop qui pulsent.
- **Dashboard** : changement de page avec slide horizontal + fondu (0,32 s), boutons de la sidebar avec indicateur actif qui grandit et glissement au survol, contrôles egui (cases, sliders, boutons) avec transition 0,18 s.
- **Menus contextuels** : fade-in rapide à l'ouverture et surbrillance de l'entrée survolée animée.
- **Conteneurs** : wiggle d'un conteneur verrouillé quand on essaie de le déplacer (les animations existantes expand/collapse, curtains, panneau Android et Island sont conservées).
- Vérifié : 178 tests verts + build release OK.

### Collage sur le bureau de l'overlay : icônes placées sous la souris (2027-01-02, 0.3.66)
- `Ctrl+V` et clic droit `Coller` sur le bureau de l'overlay (pas seulement dans un conteneur) placent maintenant les nouvelles icônes à la case libre la plus proche du curseur, comme le popup, au lieu de les envoyer dans la première case libre en haut à gauche. Les fichiers sont toujours copiés dans le vrai dossier Bureau Windows et restent numérotés `(1)`, `(2)` en cas de doublon.
- Vérifié : 178 tests verts + build release OK.

### Ctrl+V vraiment sous la souris (2027-01-02, 0.3.65)
- `Ctrl+V` utilise maintenant la position réelle du curseur Windows (et non plus le pointeur interne egui qui pouvait être figé ou absent) et détecte correctement les conteneurs, curtains ouverts et le panneau Android sous la souris ; sinon il colle sur le bureau. Le popup apparaît au même point.
- Vérifié : 177 tests verts + build release OK.

### Coller plusieurs fois au même endroit : noms numérotés et Ctrl+V sous la souris (2027-01-02, 0.3.64)
- Coller plusieurs fois le même fichier/dossier au même endroit crée maintenant `nom (1)`, `nom (2)`, `nom (3)`... comme Windows : pour les vrais fichiers copiés dans un dossier portail ou sur le bureau, et pour les raccourcis ajoutés dans un conteneur ou un dossier Android.
- `Ctrl+V` colle désormais à l'endroit où la souris se trouve : dans le conteneur ou le panneau Android survolé, sinon sur le bureau (plus de collage dans un conteneur sélectionné ailleurs). Le popup de confirmation apparaît au même endroit.
- Vérifié : 177 tests verts + build release OK.

### Propriétés Windows depuis le clic droit (2027-01-02, 0.3.63)
- Clic droit `Properties` sur une icône du bureau ou un raccourci (et `Alt+Entrée` sur une icône du bureau) ouvre de nouveau la vraie boîte de dialogue Propriétés de Windows, via `SHObjectProperties` (avec repli du verbe `properties`) au lieu du simple `ShellExecuteW` qui ne faisait rien.
- Vérifié : 176 tests verts + build release OK.

### Popup de confirmation après un collage (2027-01-02, 0.3.63)
- Après un collage, un petit popup apparaît à l'endroit où on a collé (`Copied shortcut`, `Copied 2 shortcuts`, `Copied file`, `Copied folder`, `Copied 2 items`, traduit en français si la langue est FR) puis disparaît en fondu après ~1,2 s.
- Vérifié : 176 tests verts + build release OK.

### Coller des fichiers et dossiers copiés depuis l'Explorateur dans l'overlay (2027-01-02, 0.3.61)
- Ctrl+V et menu clic droit `Coller` (conteneur, panneau/tuile Android, icône de raccourci, bureau) collent les fichiers/dossiers copiés depuis l'Explorateur ou n'importe quelle appli Windows : raccourcis ajoutés dans un conteneur classique ou un dossier Android, vrais fichiers copiés/déplacés dans un dossier portail ou sur le bureau Windows. Le presse-papiers Windows est suivi (numéro de séquence) pour ne plus coller un ancien contenu interne après une copie externe.
- Vérifié : 176 tests verts + build release OK.

### Barre de défilement collée au bord droit des conteneurs (2027-01-02, 0.3.61)
- La barre de défilement verticale des conteneurs (icônes, détails, panneau Android) occupe toute la largeur du conteneur au lieu de se coller juste après les colonnes de raccourcis : elle est maintenant au bord droit, avec le contenu qui garde sa marge.
- Vérifié : 176 tests verts + build release OK.

### Barre Now Playing de nouveau au-dessus de la barre des tâches après Démarrer (2027-01-01, 0.3.60)
- Le menu Démarrer / la recherche ne change pas toujours la fenêtre au premier plan et active la bande de z-order de la taskbar : la barre Now Playing passait dessous. Elle est désormais propriétaire liée à Shell_TrayWnd (même bande que la barre des tâches), donc elle reste visible au-dessus pendant et après le menu Démarrer ; hook WinEvent show/hide shell en renfort pour réaffirmer la position.
- 176 tests verts + build release OK.

### Choisir les boutons de transport affichés dans Now Playing (2027-01-01, 0.3.59)
- Now Playing widget bureau et barre des tâches : trois switches indépendants `Afficher le bouton Reculer`, `Afficher le bouton Lecture/Pause`, `Afficher le bouton Avancer`. On peut donc retirer un seul bouton, garder seulement Reculer, les deux Reculer+Avancer, etc. Les boutons restants se replacent automatiquement et le texte reprend la place libérée.
- 176 tests verts + build release OK.

### Barre Now Playing visible quand le menu Démarrer est ouvert (2027-01-01, 0.3.58)
- Le menu Démarrer (StartMenuExperienceHost), la recherche et le centre de notifications ne sont plus pris pour une appli plein écran : la barre Now Playing de la barre des tâches reste affichée quand le menu Démarrer est ouvert.
- Now Playing (widget bureau et barre des tâches) : switch `Bouton lecture entre Reculer et Avancer` pour placer lecture/pause entre précédent et suivant (ou à droite comme avant).
- Couleur du halo et couleur de bordure de la pochette : color picker visuel à côté du champ hex, dans le widget et la barre.
- Vérifié : 176 tests verts, build release OK.

### Étirer un conteneur ne déclenche plus le rectangle de sélection des raccourcis (2026-12-31, 0.3.57)
- Le vrai coupable du tracé sur l'overlay était le rectangle de sélection des raccourcis : sur les bandes de redimensionnement (surtout le bas), l'appui démarrait aussi ce rectangle, qui débordait sous le conteneur. Les zones de bord (16 px) d'un conteneur redimensionnable ne démarrent plus ce rectangle, et un resize en cours l'annule.
- Vérifié : 176 tests verts, build release OK.

### Plus de barre bleue en étirant un conteneur (2026-12-31, 0.3.56)
- Les traits bleus de surbrillance sur les bords gauche/droite/haut/bas des conteneurs (et pendant l'étirement) sont supprimés : étirer un conteneur ne dessine plus rien. Le curseur de redimensionnement reste affiché.
- Le rectangle de sélection bureau ne se déclenche toujours pas sur les bords d'un conteneur ; l'état de resize est remis à zéro au relâchement de la souris.
- Vérifié : 176 tests verts, build release OK.

### Étirer un conteneur par le bas ne dessine plus de rectangle bureau (2026-12-31, 0.3.55)
- Redimensionner un conteneur (bord bas ou coin) ne déclenche plus le rectangle de sélection sur le bureau. Les zones de bordure des conteneurs et les drags en cours (conteneur ou raccourci) bloquent le tracé bureau.
- Vérifié : 176 tests verts, build release OK.

### Corriger le conteneur source qui suit la souris pendant un drag de raccourci (2026-12-31, 0.3.54)
- Pendant un glisser-déposer de raccourci, le conteneur source (ou la tuile Android) ne peut plus être déplacé par la même pression souris. Le raccourci se dépose proprement dans l'autre conteneur sans embarquer le conteneur d'origine.
- Vérifié : 176 tests verts, build release OK.

### Conteneurs et dossier Android : réorganiser les raccourcis librement (2026-12-31, 0.3.53)
- **Glisser-déposer dans un conteneur ou le panneau Android ouvert** : on peut déposer un ou plusieurs raccourcis entre deux autres, au tout début ou à la fin. Un marqueur lumineux (ligne verticale en grille, ligne horizontale en liste/details) montre exactement où le raccourci sera inséré.
- **Entre conteneurs** : déposer un raccourci dans un autre conteneur l'insère à la position visée (avant/après l'élément survolé) au lieu de toujours le coller à la fin.
- **Menu clic droit d'un raccourci** (conteneurs normaux et Android) : `Déplacer au début`, `Monter`, `Descendre`, `Déplacer à la fin`.
- Les conteneurs portails (dossier lié au disque) gardent l'ordre du dossier ; le glisser-déposer vers un portail ou le bureau ne change pas.
- Vérifié : 176 tests verts, build release OK.

### Now Playing : plus d'info-bulle Windows au retour du plein écran (2026-12-29, 0.3.52)
- Au retour d'une application plein écran, la barre Now Playing pouvait afficher brièvement l'info-bulle Windows « Palisades Now Playing » (icône + titre) avant qu'elle ne disparaisse. Correction : la fenêtre est retirée de la barre des tâches (`ITaskbarList::DeleteTab`) à chaque réapplication du style fenêtre outil, et ce style est réaffirmé immédiatement après chaque rendu de la barre (au lieu d'attendre le housekeeping de 2 s).
- `cargo check` OK ; build et tests non lancés (à valider par la CI de release).

### Now Playing : mêmes options avancées pour la barre des tâches (2026-12-29, 0.3.51)
- **Barre Now Playing de la barre des tâches** : nouvelles options stockées dans `settings.nowplaying_bar_custom` et éditables dans Desk Settings > « Barre Now Playing (barre des tâches) » :
  - couleurs adaptatives depuis la pochette de l'album (source Moyenne/Dominante/Vive/Douce/Sombre/Claire, intensité, assombrissement, application fond/texte/accent/boutons/bordure/halo de la pochette) ;
  - pochette personnalisable (prendre toute la hauteur / carré plein, taille, format largeur/hauteur non carré, arrondi, halo + couleur, bordure + couleur, ombre) ;
  - 5 styles de boutons (Glass, Solid, Outline, Flat, Neon) + taille des boutons ;
  - taille du texte et épaisseur de la barre de progression ;
  - opacité du fond (0–100 %) et bordure personnalisée (couleur + épaisseur), appliquées aux surfaces Glass/Mica/Transparent/Minimal.
- Le reste (layout, style, couleurs de base, largeur/hauteur/échelle/coins) continue de passer par les réglages globaux de la barre ; le widget du bureau garde ses propres réglages séparés.
- Build et tests non lancés localement à la demande de l'utilisateur (à vérifier via la CI de release).

### Now Playing : activer les couleurs de l'album remet l'opacité à 100 % si elle était à 0 (2026-12-29, 0.3.50)
- Sur le widget Now Playing, activer `Adapt colors to album cover` alors que l'opacité du fond était à 0 % la remet automatiquement à 100 % pour que le fond adaptatif soit visible immédiatement (même comportement que le choix d'une couleur de fond).
- 175 tests verts (+ 2 ignorés).

### Now Playing : personnalisation complète, couleurs de l'album, pochette et boutons (2026-12-29, 0.3.49)
- **Couleurs adaptatives depuis la pochette** : active `Adapt colors to album cover` dans la personnalisation du widget Now Playing. Source au choix (Moyenne, Dominante, Vive, Douce, Sombre, Claire), intensité 0–100 %, assombrissement du fond 0–100 %, et application sélective au fond, texte, accent, boutons, bordure et halo de la pochette.
- **Pochette personnalisable** : `Fill height (full square)` pour prendre toute la hauteur du widget, taille, format largeur/hauteur (non carré), arrondi des coins, halo (intensité 0–150 % + couleur auto/accent ou personnalisée), bordure (épaisseur 0–6 + couleur), ombre.
- **Boutons** : 5 styles (Glass, Solid, Outline, Flat, Neon), taille des boutons, en plus de la couleur.
- **Texte et progression** : taille du texte et épaisseur de la barre de progression réglables.
- **Fond personnalisé réparé** : la couleur de fond choisie est maintenant appliquée telle quelle (alpha du hex × opacité) pour Glass, Mica et Transparent ; choisir une couleur de fond alors que l'opacité était à 0 % la remet automatiquement à 100 %.
- Le panneau Now Playing regroupe tout : Apparence, Surface (fond, opacité, bordure, coins), Couleurs de l'album, Pochette, Boutons, Texte & progression. La barre des tâches garde ses propres réglages.
- 175 tests verts (+ 2 ignorés ; 4 nouveaux tests), vérifié en captures (widget Glass adaptatif avec pochette 1.5:1 + boutons Neon ; widget fond bleu personnalisé + bordure verte + pochette carrée pleine hauteur + boutons Solid).

### Now Playing : widget du bureau et barre des tâches indépendants (2026-12-29, 0.3.48)
- **Widget Now Playing du bureau** : sa personnalisation (Layout, Style, Neutral colors, Dark mode, Seek Bar, Controls, App Label, Album Cover, Accent/Buttons/Text colors) est stockée dans le widget lui-même (`custom`) et ne touche plus la barre des tâches. Le panneau « Modifier les propriétés » du widget indique clairement qu'il ne règle que le widget du bureau, et le menu clic droit du widget (`Media Settings...`) modifie aussi uniquement ce widget.
- **Barre Now Playing de la barre des tâches** : garde ses propres réglages globaux ; son clic droit > « Réglages de la barre... » ouvre désormais la page Desk Settings > « Barre Now Playing (barre des tâches) », complétée avec toutes les options de la barre (layout, style, couleurs, options d'affichage, largeur, hauteur, échelle, coins, pleine largeur, poignée de resize, masquage plein écran, centrage/reset).
- Un widget sans réglage individuel reprend l'apparence de la barre (compatibilité avec les configs existantes).
- 173 tests verts (+ 2 ignorés ; 1 nouveau test), vérifié en capture : widget Transparent/TaskbarSlim/vert à côté d'une barre Glass/Classic/orange.

### Now Playing : ligne blanche, menu clic droit et propriétés du widget (2026-12-29, 0.3.47)
- **Ligne blanche au-dessus de la barre Now Playing** : la découpe de la 1re rangée de pixels est vérifiée à chaque frame (`GetWindowRgn`) et réappliquée dès que Windows la perd (Win+D, restack topmost, retour plein écran) ; même traitement pour les menus popup Island et Now Playing (fenêtre outil sans bordure DWM).
- **Menu clic droit Now Playing** : menu compact et groupé (`Design >` avec Disposition, Style, visibilité et couleurs ; `Source de lecture >` ; largeur/hauteur/échelle/coins ; options), fin du doublon « Design », largeur du popup adaptée aux sous-menus imbriqués ; tient sur un écran 768 px de haut.
- **Paramètres Avancés / personnalisation du widget Now Playing** : `Bg Opacity`, couleur de fond, couleur/épaisseur de bordure et rayon s'appliquent maintenant à la carte Now Playing (le texte reste lisible à opacité 0) ; largeur, hauteur, position X/Y, marges et paddings pilotent le widget ; « Modifier les propriétés... » sélectionne bien le widget Now Playing (et efface une sélection Island).
- 172 tests verts (+ 2 ignorés ; 2 nouveaux tests).

### Docs : images du README réparées (2026-12-29, sans nouvelle version)
- Les 12 médias `documentation/medias/*` référencés par les README EN/FR (curtains, conteneurs + gadgets, Android folder, Radio, Football, Now Playing, Discord, Dynamic Island) sont copiés dans `main` depuis la branche `dotnet` (ils étaient en 404 depuis la réécriture Rust).
- Les liens d'images des README passent en chemins relatifs `documentation/medias/...` (plus de dépendance à `raw.githubusercontent.com/.../main/...`).
- `.gitattributes` : GIF marqués binaires.

### Release 0.3.46 : checksums SHA-256 pour Rustyard (2026-12-28, 0.3.46)
- Workflow `Release Rust` : génère et publie `palisades-rust-portable.zip.sha256` et `Palisades_setup.exe.sha256` (format `<sha256>  <fichier>`) avec chaque release, pour que les installeurs (dont Rustyard) vérifient l'intégrité des téléchargements.
- README EN/FR : commande de vérification SHA-256 des téléchargements.
- Version 0.3.46 ; 170 tests verts (+ 2 ignorés).

### Adaptation toutes résolutions / DPI, barres minimalistes et contenu redimensionnable (2026-12-28, 0.3.45)
- **Toutes résolutions et DPI** : hauteur de la barre des tâches déduite du moniteur principal (`taskbar_height_px`, fiable multi-écrans/DPI/maximisé), hauteur auto qui suit aussi une petite barre des tâches (24..72 px au lieu de forcer 44 px, 48 px si masquée), largeur 240..2000 px bornée à l'écran, contenu à l'échelle selon la hauteur et la largeur (titres/contrôles réduits sur barre étroite, pochette masquée sous 250 px, précédent/suivant masqués sous 360 px). Sliders de position/taille des gadgets bornés au bureau virtuel courant (fini le 2560x1440 fixe), dashboard plafonné à l'écran au démarrage.
- **Barres minimalistes (Minimal, TaskbarSlim, Compact)** : mêmes réglages de largeur, hauteur et coins arrondis que les autres styles, plus un nouveau réglage **Content scale** (0.7..1.5) pour agrandir/réduire texte, pochette et boutons indépendamment de la hauteur ; échelle plancher relevée pour rester lisible en 28-32 px.
- **Style / layout** : le menu clic droit et Dashboard → Now Playing → Taskbar bar exposent Largeur, Hauteur (Auto, 28/36/44/56/72/96 px), Content scale, Coins arrondis, Pleine largeur, Centrer et Reset.
- **Win+D / taskbar** : les fenêtres flottantes (barre, menus, Island) sont réaffirmées au-dessus de la barre des tâches au démarrage et à chaque tick housekeeping, en plus des événements Show Desktop.
- Version 0.3.45 ; 170 tests verts (+ 2 ignorés).

### Barre Now Playing pilotable + coins arrondis + retour après Win+D (2026-12-28, 0.3.44)
- **Barre Now Playing sur la taskbar** : le clic droit ouvre enfin un vrai menu (popup always-on-top dédié) : style, neutre, source, visibilité des éléments, largeur (420..1100 px), hauteur (auto taskbar / 44 / 56 / 72 px), coins arrondis (0..40 px), centrage et reset de taille.
- **Déplacer / étirer / redimensionner** : glisser le fond de la barre la déplace horizontalement dans la barre des tâches (double-clic = recentrer), la poignée à points à droite ajuste la largeur, et le dashboard (Now Playing → Taskbar bar) expose Largeur, Hauteur, Coins arrondis, Pleine largeur et Centrer. La hauteur personnalisée met le contenu à l'échelle.
- **Coins arrondis du widget Now Playing** : le réglage Propriétés → Corner Radius s'applique désormais aussi à la carte (toutes surfaces), plus seulement aux autres gadgets.
- **Win+D** : les fenêtres flottantes (barre Now Playing, menu, Dynamic Island) sont remontées au-dessus de la barre des tâches après Show Desktop, en plus de l'overlay.
- Version 0.3.44 ; 168 tests verts (+ 2 ignorés).

### Barre Now Playing ancrée sur la taskbar + délai de grâce plein écran (2026-12-28, 0.3.43)
- **Barre Now Playing épinglée** : elle est désormais posée SUR la barre des tâches (hauteur = celle de la taskbar, collée au bas du moniteur principal, contenu recalé : pochette 36 px, barre de progression plus basse) au lieu de flotter ~50 px au-dessus.
- **Mode Performance plein écran** : la pause automatique attend un délai de grâce continu de **5 s par défaut** ; si le focus revient (ou quitte le plein écran) avant l'échéance, la pause est annulée et le compteur repart à zéro au prochain plein écran. Délai réglable de 0 à 60 s dans Dashboard → App Settings → Performance (`pause_fullscreen_delay_secs`, 0 = pause immédiate), vérification rapprochée (120 ms) pendant l'attente uniquement.
- Version 0.3.43 ; 167 tests verts (+ 2 ignorés).

### Now Playing : nouvelle carte, 4 surfaces (Glass, Mica, Transparent, Minimal) et palette neutre (2026-12-28, 0.3.42)
- **Carte Now Playing retravaillée** : pochette arrondie avec halo et liseré, titre/artiste/album hiérarchisés, pastille application avec nom lisible (`Brave.UserData.Profile1` → `Brave`) et petites barres d'égaliseur, boutons vectoriels (play en dégradé/halo, pauses/lecture, précédent/suivant), barre de progression fine avec temps, état « aucun média » illustré.
- **4 surfaces au choix** (`nowplaying_style`) : `Glass` (verre sombre translucide, coins 18 px, reflet + liseré accent), `Mica` (carte mate opaque gris anthracite, coins 12 px, grain et voiles doux façon Windows 11), `Transparent` (voile presque invisible, fin liseré blanc, ombres de texte) et `Minimal` (aucune carte, éléments flottants, barre fine).
- **Palette neutre par défaut** (`nowplaying_neutral_colors`, activée) : blanc/gris/anthracite par surface ; les couleurs personnalisées (fond, texte, accent, boutons) restent utilisables en désactivant l'option.
- **Barre Now Playing épinglée** harmonisée : mêmes palettes/surfaces, app raccourcie à côté de l'artiste, pochette et bouton lecture retravaillés.
- Réglages : combo `Style` + interrupteur `Neutral colors` dans le dashboard (page Now Playing + réglages du widget) et sous-menus `Style` / `Neutral colors` du clic droit. Captures de comparaison : `docs/screenshots/nowplaying-styles.png`.
- Version 0.3.42 ; 166 tests verts (+ 2 ignorés).

### README : démos GIF et captures de tous les widgets (2026-12-28, 0.3.41)
- **Démos visuelles restaurées** dans `README.md` et `README.fr.md` : GIF des curtains (gauche et bas), aperçu conteneurs + gadgets, GIF Android folder, Radio, Football (cartes sombres + lignes classiques), Now Playing + barre taskbar, Discord Rich Presence, Dynamic Island (widgets + thèmes), en plus des captures réelles Rust (dashboard, conteneurs, thèmes, Ambient Aurora).
- Version 0.3.41 ; 164 tests verts (+ 2 ignorés).

### README : captures d'écran réelles et version allégée (2026-12-28, 0.3.40)
- **Captures d'écran** ajoutées dans `docs/screenshots/` : dashboard principal, réglages des conteneurs, Themes Manager et scène Ambient (Aurora + Dynamic Island), prises sur une config de démo (aucune donnée personnelle) et intégrées en tête du README.
- **README allégé** : suppression des longues listes d'options et des tableaux de chemins ; l'essentiel (aperçu visuel, fonctionnalités en une ligne chacune, démarrage, migration .NET, auto-update, build, docs). `README.fr.md` aligné.
- Vérifié : 164 tests verts (+ 2 ignorés), release 0.3.40.

### Dashboard rafraîchi + README complet (2026-12-28, 0.3.39)
- **Design dashboard** : fond dégradé sombre, palette plus contrastée (texte secondaire plus lisible), barre latérale et barre de titre assombries avec bordures fines, onglet actif en pilule arrondie avec barre accent, cartes arrondies 10 px, boutons/champs arrondis 8 px, cases à cocher et sliders arrondis avec remplissage accent, boutons réduire/fermer adoucis (croix rouge au survol). Comportement et dispositions inchangés.
- **README** : `README.md` réécrit en anglais (badges, logo, aperçu, toutes les fonctionnalités, auto-update, chemins, build, docs) + `README.fr.md` en français + `LICENSE` MIT ajoutée (badge licence réparé). `docs/ARCHITECTURE.md` remis à jour (fenêtres, modules, threads, persistance, auto-update, garde-fous).
- Vérifié : 164 tests verts (+ 2 ignorés), build release relancé. Version 0.3.39 ; release/tag 0.3.39.

### Mise à jour automatique sans clic (2026-12-28, 0.3.38)
- **Installation et relance automatiques** : dès que l'installeur d'une nouvelle release est téléchargé (vérification au démarrage puis toutes les 6 h), Palisades attend 2 s, sauvegarde la config, lance l'installeur en silencieux et se ferme. L'installeur remplace l'exe puis relance Palisades tout seul en mode bureau (`--autostart`, overlay seul, dashboard fermé). Plus besoin de cliquer « Restart & update ».
- **Anti-boucle** : une tentative d'installation par version est mémorisée dans `%APPDATA%\Palisades\update_attempt.json` ; si l'installeur échoue et que l'ancienne version redémarre, elle ne retente pas la même version avant 30 min (le bouton « Restart & update » reste dispo en secours).
- **UI** : la carte Updates affiche « Installing update vX and restarting... » et précise que les mises à jour s'installent seules. Traductions FR ajoutées.
- Vérifié : 164 tests verts (+ 2 ignorés ; nouveaux tests cooldown + marqueur + état Installing), `Palisades.iss` relance l'app en mode silencieux via `Check: WizardSilent`. Version 0.3.38 ; release/tag 0.3.38.

### Win+D : overlay replacé après la transition du bureau (2026-12-27, 0.3.37)
- **Cause** : au moment où Win+D change la fenêtre au premier plan, le shell n'a pas encore remonté Progman ; le hook replaçait l'overlay d'après un z-order transitoire (voisin = fenêtre IME cachée), puis le bureau remontait au-dessus → overlay masqué.
- **Correctif** : `stack_overlay_above_desktop` colle désormais toujours l'overlay juste au-dessus de la fenêtre du bureau (avec l'Ambient intercalé derrière), sans heuristique « bureau remonté » ; après chaque événement premier plan / minimisation, le placement est réaffirmé 3 fois sans polling (≈180, 440, 700 ms) via `request_repaint_after` pour suivre la fin de l'animation Win+D.
- Vérifié en runtime (sonde z-order) : avant `Overlay z237 > Progman z238`, pendant Win+D `Overlay z236 > Progman z237`, après restauration `Overlay z238 > Progman z239` — overlay au-dessus du bureau dans les 3 états.
- Version 0.3.37 ; 162 tests verts (+ 2 ignorés) ; release/tag 0.3.37.

### Caractères chinois : police de secours + mojibake C1 réparé (2026-12-26, 0.3.36)
- **Affichage** : Microsoft YaHei (`msyh.ttc`) ajoutée en police de secours des familles proportional, monospace, semibold et light — les noms chinois/japonais/coréens (ex. le dossier `小米驹龘8E5一键解锁BL` du Bureau) ne rendent plus en cases vides.
- **Réparation du mojibake chinois** : `cp1252_byte` accepte aussi les contrôles C1 U+0080..U+009F (octets 0x81/0x8D/0x8F/0x90/0x9D non définis en Windows-1252) ; un nom chinois UTF-8 relu en CP1252 (simple ou double couche) revient à l'original, le chinois propre reste intact.
- Version 0.3.36 ; 162 tests verts (+ 2 ignorés ; 2 nouveaux tests : mojibake chinois simple/double + mixte, rendu headless du nom chinois) ; release à faire.

### Dashboard : bouton Catégories en accent plein (2026-12-25, 0.3.35)
- **Bouton « Categories » / « Catégories » mis en avant** : fond accent plein (#7DD3FC) avec texte sombre et bordure accent, pour qu'on voie tout de suite qu'il faut cliquer là pour ouvrir le sommaire de la page. Même comportement qu'avant (ouvre/ferme le panneau des catégories à gauche).
- Version 0.3.35 ; 160 tests verts (+ 2 ignorés) ; validation visuelle à faire par l'utilisateur.

### Dashboard : sommaire de catégories repliable dans chaque page (2026-12-25, 0.3.34)
- **Retour de la sidebar d'origine** : une seule colonne de pages + recherche globale (le double menu pages de la 0.3.33 est retiré) ; largeur mini de fenêtre remise à 900 px.
- **Menu des catégories par page** : un bouton « Categories » (FR « Catégories ») en haut de chaque page ouvre un panneau à gauche, fermé par défaut. Il liste les cartes de la page (Settings : Application Settings, Desktop Auto-Sort, Discord Rich Presence, Snapshots & Auto-backup, Backup & Administration, Performance, Updates, Palisades, Contributors ; Defaults : Default Options, Preview, Colors, Header, Behavior, Default Colors ; etc.).
- **Catégories rétractables** : chaque catégorie s'ouvre/se referme d'un clic (une seule ouverte à la fois, fermée par défaut) et affiche ses réglages. Cliquer une catégorie fait défiler jusqu'à sa carte et illumine son titre ; cliquer un réglage fait défiler jusqu'au libellé exact et le met en évidence ~2 s. Les cartes restent visibles à droite du panneau ; un clic sur Close (ou un changement de page) referme le menu.
- Masque automatiquement les cartes conditionnelles (Android Folder, SVG Button) et les pages à une seule carte (Dashboard, Snapshots, Themes, Plugins) ; traductions FR « Catégories » + info-bulle ajoutées.
- Version 0.3.34 ; 160 tests verts (+ 2 ignorés ; 2 tests adaptés : regroupement des catégories + clic catégorie/réglage avec ciblage headless) ; validation visuelle à faire par l'utilisateur.

### Dashboard : menu à deux niveaux à gauche (2026-12-25, 0.3.33)
- **Catégories puis pages** : le menu de gauche devient un rail principal (Desktop, Appearance, Plugins, System) et un petit sous-menu accolé qui liste les pages de la catégorie active — fini la longue colonne unique où les pages se mélangeaient.
- **Desktop** : Dashboard, Containers, Desk Settings. **Appearance** : Themes Manager, Defaults. **Plugins** : Plugins Manager, Dynamic Island, Macros, Ambient Scene. **System** : Snapshots, App Settings.
- **Recherche globale conservée** : la barre reste en haut du sous-menu et affiche toujours les résultats de toutes les pages ; cliquer une catégorie vide la recherche et ouvre sa première page visible. Les pages de plugin désactivé restent masquées.
- **Restart Palisades** reste en bas du sous-menu ; les libellés FR/EN sont conservés (nouvelles entrées Plugins / Système). Largeur mini de la fenêtre portée à 950 px pour garder le Dashboard confortable.
- Version 0.3.33 ; 160 tests verts (+ 2 ignorés), dont 2 nouveaux tests (regroupement des pages + clic catégorie/sous-page en headless) ; validation visuelle à faire par l'utilisateur.

### RAM : fin de la fuite de threads SMTC + icones plus legeres (2026-12-25, 0.3.32)
- **Fuite SMTC corrigee** : quand le service Windows Media (SMTC) ne repond pas, l'ancienne boucle annulait puis relancait `RequestAsync` toutes les ~3,5 s ; chaque tentative laissait un thread WinRT/RPC bloque cote processus (mesure : 789 threads dont 769 en LpcReply, 4463 handles, +82 Mo WS / +190 Mo prives en ~45 min). Le worker garde maintenant une seule operation en vol, l'attend sans polling (`pollster::block_on`) et ne retente qu'en cas d'echec immediat avec backoff 2->60 s ; plus de nouveaux threads ni de log "timeout, retry" toutes les 15 s.
- **Icones** : taille max d'extraction 128 -> 96 px (icones affichees 52 px en config, jusqu'a 72 px ; ~44 % de pixels en moins par icone, mipmaps compris), sans changement visuel a l'echelle 100/125 %.
- Version 0.3.32 ; 158 tests verts (+ 2 ignores), release relancee : WS ~274 Mo / prive ~393 Mo / 23 threads / 532 handles au repos apres 1 min (avant : 360 Mo / 594 Mo / 789 threads / 4463 handles).

### Win+D / Show Desktop ne masque plus l'overlay (2026-12-25, 0.3.31)
- **Overlay visible apres Win+D** : le bureau (Progman/WorkerW) etait remonte au-dessus des fenetres et l'overlay etait renvoye en HWND_BOTTOM, donc masque derriere le fond d'ecran. L'overlay est desormais replace juste au-dessus de la fenetre du bureau (sous les fenetres normales et la barre des taches), avec l'Ambient Overlay garde juste derriere lui.
- **Reaction immediate** : ecoute WinEvent du changement de fenetre au premier plan (aucun polling ajoute, housekeeping 2 s inchange) pour replacer l'overlay des que Win+D remonte le bureau ; meme correction appliquee au focus clavier, au redimensionnement, a la restauration et au housekeeping.
- Si l'Ambient Overlay a ete minimise, il est restaure et son sous-classement anti-minimisation est installe des sa creation.
- Version 0.3.31 ; 158 tests verts (+ 2 tests reels ignores), release buildee et relancee ; Win+D teste en runtime : overlay reste visible.

### Caractères spéciaux réparés dans les raccourcis et configs (2026-12-25, 0.3.30)
- **Noms et chemins mojibake réparés** : les anciennes configs .NET et les raccourcis écrits par des outils tiers contenaient des caractères spéciaux abîmés par des conversions UTF-8 → Windows-1252 répétées (ex. [HÎ›P] / [HÃŽâ€ºP] au lieu de [HΛP], cafÃ© au lieu de café). Palisades détecte ces chaînes et les décode couche par couche jusqu'au texte d'origine, sans jamais toucher un accent, un grec ou un emoji déjà correct.
- Appliqué à l'affichage des raccourcis (Item::display_name), aux icônes du bureau scannées, aux dépôts de fichiers, au renommage initial et au chargement/import de config (noms des conteneurs, raccourcis, snapshots). Les chemins ne sont remplacés que si la couche décodée correspond à un fichier réellement présent ; sinon le chemin brut est conservé.
- Version 0.3.30 ; 158 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Correctif clic sur le bureau vide avec Ambient Scene (2026-12-25, 0.3.29)
- **Raccourcis/conteneurs qui disparaissent au clic sur le bureau vide en Ambient Scene** : chaque clic donnait le focus clavier à l'overlay en le renvoyant au fond de l'ordre des fenêtres, ce qui le faisait passer DERRIÈRE la fenêtre opaque de l'Ambient ; celle-ci recouvrait alors les raccourcis et avalait les clics jusqu'au prochain rafraîchissement. L'Ambient est maintenant replacé juste derrière l'overlay dans la même opération : l'overlay reste au-dessus en permanence.
- Au passage, le calcul du rectangle de la fenêtre Ambient (remontée d'1 px du correctif 0.3.28) utilise correctement window_rect en (x, y, largeur, hauteur) : plus de réelignement inutile de la fenêtre.
- Version 0.3.29 ; 155 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Correctif barre blanche 1 px en haut de l'Ambient Scene (2026-12-25, 0.3.28)
- **Barre blanche en haut de l'écran avec Ambient Scene** : en cible Overlay opaque, la fenêtre dédiée de l'Ambient est décalée de 1 px vers le haut (même bord bas) pour que sa zone client couvre la première rangée de l'écran ; la rangée 0 n'est plus une bande claire non peinte. L'overlay et les conteneurs restent au-dessus, la marge de 1 px en bas est conservée.
- Version 0.3.28 ; 155 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Retour arrière Ambient Scene (2026-12-23, 0.3.27)
- **Ambient Scene revient au rendu de la 0.3.25** : le rendu logiciel basse résolution avec fenêtre source GDI et thumbnail DWM (0.3.26) est retiré. La scène opaque en cible Overlay repasse par le viewport différé dédié et le throttle d'inactivité (30 FPS actif, 10 FPS après 60 s, ~2,2 % de GPU 3D sur Rain 2), et les cas texte / carte Now Playing / fond transparent restent dans l'overlay.
- Version 0.3.27 ; 155 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Ambient opaque indépendant de l'overlay et cadence réduite à l'inactivité (2026-12-23, 0.3.25)
- **GPU Ambient réduit** : en cible Overlay avec un fond opaque et sans carte Now Playing, la scène n'est plus redessinée en continu dans la grande fenêtre transparente de l'overlay. Elle vit dans sa propre fenêtre opaque dédiée, calée juste derrière l'overlay : les conteneurs, icônes, gadgets et l'Island restent affichés par-dessus. L'overlay ne se rafraîchit plus 30 fois par seconde : sur la config réelle (Rain 2, 30 FPS), le compteur GPU Engine 3D passe d'environ 3,1-3,3 % à environ 2,2 %, et le CPU de 0,32 à 0,04-0,05 cœur.
- **Veille d'inactivité** : après 60 s sans clavier/souris, l'animation Ambient redescend à 10 FPS (environ 0,8 % de GPU 3D au lieu de 2,2 %) ; elle reprend sa cadence dès la prochaine entrée. Les cas fond transparent et carte Now Playing dans la scène gardent le rendu dans l'overlay (transparence et clics sur la carte).
- Version 0.3.25 ; 155 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Drag & drop depuis l'Explorateur et GPU Ambient réduit (2026-12-23, 0.3.24)
- **Glisser-déposer externe** : on peut maintenant glisser des fichiers et dossiers depuis l'Explorateur (ou une autre app) sur l'overlay : ils sont ajoutés au conteneur sous le curseur (ou au panneau Android ouvert), sinon au premier conteneur visible. Un Folder Portal reçoit une vraie copie des fichiers dans son dossier ; les doublons sont ignorés.
- **GPU Ambient réduit** : cadence plafonnée à 30 FPS (les anciennes sauvegardes à 240/60 sont ramenées à 30, réglage 10–30, fondu à la même cadence), MSAA 4x retiré, et scène allégée (2 blobs par nuage au lieu de 3, moins de bancs de nuages, pluie/éclaboussures/reflets réduits). Mesure sur la config réelle (Rain 2) : compteur GPU Engine 3D passé d'environ 8 % à environ 3 % (10 % chez l'utilisateur), CPU ~0,43 → ~0,23 cœur.
- Version 0.3.24 ; 153 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Dialogue Export/Import, widgets masquables et GPU Ambient reduit (2026-12-22, 0.3.23)
- **Export / Import selectif dans un menu** : les boutons Export/Import JSON ouvrent maintenant une fen�tre d�di�e (chemin, cases � cocher, Tout/Aucun, Exporter/Importer, Annuler) au lieu d'afficher les cases dans la page. La liste reste g�n�r�e automatiquement depuis la config.
- **Masquer aussi les widgets** : nouvelle option dans Desk Settings � Also hide widgets (gadgets, Dynamic Island, Now Playing bar) �. Quand elle est active, masquer les conteneurs/raccourcis (double-clic, menu ou switch) masque aussi les gadgets, l'Island, la barre Now Playing et les favoris Football ; les widgets restent en place et reviennent d�s qu'on r�affiche le bureau.
- **Ambient Scene moins gourmand en GPU** : cadence plafonn�e � 60 FPS (les anciennes sauvegardes � 240 sont ramen�es � 60, r�glage 10-60), nuages simplifi�s (3 blobs au lieu de 5, moins de bancs et de segments), halos en 2 anneaux au lieu de 3 et pluie all�g�e (258 gouttes au lieu de 380). Le rendu est conserv� visuellement avec beaucoup moins de surcharge de transparence.
- Version 0.3.23 ; 150 tests verts (+ 2 tests r�els ignor�s), release build�e et relanc�e.

### Fondu en transition, planning dans sa carte, touche Windows et export/import selectif automatique (2026-12-22, 0.3.22)
- **Ambient Scene** : le planning horaire et le fondu sont maintenant dans une carte d�di�e � Ambient Schedule � sur la m�me page, s�par�e des r�glages de sc�ne.
- **Fondu en transition** : lors d'un changement de sc�ne, l'ancienne reste affich�e dessous pendant que la nouvelle appara�t progressivement par-dessus (plus de disparition puis r�apparition). Vers/depuis None, la sc�ne s'efface ou appara�t progressivement.
- **Touche Windows dans les macros** : Win est d�sormais bien enregistr�e (ex. Win+K, Shift+Win+S) via le hook clavier et la capture de secours egui ; appuyer sur Win seul ne termine plus la capture.
- **Export / import s�lectif** : dans Backup & Administration, des cases � cocher permettent de choisir les sections � exporter et celles � importer d'un fichier (conteneurs, gadgets, macros, Discord, r�glages champ par champ group�s par th�me, d�fauts, snapshots, ic�nes du bureau...). L'import ne modifie que les sections coch�es. La liste des cases est g�n�r�e automatiquement depuis le JSON de configuration : tout nouveau r�glage ou nouvelle section appara�t sans code suppl�mentaire, et tout reste exportable.
- Version 0.3.22 ; 147 tests verts (+ 2 tests r�els ignor�s), release build�e et relanc�e.

### Macros texte, scenes Ambient personnalisees, planning horaire par creneaux et fondu (2026-12-22, 0.3.21)
- **Macros - coller du texte** : nouvel action � Text to paste � dans Macros. Le texte (multiligne, accents, retours a la ligne) est tap� dans la fen�tre active via `SendInput` Unicode dans un thread d�di�, sans �craser le presse-papiers. Champ de texte multiligne d�di� dans la page Macros.
- **Sc�nes Ambient personnalis�es** : dans Ambient Scene, � Create from current scene � capture la sc�ne en cours (base + couleurs et r�glages) dans une nouvelle sc�ne modifiable (nom, sc�ne de base, couleur de fond/opacit�, teinte, couleur secondaire, intensit�, vitesse, vent, nuages, �toiles, fond transparent, rubans d'aurore, vignette, zone d'effet). On peut ainsi avoir deux m�mes sc�nes avec des couleurs diff�rentes, les utiliser, les dupliquer ou les supprimer ; elles apparaissent aussi dans le menu clic droit du bureau et dans le planning.
- **Planning Ambient par cr�neaux** : le planning ne se limite plus � une plage : on ajoute autant de cr�neaux que voulu (heure HH:MM + sc�ne int�gr�e, sc�ne personnalis�e ou � None � pour masquer). Le dernier cr�neau avant l'heure actuelle s'applique, y compris la nuit. Aper�u � Active now � dans la page, migration automatique de l'ancien r�glage d�but/fin.
- **Fondu entre sc�nes** : r�glage � Fade between scenes (seconds) � (0 = instantan�, d�faut 1,5 s). Lors d'un changement (planning, s�lection ou passage �/depuis None), l'ancienne sc�ne s'efface puis la nouvelle appara�t en douceur, en overlay comme en plein �cran.
- Version 0.3.21 ; 146 tests verts (+ 2 tests r�els ignor�s), release build�e et relanc�e.

### Macros Fn/Menu/souris + retour configurable, Ambient sous les raccourcis/vignette lisse, bascule bureau et plage horaire (2026-12-22, 0.3.20)
- **Macros - touches Fn, Menu et souris** : le hook clavier/souris capture d�sormais Fn (codes VK non standard utilis�s par certains claviers, ou touche seule via le fallback egui), la touche Menu/Apps et les boutons de souris (gauche, droit, milieu, Mouse 4/5), seuls ou combin�s avec Ctrl/Alt/Shift/Win (ex. `Ctrl+Mouse4`). Le d�clenchement utilise les m�mes jetons dans les raccourcis de conteneurs et les macros.
- **Notifications et son de macro configurables** : quand une macro s'ex�cute, une bulle Windows affiche le nom de la macro, son raccourci et ce qu'elle lance, et un son syst�me est jou�. Deux interrupteurs dans Macros (Show macro notifications / Play a sound when a macro runs) permettent de les couper ind�pendamment. Traitement hors thread UI via un worker d�di�.
- **Ambient Scene derri�re le bureau** : les raccourcis du bureau et les tuiles Android repassent au-dessus de la sc�ne Ambient en cible Overlay. La vignette est maintenant un d�grad� radial lisse en un seul mesh (plus d'anneaux ni de paliers visibles).
- **Masquer/afficher les conteneurs et raccourcis du bureau** : double-clic sur le bureau vide avec le bouton choisi (gauche par d�faut, milieu, Mouse 4/5 ou molette haut/bas) masque ou r�affiche conteneurs, tuiles Android et raccourcis. R�glage dans Desk Settings + entr�e dans le menu clic droit du bureau (la Dynamic Island et les gadgets restent visibles).
- **Ambient Scene programmable par heure** : dans Ambient Scene, activer Time schedule puis indiquer une plage From/To (HH:MM, passage de minuit g�r�, ex. 20:00 � 07:00). Hors plage la sc�ne est masqu�e en overlay comme en plein �cran ; la v�rification se rafra�chit chaque minute.
- Version 0.3.20 ; 146 tests verts (+ 2 tests r�els ignor�s), release build�e et relanc�e.

### Menus/sous-menus, renommage des curtains, Thunderstorm 2 et lissage MSAA (2026-12-22, 0.3.19)
- **Menus clic droit** : les sous-menus (ex. Ambient Scene) ne restent plus ouverts en permanence : leur état est oublié quand le menu n'est plus affiché, et ils se referment dès que le pointeur quitte le panneau parent et le sous-menu. Plus de liste de scènes qui réapparaît ouverte à chaque clic droit.
- **Renommage des conteneurs en rideau (collés au bord)** : double-clic sur la bande latérale (curtain gauche/droite) ouvre un champ de renommage flottant à côté de la bande (Entrée valide, Échap annule), et l'entrée « Rename » est ajoutée au menu clic droit des conteneurs. Plus besoin de passer par Edit Properties.
- **Nouvelle scène Thunderstorm 2** : orage réaliste avec ciel d'orage, 3 couches de nuages volumiques, rideaux de pluie et 4 plans de gouttes, éclairs ramifiés (3 branches secondaires), double flash nuageux, ombre/reflets au sol ; compatible fond d'écran transparent et options de scène.
- **Lissage (anti-aliasing)** : MSAA 4x activé sur le contexte de rendu (bords des rubans d'aurore, pluie et formes douces) et aurore portée à 96 segments.
- **Macros** : capture AltGr terminée dès le relâchement des touches finales même si un relâchement de modificateur synthétique manque ; ouverture des URL fiabilisée (`ShellExecuteW`, repli `cmd start`, puis `rundll32`).
- Version 0.3.19 ; 143 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Macros AltGr, Rain 2 hyper réaliste, fond d'écran transparent, 240 FPS et rendu lissé (2026-12-22, 0.3.18)
- **Macros** : relâchement d'AltGr correctement apparié (VK génériques/non étendus) et nettoyage des touches fantômes (début/fin de capture + vérification `GetAsyncKeyState` quand un keyup est perdu) : les raccourcis F8, Espace, Alt+X et combinaisons se déclenchent de nouveau après une capture. Testé en runtime sur la release (F8/!/:/Alt+X).
- **Rendu Ambient lissé** : dégradés verticaux en un seul mesh et halos/nuages en disques radiaux progressifs (fini les bandes et anneaux visibles/« pixels »), aurore à 64 segments.
- **Nouvelle scène Rain 2** : ciel d'orage, nuages volumiques multicouches (sombre dessous, crête éclairée), rideaux de pluie, pluie sur 4 plans de profondeur, éclaboussures et sol mouillé avec reflets.
- **Rain sur le fond d'écran** : interrupteur « Transparent background (keep wallpaper) » dans Ambient Scene pour laisser le fond d'écran Windows visible sous la pluie/les effets (cible Overlay).
- **Animation FPS jusqu'à 240** : réglage 10–240 FPS et cadence de repaint en microsecondes (plafond 60 FPS supprimé).
- Version 0.3.18 ; 142 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Ponctuation des macros (AZERTY/QWERTY), aurore en rubans, scenes personnalisables et FPS (2026-12-22, 0.3.17)
- **Macros — touches `:`, `!`, `;` et symboles** : les jetons des touches de ponctuation suivent désormais la disposition clavier active (AZERTY/QWERTY via `VkKeyScanW`) au lieu des noms US codés en dur. `:` et `!` s'enregistrent et se déclenchent comme `;` ; les caractères saisis dans le champ Trigger sont résolus vers la bonne touche physique (Shift implicite compris), et les VK inconnus ne sont plus ignorés. Le fallback egui couvre aussi Colon, Exclamationmark, Questionmark et Asterisk. Les macros URL sont lancées dans un processus séparé (`rundll32 url.dll,FileProtocolHandler`, fallback `ShellExecuteW`).
- **Aurore boréale** : refaite en rubans fluides (mesh dégradé sans colonnes verticales), avec ourlet lumineux et halo ; plusieurs rideaux (1 à 5) superposés aux couleurs teinte + couleur secondaire.
- **Macros en plein écran (anime/jeu)** : le mode Performance qui suspend Palisades quand une app plein écran a le focus n'empêche plus les raccourcis/macros de se déclencher. Les déclencheurs sont traités avant la suspension, le hook clavier réveille la fenêtre hôte (l'overlay étant masqué) et la sortie du plein écran est revérifiée toutes les 2 s.
- **Scènes plus personnalisables** : couleur secondaire, interrupteur « Show clouds » (pluie/orage/brouillard), interrupteur « Show stars » (aurore/champ d'étoiles), nombre de rubans d'aurore et cadence d'animation réglable (10–60 FPS, défaut 30) pour limiter la charge GPU ; rendu de l'aurore allégé (un mesh par rideau).
- Version 0.3.17 ; 140 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Macros capture fiabilisee, Ambient Scene plus realiste et independante du plugin, multi-ecrans (2026-12-22, 0.3.16)
- **Capture des raccourcis / macros** : les touches du hook clavier sont appariées par identité physique (scan code + étendu) au lieu du seul jeton : un keydown/keyup rapporté avec un VK générique ou spécifique différent ne laisse plus de touche bloquée ; Échap annule dès l'appui ; plus aucune écriture de log dans le callback du hook. En secours, le dashboard capture aussi les touches directement via egui (Ctrl/Alt/Shift/Win, AltGr, touches multiples, touche seule, Échap), et le champ Trigger n'est plus éditable pendant la capture (fini les caractères tapés dans le champ).
- **Ambient Scene** : la page Ambient Scene et le menu clic droit ne coupent plus le plugin : nouvel interrupteur `ambient_scene_enabled` (« Disable Ambient Scene ») qui masque uniquement la scène, le plugin reste actif et sa page reste accessible. Plugins Manager reste le seul endroit pour désactiver le plugin.
- **Rendu Ambient plus réaliste** : ciel dégradé, aurore en rideaux multicouches avec ourlet lumineux et étoiles, pluie/orage avec bancs de nuages, éclairs ramifiés et reflets au sol, brouillard volumique, neige sur 3 profondeurs, voie lactée et étoiles filantes, braises avec traînées et halo.
- **Multi-écrans** : l'overlay couvre désormais tout le bureau virtuel (union de tous les moniteurs) ; containers, gadgets et icônes peuvent être placés/déplacés sur n'importe quel écran ; aimant sur les bords de chaque moniteur (écrans adjacents) ; positions mémorisées par signature multi-écrans ; Island, barre Now Playing, Radio et Football restent sur le moniteur principal. L'overlay sur le second écran corrige aussi l'affichage du bureau Windows après fermeture d'Ambient plein écran.
- Version 0.3.16 ; 139 tests verts (+ 2 tests réels ignorés), release buildée et relancée.

### Correctifs hook clavier, SMTC, Ambient plein écran et menus plugins (2026-12-22, 0.3.15)
- **Hook clavier / macros** : l'état des touches tenues est indexé par jeton canonique (et non par code VK), car Windows peut envoyer un keydown spécifique (`VK_LCONTROL`) puis un keyup générique (`VK_CONTROL`) : l'ancien code gardait une touche fantôme et la capture ne se terminait jamais. La capture suit désormais ses propres touches enfoncées (`down_tokens`) : elle se termine dès que les touches de la session sont relâchées, même si une touche était restée « tenue » avant. Les raccourcis (macros et conteneurs) redéclenchent correctement après relâchement. Tests headless du vrai hook (F24, combinaisons, mismatch keyup) ajoutés/ignorés.
- **Médias Windows (SMTC)** : `GlobalSystemMediaTransportControlsSessionManager::RequestAsync()` peut rester bloqué indéfiniment côté Windows (le worker restait figé pour toute la session). Le worker initialise WinRT (MTA), attend la complétion avec timeout 1,5 s puis réessaie toutes les 2 s (log « smtc manager timeout, retry »), met à jour la progression pendant la lecture et envoie un état vide quand plus aucune session n'existe.
- **Ambient Scene** : fermer la fenêtre plein écran (Échap ou X) ne désactive plus le plugin ; la page reste accessible dans la sidebar et un bouton « Show fullscreen now » la rouvre (ou relancer le plugin / changer la cible).
- **Menus clic droit** : le sous-menu Ambient Scene et Ambient Settings ne s'affichent que si le plugin Ambient est activé ; le sous-menu Widgets ne liste que les gadgets dont le plugin est actif ; la barre Now Playing n'est affichée que si le plugin Now Playing est actif.
- Version 0.3.15 ; 134 tests verts, release buildée et relancée.

### Onglets plugins masqués, triggers clavier complets, plugin Ambient et Now Playing 2026 (2026-12-22, 0.3.14)
- **Onglets de plugins** : Dynamic Island, Macros et la nouvelle page Ambient Scene n'apparaissent dans la barre latérale que lorsque leur plugin est activé. La recherche globale ignore les pages masquées et si la page courante est masquée, le Dashboard revient sur Plugins Manager.
- **Triggers clavier complets** : hook clavier bas niveau global (`WH_KEYBOARD_LL` sur thread dédié, sans bloquer les touches) ; l'enregistrement capture toutes les touches jusqu'au relâchement complet : combinaisons avec Ctrl/Alt/Shift/Win, AltGr, deux touches ou plus sans modificateur (ex. J+K), sous-séquence d'une combinaison, ou touche seule (ex. F9). Échap annule. Les raccourcis de conteneurs et les macros utilisent le même format normalisé.
- **Macros CMD / PowerShell** : une action « Command » propose désormais le choix du shell (CMD ou PowerShell, encodage UTF-16LE `-EncodedCommand` pour préserver guillemets et accents), y compris en mode administrateur.
- **Themes Manager** : « Apply to Checked Containers » affiche un statut de confirmation, rafraîchit immédiatement l'overlay, et exclut les conteneurs en mode Curtain de la liste cochable et de l'application (leur style de rideau n'est plus écrasé).
- **Plugin Ambient Scene** (désactivé par défaut) : scènes procédurales animées — Pluie, Orage, Brouillard, Aurore boréale, Neige, Champ d'étoiles, Braises — avec couleur de fond/opacité, intensité, vitesse, vent, teinte, vignette et zone d'effet en % de l'écran. Textes ambiants libres (contenu, position X/Y %, taille, police Semibold/Regulier/Light/Monospace, couleur, opacité, ombre, majuscules). Carte Now Playing en verre (pochette, titre/artiste, progression cliquable, précédent/lecture/suivant) placée où l'on veut avec largeur/opacité. Cible au choix : fond de l'overlay bureau (derrière les conteneurs) ou fenêtre plein écran sur le moniteur choisi (Échap ou bouton X pour fermer). Chaque scène est aussi accessible par clic droit sur le bureau vide (sous-menu Ambient Scene, activer/désactiver, réglages).
- **Now Playing 2026** : barre des tâches entièrement repeinte (capsule verre avec ombre/reflet/liseré accent, pochette arrondie avec halo, titre/artiste, chip d'application, barre de progression fine avec point lumineux et seek cliquable/glissable, boutons précédent/lecture/suivant vectoriels avec survol et halo, poignée et fermeture dessinées). Widgets overlay (Classic, Compact, Fluent, Taskbar, TaskbarSlim) modernisés : carte verre, reflet et filet accent, pochettes arrondies stylisées avec initiale, barre de progression lumineuse et seek, contrôles circulaires avec halo.
- Traductions FR ajoutées pour les nouvelles chaînes (Macros, Ambient, Now Playing).
- Version 0.3.14 ; 132 tests verts, release buildée et relancée.

### Plugin Macro, Dynamic Island en plugin, masquage plein écran et tracé direct (2026-12-22, 0.3.13)
- **Barre des tâches au 1er clic** : quand le bureau était seul au premier plan, cliquer l'overlay le passait au premier plan et Windows retirait le mode « toujours au-dessus » de la barre des tâches ; l'overlay recouvrait alors la taskbar et avalait le clic suivant (il fallait recliquer). L'overlay est désormais 1 px plus court que l'écran (Shell ne le détecte plus comme plein écran et garde la taskbar au-dessus) et reste systématiquement en bas du z-order (`HWND_BOTTOM`), y compris quand le Dashboard Palisades a le focus.
- **Plugin Macro** (désactivé par défaut) : nouvelle page Macros dans la barre latérale pour ajouter des macros, enregistrer un raccourci clavier (combinaison ou touche seule type F9) et lancer une application, un raccourci/fichier, un dossier, une URL ou une commande (avec option administrateur). Les raccourcis ne sont enregistrés que quand le plugin est activé.
- **Dynamic Island** : devient un plugin dans Plugins Manager, désactivé par défaut ; l'activer dans Plugins Manager ou via « Show Dynamic Island on desktop » l'affiche. Elle se masque désormais en plein écran sans être obligatoirement épinglée, tout en laissant Palisades lancé ; le mode Performance « Pause » reste disponible pour tout suspendre.
- **Sélection bureau** : un clic gauche hors du menu de création le ferme immédiatement et démarre un nouveau tracé/une sélection dans la même pression, sans clic mort.
- **Fiabilité tests** : les zones de clic de l'overlay utilisent la position du pointeur egui (comportement runtime inchangé, tests headless déterministes).
- Version 0.3.13 ; 125 tests verts, release buildée et relancée (correctif barre des tâches validé en runtime).

### Traductions FR/EN de l'interface, copier/couper/coller sur l'overlay et drop dans les curtains (2026-12-22, 0.3.12)
- **Langue** : l'interface se traduit réellement en français quand Language = Français (dictionnaires .NET + compléments Rust), bascule immédiate ; l'anglais reste le défaut.
- **Ctrl+C / Ctrl+X / Ctrl+V sur l'overlay** : copier/couper les raccourcis sélectionnés (y compris multi-sélection) vers le presse-papiers Windows, coller des éléments ou des fichiers dans un conteneur, copier/couper les icônes du bureau.
- **Curtain** : dépôt (drag & drop) et collage de raccourcis/dossiers dans un conteneur curtain ouvert ou fermé, avec la géométrie réelle du conteneur.
- Version 0.3.12 ; 123 tests verts, release buildée et relancée.

### Search all ramène directement au résultat et README vitrine (2026-12-21, 0.3.11)
- **Search all (sidebar)** : le scroll cible d'abord la carte (rect connu même hors écran) puis affiné sur le réglage exact ; les widgets hors viewport n'étant pas peints par egui, la surbrillance seule ne déclenchait plus le scroll. Scroll instantané et répété jusqu'à visibilité réelle, avec la même surbrillance animée.
- **README** : réécrit en anglais sur le modèle du README .NET (badges, hero, tableau des fonctionnalités, sections Containers / Radio / Football / Now Playing / Dynamic Island / Dashboard, quick start, build, crédits, star history), avec les médias du dépôt principal.
- Version 0.3.11 ; 121 tests verts, release buildée et relancée.

### Search all avec surbrillance, dégradés des thèmes XAML et bouton GitHub Discord (2026-12-21, 0.3.10)
- **Search all (sidebar)** : cliquer sur un résultat navigue vers la page et met le réglage exact en surbrillance avec scroll animé, comme la recherche de la page courante.
- **Themes Manager** : l'aperçu et l'application des thèmes XAML prennent en compte le dégradé (couleur de fin, angle, activation en-tête/corps). « Create theme from container » enregistre désormais le dégradé dans le fichier XAML ; un ancien thème sans dégradé s'affiche et s'applique sans dégradé.
- **Discord Rich Presence** : bouton « GitHub » vers https://github.com/Walkoud/Palisades activé par défaut ; les configs existantes sans bouton reçoivent ce bouton une seule fois.
- Version 0.3.10 ; 120 tests verts, release buildée et relancée.

### Themes Manager : aperçu Defaults, thème dans Defaults et application par conteneurs cochés (2026-12-21, 0.3.9)
- **Themes Manager** : l'aperçu utilise le même rendu que la page Defaults (carte conteneur avec en-tête, couleurs, coins, icônes) ; un thème XAML personnalisé n'est plus appliqué automatiquement à tous les conteneurs au clic.
- **Application sélective** : liste de conteneurs à cocher avec boutons « Check all » / « Uncheck all » et bouton « Apply to Checked Containers (N) » pour appliquer le thème sélectionné aux seuls conteneurs cochés.
- **Defaults** : sélecteur « Theme » dans Default Colors pour appliquer un thème prédéfini ou XAML personnalisé au défaut du type sélectionné.
- Version 0.3.9 ; 117 tests verts, release buildée et relancée.

### Défauts par type de conteneur et aperçu dans Defaults (2026-12-21, 0.3.8)
- **Snapshots** : l'aperçu agrandi ne se referme plus instantanément à l'ouverture (le clic d'ouverture était relu comme clic de fermeture dans la même frame).
- **Defaults** : sélecteur du type ciblé (Standard Container, Android Folder, SVG Button Container, Folder Portal) ; chaque type conserve ses propres défauts (`type_defaults`) utilisés à la création, au Reset to Defaults, Save Defaults et Set as default. Aperçu schématique en direct du défaut sélectionné et bouton « Use as default » pour reprendre les réglages d'un conteneur existant sans ses raccourcis.
- Version 0.3.8 ; 117 tests verts, release buildée et relancée.

### Discord : statut « Écoute <Titre> • <Artiste> » sans Palisades (2026-12-21, 0.3.7)
- **Discord Rich Presence** : Discord retire le champ `name` en RPC local et affiche le nom de l'application (« Palisades ») dans la ligne « Écoute … ». L'activité envoie désormais `status_display_type = 2` (Details) avec `details` = « Titre • Artiste » : la ligne de statut affiche le morceau et l'artiste, la carte garde le titre/artiste, la cover et le timer. Les textes d'infobulle (`large_text`/`small_text`) n'affichent plus « Palisades » ; en pause, `state` = « ⏸ Paused • Artiste ». Mode privé : « Watching » / « Listening to music » ; idle : « No music playing ».
- Version 0.3.7 ; 117 tests verts.

### View mode Details + Date et Discord Rich Presence complet (2026-12-21, 0.3.6)
- **View mode « Details + Date »** : nouveau mode de vue dans le menu hamburger (conteneurs classiques et panneau Android) affichant l'icône, le nom et la date de modification de chaque élément (date mise en cache ; « Link » pour les URLs).
- **Discord Rich Presence** : alignement sur l'ancien .NET : `name` = titre (en-tête « Listening to {titre} » / « Watching {titre} »), `details` = titre, `state` = artiste (ou « ⏸ Paused • artiste »), cover dynamique en URL https brute résolue en arrière-plan (iTunes Search pour la musique, recherche YouTube/Piped et miniature i.ytimg.com pour les navigateurs), `large_text` « Palisades - app », mode privé, idle, boutons http(s), timer calé sur la position, et `activity: null` quand rien ne doit être affiché. Reconnexion automatique toutes les 20 s si Discord n'était pas lancé. Nouveau réglage `show_cover` (Show cover art) activé par défaut.
- Version 0.3.6 ; 117 tests verts.

### Menu hamburger ancré et types Discord Listening/Watching (2026-12-21, 0.3.5)
- **Menu hamburger** : le menu s'ancre à sa position d'ouverture (`hamburger_menu_pos`) au lieu de suivre le header du conteneur ; il ne descend plus quand un conteneur/curtain se ferme pendant qu'il est affiché. Les curtains restent ouverts tant que leur menu est ouvert.
- **Discord Rich Presence** : le champ `type` de `SET_ACTIVITY` est désormais envoyé selon le média : `Listening` (2) pour les apps musicales (Spotify, Apple Music, Deezer, Tidal, YouTube Music, etc.) et les morceaux avec artiste ; `Watching` (3) pour les navigateurs (hors service musical), applis vidéo/streaming et médias sans artiste. L'ancien Palisades .NET envoyait toujours `type = 2` (Listening), y compris en mode privé.
- Version 0.3.5 ; 114 tests verts.

### Correctif menus : sous-menus imbriqués et conteneurs auto-hide (2026-12-21, 0.3.4)
- **Sous-menus imbriqués** : un sous-menu ouvert ne se referme plus quand le curseur quitte le panneau parent pour atteindre un sous-menu plus profond (ex. hamburger > Display > Filter > Programs) ; il ne change/ferme que lorsqu'un autre item du menu est survolé, et le rectangle total du menu couvre tous les niveaux ouverts.
- **Auto-hide** : un conteneur (ou dossier Android) dont le menu hamburger est ouvert reste déployé et ne déclenche plus son auto-hide tant que le menu est affiché ; un clic dans les sous-menus du panneau Android ne referme plus le panneau.
- Version 0.3.4 ; 111 tests verts.

### Correctif clavier : fin des touches bloquées W+D (2026-12-21, 0.3.3)
- **Hook clavier global supprimé** : le `WH_KEYBOARD_LL` qui interceptait Win+D est retiré (il avalait des événements de touche et laissait D/W enfoncés). Win+D redevient natif ; l'overlay reste protégé de la minimisation par son sous-classement WndProc.
- Version 0.3.3 ; 109 tests verts.

### Drag and drop dossiers/raccourcis, ligues Football et copie de réglages entre conteneurs (2026-12-21, 0.3.2)
- **Drag and drop** : glisser des icônes du bureau (fichiers, dossiers, raccourcis) sur un dossier du bureau, un conteneur Folder Portal, un Android Folder ou la Corbeille ; glisser des raccourcis d'un conteneur vers un dossier, un autre conteneur ou la Corbeille ; les fichiers/dossiers réels sont déplacés (`SHFileOperation`), les raccourcis créés dans le dossier d'accueil.
- **Football** : l'import `.NET` ne recopie plus `Leagues` (abonnements par défaut du widget) dans les ligues suivies ; seules les entrées `Teams` de type ligue sont des favoris de ligue. Migration unique qui purge la liste suivie si elle avait été recopiée telle quelle depuis `Leagues`.
- **Conteneurs** : dans Edit Properties, sélecteur « Copy settings from » + bouton « Copy settings (no shortcuts) » pour appliquer les réglages d'un autre conteneur en gardant l'identité, la position, les raccourcis, le portail dossier et l'état/type du conteneur cible.
- Version 0.3.2 ; 109 tests verts.

### Performance, défauts Football, capture bureau des snapshots et export .NET (2026-12-21, 0.3.1)
- **App Settings** : carte Performance (pause plein écran + CPU/RAM) déplacée au-dessus de Updates.
- **Football** : nouveaux utilisateurs sans favoris → défauts de l'ancien .NET (`DateFormat` `daynumeric`, mêmes ligues/refresh/options).
- **Snapshots** : capture réelle du bureau en PNG dans `%LOCALAPPDATA%\Palisades\snapshots` affichée en miniature et en aperçu agrandi (repli schématique si absente) ; fichiers nettoyés à la suppression ; `ScreenshotPath` .NET importé.
- **Export config** : même format JSON PascalCase que l'ancien Palisades .NET (+ `RustConfig` pour un aller-retour Rust sans perte) ; l'import config accepte les exports .NET, l'ancien format Rust et le nouveau format.
- Version 0.3.1 ; 105 tests verts.

### App Settings footer et mise à jour automatique (2026-12-21, 0.3.0)
- **Bas de page App Settings** : carte Palisades (logo, `Version v0.3.0 · Walkoud`), boutons ronds GitHub (`github.com/Walkoud/Palisades`) et Buy Me a Coffee (`buymeacoffee.com/walkoud`), section Contributors avec avatars ronds (Walkoud, Xstoudi).
- **Mise à jour auto** : vérification des releases Rust sur GitHub au démarrage puis toutes les 6 h (et bouton `Check for updates`) dans un worker dédié ; téléchargement silencieux de `Palisades_setup.exe` dans `%TEMP%`, bouton `Restart & update to vX` (lance l'installeur en mode silencieux puis ferme l'app), fallback `Open release page`. Les releases .NET `v2.x` sont ignorées.
- **Releases Rust** : anciennes releases et tags `rust-v0.1.0`, `rust-v0.2.0`, `rust-v0.2.1` supprimés ; version portée à 0.3.0.

### Fenêtre console supprimée au lancement (2026-12-21)
- **Binaire Windows GUI** : `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` dans `src/main.rs` ; plus de terminal noir au double-clic, au raccourci ou à l'autostart (release 0.2.1).
- Version 0.2.1 : zip portable et installeur reconstruits.
- Tests : 97 verts.

### Installeur Windows et migration automatique depuis Palisades .NET (2026-12-21)
- **Installeur Inno Setup** : `Palisades_setup.exe`, installation par utilisateur dans `%LOCALAPPDATA%\Programs\Palisades`, raccourci menu Démarrer + bureau optionnel, désinstalleur, icône, entrée Uninstall propre (supprime aussi la clé Run).
- **Mise à jour depuis l'ancien .NET** : l'installeur détecte le Palisades .NET installé (HKLM/HKLM64/HKCU), arrête le processus, lance son désinstalleur en silencieux (élévation automatique si install machine-wide), nettoie le raccourci commun, installe Rust, puis réoriente l'autostart `HKCU\...\Run\Palisades` vers le nouvel exe s'il était activé. Les données `%LOCALAPPDATA%\Palisades` sont conservées.
- **Reprise des données .NET** : au premier lancement sans config Rust, import des fichiers vivants `%LOCALAPPDATA%\Palisades` (`containers.json`, `container_defaults.json`, `plugingadgets.json`, `snapshots.json`, `notes.json`, `plugins.json`) en plus des réglages Dynamic Island / widgets ; `CustomData` JSON-chaîne normalisé en objet, type de snapshot conservé, fallback sur l'export `Palisades_config_*.json`. `Settings.autostart` synchronisé avec la clé Run au démarrage.
- **Version** : 0.2.0 (dashboard et App Settings) ; le workflow de release ajoute `Palisades_setup.exe` à côté du zip portable.
- Tests : 97 verts (import live legacy) ; installeur compilé et testé en installation/désinstallation silencieuse isolée (fichiers, raccourci, clé Uninstall, autostart préservé puis restauré).

### Radio : design entièrement revu et auto-relance du flux (2026-12-20)
- **Design du widget** : icônes vectorielles dessinées (radio, loupe, lecture/pause, étoile, chevrons favoris, haut-parleur) à la place des emojis, carte now playing avec liseré accent et badge initiales/favicon, égaliseur animé pendant la lecture, bouton lecture en dégradé avec halo au survol, étoile favori dorée, pilule de statut colorée (vert lecture, ambre buffering/reconnexion, rouge erreur), puces favoris actives en accent avec défilement vertical, volume avec infobulle pourcentage.
- **Fenêtre de recherche** : coins arrondis, titre « Find stations », fermeture par croix ou Échap, champ avec focus automatique et loupe, lignes de résultat avec badge/favicon, métadonnées `pays · tags · codec débit`, étoile favori vectorielle, station en cours surlignée en accent, état vide/erreur propre. Le statut de recherche est séparé du statut de lecture (une erreur de recherche ne coupe plus l'affichage « Playing »).
- **Auto-relance** : suppression du timeout global ureq (qui coupait chaque flux après 15 s) au profit de timeouts connexion/lecture/écriture par socket. Le worker garde la station voulue et relance seul la connexion quand le flux se termine, échoue au démarrage ou gèle (aucune donnée pendant 15 s), avec backoff 1,5 s → 3 s → 5 s → 8 s → 12 s. Statut « Reconnecting… » en ambre pendant les tentatives ; pause utilisateur respectée (aucune relance en pause, reprise/relance au clic).
- Tests : 96 verts (auto-relance sur fin de flux, gel, échec initial, pause/reprise, absence de timeout global, rendu headless widget + recherche, événements).

### Dynamic Island : vrais widgets (Radio, Football, Clock, System Monitor, Post-it), portails de dossiers, options et import des r�glages .NET (2026-12-20)
- **Widgets de l'�lot** : Radio, Football, Clock, System Monitor et Post-it utilisent maintenant les m�mes vues et les m�mes options que les gadgets du bureau (avant : texte brut pour Radio/Football, Post-it sans mise en forme, r�glages custom ignor�s).
- **Portails conteneurs/dossiers dans l'�lot** : un portail affiche de nouveau le contenu du dossier (lecture via le cache portail, filtres pattern/type, styles Grid/Compact/List/Details, scroll vertical) au lieu de � No shortcuts �.
- **Options par widget sans gadget bureau** : chaque widget de l'�lot garde ses r�glages (Settings.island_widget_custom : Clock, System Monitor, Post-it, Radio, Football, Now Playing) ; le menu clic droit coche le bon �tat et l'�diteur Widget Customization du dashboard s'ouvre m�me sans gadget bureau. Sections Now Playing (layout, couleurs, options) et Radio (volume, accent, card opacity, artwork) ajout�es au dashboard.
- **Import unique des r�glages .NET** : `%LOCALAPPDATA%\Palisades\dynamic_island.json` (widgets �pingl�s dont portail dossier, hauteurs, placement Custom, PinToTaskbar, timings) et `gadget_type_defaults.json` (Radio favoris/volume/accent/artwork, Now Playing layout/couleurs, Football �quipes/ligues/refresh/date) sont import�s une fois dans la config Rust.
- **Fen�tres Radio Search et Football Follow Teams** : rendues dans des viewports d�di�s always-on-top (plus rogn�es par la taille de l'�lot). La molette sur un widget d�filant (portail, Football) fait d�filer le contenu au lieu de changer de widget.
- Tests : 90 verts.

## Non publié

### Dynamic Island : animation de transition entre widgets + toutes les têtes de widgets visibles (2026-12-20)
- **Transition entre widgets** : comme le .NET, quand on change de widget (molette, clic sur une carte), le contenu du widget fait un fondu + glissement latéral de 24 px dans le sens du scroll (durée = Expand / 2 bornée 120..260 ms, ease-out). Déclenché aussi au clic sur les cartes.
- **Têtes de widgets** : le sélecteur passe à la ligne automatiquement quand il y a beaucoup de widgets ; le dernier widget n'est plus coupé hors du panneau. L'en-tête, les contrôles et le contenu s'adaptent à la hauteur des rangées.
- Tests : 88 verts.

### Dynamic Island : molette réparée (seuil 1 cran) et menu clic droit au-dessus de l'îlot (2026-12-20)
- **Molette** : un cran de molette vaut exactement 1.0 (egui) ou 120/120 = 1.0 (hook global), or le test était `> 1.0` / `< -1.0` : un cran n'était jamais pris en compte. Seuil passé à `> 0.01` / `< -0.01`, throttle réduit à 120 ms, repaint immédiat au changement de widget.
- **Clic droit sur la Dynamic Island** : le menu est maintenant dessiné dans une fenêtre popup always-on-top dédiée (« Palisades Island Menu ») au lieu de l'overlay bureau ; il n'est plus caché derrière l'îlot. Un clic dans la zone transparente du popup ou à côté le ferme, les sous-menus (Portal settings, etc.) restent utilisables.
- Tests : 88 verts.

### Dynamic Island : tout le verre/acrylique retiré, Bottom* entièrement inversé, molette réveillée (2026-12-20)
- **Suppression complète** des options et du code Liquid Glass / Acrylic / blur / thèmes verre : plus de combos Material (îlot, Global Theme, conteneurs, Android Folder), plus de thèmes Liquid Glass/Acrylic/Aurora/Neon/Frosted, plus de capture d'écran ni de flou OS, conteneurs/gadgets/dashboard/menus/barres retrouvent leur rendu d'origine. L'îlot suit uniquement son thème (AMOLED = noir opaque).
- **Bottom Center / Bottom Left / Bottom Right** : tout est inversé comme le .NET quand l'îlot s'ouvre vers le haut : poignée de resize en haut, contenu du widget, contrôles média, en-tête du widget puis sélecteur de widgets en bas, juste au-dessus de la pastille.
- **Molette** : le hook global poste maintenant un message de réveil à l'overlay quand `WM_MOUSEWHEEL` arrive, pour consommer le scroll immédiatement (avant, la frame suivante pouvait arriver jusqu'à 2 s plus tard, d'où l'impression que la molette ne marchait pas).
- Tests : 88 verts (tests des modules verre supprimés avec le code).

### Dynamic Island : Bottom Center déplié vers le haut, molette globale, vrai verre liquide/acrylique façon Wacisland (2026-12-20)
- **Placement Bottom*** : l'îlot déplié grandit vers le haut avec la pastille (horloge, Now Playing, System Monitor…) collée en bas ; les widgets s'affichent au-dessus d'elle, comme le .NET. Même logique de drag de la poignée.
- **Molette** : le hook souris global capture aussi `WM_MOUSEWHEEL` ; le scroll change de widget même quand la fenêtre îlot n'a pas le focus (repli si l'événement egui n'arrive pas). Throttle 250 ms conservé.
- **Liquid Glass fidèle au shader Wacisland** : port CPU de `liquid_glass.hlsl` (SDF rounded/squircle, biseau `bevel_slope`, réfraction de Snell, dispersion chromatique, magnification, teinte de fond, spéculaire vertical haut/bas, rim interne double face + hairline) appliqué à une capture GDI du bureau derrière la fenêtre (fenêtre îlot exclue via `WDA_EXCLUDEFROMCAPTURE`). Texture egui rafraîchie ~10 fps, coins arrondis alpha dans le shader.
- **Acrylic fidèle** : capture du bureau + flou box 2 passes (Blur strength 4..36) + teinte thème (Opacité) + coins arrondis, au lieu du simple aplat.
- Repli sur l'ancien rendu peint en tests headless ou si la capture échoue. Tests : 92 verts (3 tests sur le port du shader : alpha/centre, spéculaire haut, flou acrylique).

### Dynamic Island : thème AMOLED de nouveau opaque (2026-12-20)
- L'îlot avait `island_material = Liquid Glass` enregistré par la build précédente, d'où l'aspect verre/acrylique même avec le thème AMOLED.
- Défaut remis à **Solid** + migration unique : `island_material` repasse à Solid au lancement (l'îlot redevient le noir AMOLED opaque d'origine). L'option Material reste dans la page Dynamic Island si tu veux le verre plus tard.
- Tests : 89 verts.

### Verre et thèmes : options ajoutées, rien d'appliqué d'office (2026-12-20)
- Migration unique : une config enregistrée avec `ui_material = Liquid Glass` par la build précédente revient à **Solid** (apparence d'origine sur conteneurs, Android Folder, gadgets, dashboard, menus et barres). L'îlot garde son verre.
- Le matériau global par défaut reste **Solid** : conteneurs, Android Folder, gadgets, dashboard, menus et barres gardent leur apparence d'origine tant que l'utilisateur ne choisit pas Acrylic ou Liquid Glass.
- Les thèmes verre (Liquid Glass, Acrylic, Aurora Glass, Neon Glass, Frosted Blur) ne changent plus le matériau automatiquement : ils s'appliquent comme les autres thèmes (couleurs seulement), le matériau se choisit à part dans Global Theme ou par conteneur / Android Folder.
- Le style Blur du backdrop Android n'impose plus le verre.
- Tests : 89 verts.

### Android Folder : thèmes verre et matériau dédiés (2026-12-20)
- **Dashboard > Containers > Android Folder Appearance** : combos **Theme** (applique aussi la couleur de fond et le dégradé du panneau/tuile) et **Material** (Inherit global / Solid / Acrylic / Liquid Glass).
- La **tuile** et le **panneau ouvert** Android suivent ce matériau (verre, reflets, réfraction, dispersion, brillance au survol) ; le style de fond **Blur** force le rendu verre même si le matériau global est Solid.
- Tests : 89 verts.

### Verre, blur et thèmes partout (2026-12-20)
- **Matériau global** (Dashboard > Desk Settings > Global Theme) : Solid / Acrylic / Liquid Glass + Glass tint, Specular, Refraction, Magnify, Blur strength. Appliqué aux **conteneurs**, **dossiers/panneaux Android**, **gadgets**, **barre Now Playing**, **dashboard** (fond, cartes), **menus contextuels** et **barre de titre**.
- **Par conteneur** (Dashboard > Containers > Colors) : combo **Theme** (tous les thèmes, y compris les nouveaux thèmes verre) et combo **Material** (Inherit global / Solid / Acrylic / Liquid Glass).
- **Nouveaux thèmes verre** : Liquid Glass, Acrylic, Aurora Glass, Neon Glass, Frosted Blur — les appliquer (Themes Manager ou combo conteneur) règle aussi le matériau.
- **Flou réel du bureau** (API Windows) sur les fenêtres dédiées : îlot, barre Now Playing, dashboard quand le matériau n'est pas Solid.
- **Effets verre** : fond peu opaque, reflet haut, ombre basse, dispersion cyan/magenta, biseau lumineux, spéculaire, point de lumière, brillance au survol.
- Tests : 89 verts (`glass_material_and_themes_apply_everywhere_headless`).

### Dynamic Island : parité complète avec l'ancien .NET + verre liquide et animations ressort (inspiré Wacisland) (2026-12-20)
- **Dashboard > Dynamic Island** : tous les réglages du .NET sont là : Show Dynamic Island, Pin in front of the taskbar, Hide pinned island in fullscreen, Expand upwards, Expand on mouse hover, Theme (10), Position (7), Length, Max width, Roundness (8..32), Opacity (20..100), Animations (Hover open, Hover close, Expand, Fade), astuce drag, liste des widgets avec Edit / ▲ / ▼ / ✕ / Height (120..700) et combo Add (y compris portails de conteneurs).
- **Dashboard** : nouvelle liste « Dynamic Island Widgets » avec retrait par ✕ et ouverture du réglage du widget ; panneau Widget Customization pour les portails de conteneurs (Display Grid/Compact/List/Details, Show labels, Icon size, Columns Auto/2..6, Spacing, Background opacity).
- **Îlot** : 7 placements (dont Custom), largeur fixe + Max width, expansion vers le haut (ou vers le bas), ancrage barre des tâches + masquage en plein écran, drag libre à la souris (ALT + drag), sélection de widget persistée, fade indépendant, portails conteneurs en 4 styles.
- **Menus clic droit** : pilule repliée (Edit Properties, Pin in front of the taskbar, Expand upwards, Expand on mouse hover), barre épinglée (Unpin Dynamic Island), widget étendu (réglages + Portal settings pour les portails, Remove from island, Edit Properties).
- **Nouveau — verre & animations (Wacisland)** : choix **Material** Solid / Acrylic / Liquid Glass. Liquid Glass = fond de verre peu opaque, flou réel du bureau via l'API Windows, reflet haut, ombre basse, dispersion chromatique cyan/magenta, biseau lumineux (Refraction), reflet spéculaire (Specular), point de lumière (Magnify), brillance au survol. Acrylic = flou dépoli + liseré. Réglages : Glass tint (0..80 %), Specular, Refraction, Magnify (1.00..1.50), Blur strength (4..36). Expand/collapse animé par ressort amorti réglable (Spring stiffness 160..460, Spring bounce 0..40, dépassement puis retour).
- Tests : 88 verts (nouveaux tests ressort avec/sans rebond, géométrie configurée largeur/Expand upwards/Custom, rendu headless Liquid Glass + portail + menu Portal settings).

### Correctifs : la recherche de page n'affiche plus les cartes conditionnelles d'un autre type de conteneur (2026-12-20)
- **Dashboard > Containers > Search this page** : avec un conteneur classique sélectionné (ex. Médias), la recherche « idle » ne propose plus la carte Android Folder Settings (ni Android Folder Appearance, ni Configure SVG Buttons) — seuls les réglages réellement affichés pour le conteneur sélectionné apparaissent dans le filtre et la navigation 1/5. Les cartes Android reviennent quand un Android Folder est sélectionné.
- Tests : 85 verts (`dashboard_current_page_search_filters_cards_headless` vérifie l'absence de la carte Android pour un conteneur classique et sa présence pour un Android Folder).

### Correctifs : sélecteur de conteneur toujours visible en haut de la page Containers (2026-12-20)
- **Dashboard > Containers** : combo **Editing container** collé en haut de la page (au-dessus de la recherche), toujours visible quand on fait défiler les cartes. On voit immédiatement quel conteneur est modifié et on peut passer à « Médias » sans remonter dans « Container Properties ».
- Tests : 85 verts.

### Correctifs : délai idle close exact et conteneur ciblé visible dans le dashboard (2026-12-20)
- **Dashboard > Containers** : les cartes « Behavior » et « Android Folder Settings » affichent maintenant **Container: \<nom\>** pour voir quel conteneur est en cours d'édition, et un champ **Exact delay** permet de saisir précisément la valeur en ms (ex. 3000) au lieu du slider approximatif.
- **Idle close** : vérifié par test headless qu'un conteneur classique avec 3000 ms reste ouvert après la sortie de la souris puis se replie une fois les 3000 ms écoulées (0 = immédiat).
- Tests : 85 verts.

### Correctifs : un conteneur Auto-close reste ouvert tant que la souris est dessus (Médias) (2026-12-20)
- **Conteneurs classiques Auto-close** : le repli après inactivité ne se déclenche plus quand la souris est encore sur le conteneur (le conteneur « Médias » s'ouvrait puis se refermait aussitôt). Tant que la souris est dessus, il reste ouvert ; dès qu'elle quitte la zone, la fermeture se déclenche après le délai (0 = immédiat). Le panneau Android Folder garde sa fermeture par inactivité.
- Tests : 85 verts (`classic_auto_hide_closes_after_idle_headless` vérifie ouverture au survol, maintien tant que la souris est dessus, repli immédiat à la sortie avec délai 0).

### Correctifs : surbrillance du réglage exact dans la recherche dashboard, idle close 0 = fermeture immédiate (2026-12-20)
- **Recherche dashboard > navigation** : le compteur **1/5, 2/5...** compte maintenant chaque réglage résultat (et non plus une carte/sous-catégorie). ◀ / ▶ défile directement sur le libellé exact du réglage et l'illumine précisément (cadre bleu pulsé autour du texte, ~2 s) au lieu de toute la carte. Si la cible est une carte conditionnelle (Android Folder Settings / Appearance, Configure SVG Buttons), le conteneur compatible est sélectionné automatiquement.
- **Idle close à 0** : le délai 0 des conteneurs classiques et du panneau Android Folder ne retombe plus sur 1000 ms : la fermeture se déclenche dès la première frame sans activité (libellé « Idle close delay (ms, 0 = instant) »).
- Tests : 85 verts (localisation du libellé exact et fermeture immédiate à délai 0 dans `classic_auto_hide_closes_after_idle_headless`, `dashboard_current_page_search_filters_cards_headless`).

### Correctifs et nouveautés : resize par bords des conteneurs, idle time close classique, recherche de page Strict + navigation 1/5 avec surbrillance (2026-12-20)
- **Resize des conteneurs classiques** : bords de 6 px comme les curtains (gauche, droite, haut, bas) + coin bas-droit ; au survol le bord s'illumine en bleu et le curseur change (↔, ↕, ⤡). Le redimensionnement est continu (plus de saut sur la grille d'icônes) et reste actif même si « Show resize handle » est désactivé ; le bord gauche/droit déplace X, le bord haut déplace Y.
- **Idle time close pour les conteneurs** : l'option des conteneurs classiques s'appelle maintenant « Auto-close when idle (or on mouse leave) » + « Idle close delay (ms, 0 = 1000) » (Behavior, Defaults et recherche). Un conteneur classique Auto-close se replie après le délai sans mouvement/clic/scroll/clavier, comme le panneau Android Folder ; le libellé Android passe à « Idle close delay (ms, 0 = 1000) ».
- **Dashboard > recherche de page** : bouton **Strict** (chaque mot doit correspondre au titre de la carte ou au libellé du réglage ; les mots-clés seuls ne suffisent plus) qui masque toutes les cartes sans rapport, y compris Snapshots / Themes Manager / Plugins Manager désormais filtrés. Boutons ◀ / ▶ avec compteur **1/5, 2/5...** pour naviguer entre les cartes résultats : scroll automatique vers la carte et surbrillance bleue animée (pulsation + fondu, ~2 s).
- Tests : 85 verts (dont `classic_auto_hide_closes_after_idle_headless`, resize par bord gauche dans `classic_container_can_be_resized_headless`, mode strict et surbrillance dans `dashboard_current_page_search_filters_cards_headless`).

### Correctifs et nouveautés : resize des conteneurs classiques, corbeille sur l'overlay, Duplicate without shortcuts, contrôles de header masquables (2026-12-20)
- **Resize des conteneurs classiques** : la poignée coin bas-droit redimensionne à nouveau les conteneurs normaux (la taille se calcule depuis le début du drag avant l'aimant sur la grille d'icônes, au lieu d'être resnapée à chaque frame ce qui bloquait la taille dès que la souris bougeait par petits pas). Le resize reste actif même si la poignée est masquée (« Show resize handle » ne cache plus que le grip).
- **Overlay > corbeille** : nouveau réglage dashboard « Show Recycle Bin on desktop overlay » (Settings > Desk Settings, aussi dans Defaults > Behavior) qui affiche l'icône Corbeille Windows sur le bureau de l'overlay ; double-clic pour l'ouvrir, Suppr l'ignore, déplaçable comme les autres icônes.
- **Conteneurs > Duplicate without shortcuts** : nouvelle entrée dans les menus contextuels overlay (classique et Android Folder) et bouton dans le dashboard ; duplique le conteneur sans ses raccourcis. « Duplicate » garde son comportement (copie avec raccourcis).
- **Contrôles de header par conteneur** : nouveaux interrupteurs « Show hamburger menu », « Show search button » et « Show collapse button » (Containers > Header controls, Defaults > Header, et Android Folder Settings pour hamburger/loupe). Masquer la loupe ou le hamburger retire le bouton du header classique et du bandeau du panneau Android.
- **Sélection conteneur** : plus de contour bleu autour du conteneur / Android Folder sélectionné sur l'overlay (la sélection reste active pour la touche Suppr ; le style de sélection des raccourcis est inchangé).
- Tests : 84 verts (dont `classic_container_can_be_resized_headless`, `duplicate_without_shortcuts_clears_items_headless`, `container_header_controls_can_be_hidden_headless`, `recycle_bin_overlay_icon_controlled_by_defaults_headless`).

### Correctifs et nouveautés : Post-it redimensionnable par sélection, Android Folder Details/recherche/auto-close, Suppr partout, drag Android, recherche page en haut (2026-12-20)
- **Post-it > A+/A-** : les boutons sont toujours visibles (y compris sur une note de largeur par défaut) et le texte sélectionné garde sa sélection quand on clique sur la barre : seuls les caractères sélectionnés (ou la ligne du curseur) changent de taille.
- **Android Folder > affichage ligne par ligne** : nouveau mode « Details » dans le menu hamburger du panneau et dans le dashboard (Android Folder Settings > View mode), avec icône + nom sur une ligne par élément.
- **Android Folder > menu hamburger + loupe** : le panneau ouvert affiche un bouton hamburger (Create shortcut, Filter, View mode, Icon size, Auto-close, Lock, Sort, Rename, Settings, Delete…) et une loupe qui ouvre une recherche inline filtrant les éléments du panneau.
- **Android Folder > auto-fermeture** : « Auto-close panel when idle » + « Close delay (ms, 0 = 1000) » dans le dashboard (et option dans le menu hamburger) ferment le panneau après un délai sans mouvement/saisie ; les conteneurs classiques gardent leur Auto-hide + délai (plage portée à 0–10000 ms).
- **Touche Suppr partout** : supprime la sélection multiple de raccourcis (conteneurs classiques et panneau Android), les éléments d'un dossier portail (corbeille), le conteneur/dossier Android sélectionné au clic sur l'overlay, et les icônes du bureau même si un raccourci de conteneur était encore sélectionné avant ; repli de suppression si la corbeille Windows échoue.
- **Drag dans un Android Folder** : le rectangle de sélection du bureau n'est plus dessiné par-dessus pendant qu'on déplace des éléments du panneau (panneau ouvert = modal pour le bureau).
- **Dashboard > recherche** : la recherche de la page courante est en haut de la page (et non plus dans la sidebar) et masque les cartes/sections sans rapport ; la recherche « All pages » reste dans le menu latéral Palisades avec navigation vers la carte.
- Tests : 80 verts (dont `saved_selection_survives_toolbar_focus_loss`, `android_folder_details_view_and_filter_headless`, `android_panel_drag_does_not_draw_desktop_marquee_headless`, `delete_key_removes_selected_shortcuts_and_selected_container_headless`, `android_auto_close_after_idle_headless`, `dashboard_current_page_search_filters_cards_headless`).

### Correctifs et nouveautés : Post-it multi-notes, Folder Portal Android, gaps Football négatifs, lignes des raccourcis classiques, recherche dashboard, sélection rectangle + drag (2026-12-20)
- **Post-it > menus A et ☰** : corrigé pour de bon quand plusieurs notes sont sur le bureau (le rendu du 2e Post-it remettait le menu du 1er à zéro dans la même frame) ; le toggle est aussi ignoré s'il est rejoué sur une 2e passe egui de la même frame.
- **Android Folder > Folder Portal** : renseigner un chemin dans la carte « Folder Portal » du dashboard fait maintenant afficher le contenu vivant du dossier dans le panneau Android (et dans l'aperçu 2×2 de la tuile), même si des raccourcis étaient stockés avant ; cache 10 s, lancement et clic droit shell comme les raccourcis classiques.
- **Football > espacements négatifs** : les 6 réglages de gaps (RowGap, CardGap, LineGap, VsGap, TeamGap, DateGap) acceptent désormais des valeurs négatives (sliders de -max à +max, parsing -64..64 / -32..32 / -40..40) ; les hauteurs de lignes/cartes et les positions verticales sont bornées pour rester dessinables.
- **Conteneurs classiques > noms des raccourcis** : nouveau réglage « Shortcut names max lines » (1/2/3 lignes avec retour à la ligne et ellipsis au-delà), dans Containers, Defaults et la carte Palisades ; la hauteur des cellules s'adapte. Le booléen .NET `TwoLineShortcuts` reste lu en compatibilité.
- **Dashboard > recherche** : barre « Search settings... » dans le menu latéral Palisades avec portée « All » (tout le dashboard) ou « This page » (propriétés de la page courante uniquement) ; la liste des résultats remplace la navigation pendant la recherche, un clic ouvre la page et fait défiler jusqu'à la carte concernée.
- **Sélection rectangle + drag des raccourcis** : tracer un rectangle dans le corps d'un conteneur classique (ou dans la grille du panneau Android Folder) sélectionne les raccourcis touchés ; glisser un raccourci sélectionné déplace toute la sélection vers un autre conteneur (classique ou Android, y compris la tuile/panneau ouvert) ou sur le bureau (les fichiers .lnk/.url sont copiés ou créés sur le bureau, position enregistrée). Le header reste la zone de drag du conteneur quand il contient des raccourcis ; Ctrl+clic bascule un élément.
- Tests : 74 verts (dont `postit_menu_survives_multiple_postit_gadgets_headless`, `container_marquee_selects_and_drag_moves_to_other_container_headless`, `android_folder_portal_items_show_in_panel_headless`, `android_panel_marquee_selects_shortcuts_headless`, `classic_shortcut_lines_and_football_negative_gaps_parse`, `dashboard_search_filters_all_or_current_page`, `create_shortcut_writes_lnk_and_url_in_target_dir`).

### Correctifs : Post-it (menus A/☰), taille des nouveaux Android Folders, couleurs et espacements Football, animation du bouton actualiser (2026-12-20)
- **Post-it > menus A et ☰** : le popup de couleurs est maintenant dessiné dans sa propre couche au-dessus du widget (plus rogné par le cadre de la note) ; il reste ouvert après le clic d'ouverture, ne se ferme plus au relâchement de la souris, se ferme au clic sur une couleur, sur un clic en dehors ou avec Échap. La barre d'outils reste visible menu ouvert.
- **Android Folder** : un nouveau dossier créé depuis le clic droit du bureau (ou par tracé de rectangle) fait désormais toujours 96×96 px, centré sur le clic/le rectangle, comme le .NET (avant il prenait la taille par défaut 420×320 ou le rectangle). Les dossiers Android déjà créés trop grands sont recentrés et ramenés à 96×96 au démarrage.
- **Football > couleurs** : « Finished (past) text color » et « Live text color » ajoutés à la liste des couleurs de texte ; le texte des équipes des cartes dark terminées prend aussi la couleur « passé » (sauf couleur d'équipe personnalisée) ; nouvelle couleur de direct personnalisable (`LiveColor`).
- **Football > espacements** : nouvelle section « Spacing / Gaps (px) » : écart entre lignes classic (`RowGap`), entre cartes dark (`CardGap`), entre la ligne date/ligue et la ligne équipes (`LineGap`), autour du score/« vs » (`VsGap`), entre écusson et nom d'équipe (`TeamGap`), après la bande de date (`DateGap`).
- **Football > bouton actualiser** : le clic réveille immédiatement l'overlay et le glyphe ⟳ tourne au moins 700 ms en plus de la requête (même si la réponse arrive instantanément), avec un glyphe légèrement plus grand.
- Tests : 67 verts (dont `new_android_folder_is_96_tile_centered_on_click`, `football_refresh_click_starts_spinner_headless`, clic sur une ligne du popup Post-it, parsing `LiveColor`/gaps).

### Correctifs et réglages : single-click par cible, lignes des raccourcis Android, taille des logos et matchs futurs/passés Football, spinner Refresh (2026-12-20)
- **Ouverture 1 clic par cible** : dans Settings > Desk Settings, deux interrupteurs indépendants « Single-click: desktop icons (overlay) » et « Single-click: containers (shortcuts, Android Folder panel) » (les deux désactivés par défaut = double-clic). On peut donc activer uniquement les containers, uniquement l'overlay, les deux ou aucun. Le réglage containers surcharge l'option « Single-click to open » de chaque container ; il s'applique aux raccourcis des containers classiques/curtains et du panneau Android Folder.
- **Android Folder > raccourcis** : le réglage 1/2/3 lignes s'applique désormais aux noms des raccourcis dans le panneau ouvert (et plus au titre) : « Shortcut names max lines » dans la carte Grid, retour à la ligne + ellipsis au-delà, hauteur des cellules adaptée ; le titre garde son option « Two-line title » (1 ou 2 lignes) comme le .NET.
- **Football > taille des logos** : nouveau curseur « Logo size (0 = auto) » (custom `LogoSize`, 0..64 px, multiplié par Card Size) appliqué aux écussons des thèmes classic et dark ; la hauteur des lignes/cartes s'adapte aux grands logos.
- **Football > matchs finis et futurs** : le scoreboard CDN d'ESPN ne renvoie qu'une fenêtre étroite (souvent la journée en cours). Le worker fusionne maintenant les scoreboards mensuels `site.web.api` (mois précédent, courant, +2 mois, cache 12 h), comme le .NET : les matchs terminés des dernières 48 h (selon Finished hours) et les matchs à venir réapparaissent ; les scores factices « 0 » des matchs à venir sont effacés.
- **Football > réglages** : listes alignées sur le .NET : Finished hours (Off, 1/2/6/12/24/48 h, 3/7/14 jours), Max matches (4..50), Refresh (1/2/3/5/10/15 min).
- **Football > bouton actualiser** : le glyphe ⟳ tourne en boucle (repaint continu) pendant toute la requête ESPN et s'arrête dès la réponse ; un clic pendant le chargement est ignoré.
- Tests : 65 verts (dont `month_scoreboard_parses_past_and_future_and_clears_pre_scores`, `ym_offset_handles_year_boundaries`, `android_shortcut_and_title_max_lines_resolution`, parsing `LogoSize`).

### Lot de 11 correctifs : bureau, pause plein écran, Android Folder, snapshots, Football, z-order (2026-12-20)
- **Icônes du bureau** : une icône déjà placée garde sa case même si un container la recouvre (seules les nouvelles icônes évitent les containers et gadgets).
- **Pause plein écran** : nouvelle option `Settings > App Settings > Performance > Pause Palisades when a fullscreen app is focused` (défaut désactivé). Un watcher vérifie toutes les 2 s même quand Palisades est suspendu et reprend automatiquement à la sortie du plein écran (indépendant de la pause manuelle du tray).
- **Ouvrir en 1 clic** : nouvelle option `Settings > Desk Settings > Desktop > Open desktop icons with a single click` (défaut désactivé). En mode 1 clic, l'icône se lance au relâchement si elle n'a pas été déplacée ; le drag reste possible et un double-clic rapide ne lance pas deux fois.
- **Dashboard > New +** : bouton bleu peint sur mesure (30 px, coins 6, hover/actif, curseur main, tooltip), aligné en bas à droite de l'en-tête ; le menu s'ouvre juste en dessous ; « Android Folder » crée une tuile 96×96 sélectionnée.
- **Snapshots** : la taille d'écran enregistrée est désormais la taille logique (pixels / mise à l'échelle Windows), donc l'aperçu schématique place correctement les éléments en 125/150 %. L'aperçu gère aussi les tuiles Android (pastille + mini-grille + étiquette), les curtains (géométrie réelle) et les dégradés.
- **Football personnalisable** : nouveaux réglages dans le dashboard (custom JSON, clés PascalCase compatibles .NET) : format des noms d'équipes (nom complet / premier mot / code 3 lettres), couleurs et tailles de police pour Today, équipes, score, date et ligue (vide/0 = défaut du thème), appliqués aux thèmes classic et dark et à la bande de date.
- **Android Folder > titre** : nombre max de lignes réglable 1/2/3 (nouveau champ `android_title_lines`, auto depuis `android_title_two_line` si 0) ; le titre du panneau et l'étiquette sous la tuile sont coupés avec « … » au-delà.
- **Android Folder > tuile et aperçu** : la tuile fermée et l'aperçu du dashboard utilisent le même dégradé/couleurs que le panneau (alpha 230 × opacité tuile), sans voile sombre.
- **Android Folder > Backdrop** : les réglages s'affichent comme dans le .NET : mode Panel/FullScreen ; style, couleur et assombrissement (%) seulement en FullScreen ; l'assombrissement n'est proposé qu'en style Blur/Darkening.
- **Android Folder > Properties** : scindé en deux cartes (Settings / Appearance), contrôles regroupés par section ; la liste des raccourcis devient une grille de tuiles 82×84 avec icône réelle, nom sur 2 lignes, bouton × au clic et info-bulle du chemin.
- **Z-order** : les containers normaux passent en couche `Middle`, toujours au-dessus des tuiles Android et des icônes du bureau (`Background`) ; le panneau Android ouvert reste au premier plan (`Foreground`).
- Tests : 63 verts (dont `known_desktop_icon_keeps_cell_under_container`, `android_tile_stays_under_container_zorder_headless`, `android_title_max_lines_resolution`, `football_custom_text_fields_parse`, `desktop_single_click_launches_on_release_not_drag_headless`, `snapshot_capture_uses_logical_size_and_preview_renders`).

### Fixes : filtre Following only, collision des containers fermés, z-order Android Folder, drag de Follow teams (2026-12-20)
- **Follow teams** : ajout du filtre « Following only » (n'affiche que les ligues et équipes suivies, combinable avec la recherche).
- **Containers fermés** : le snap et l'anti-collision au déplacement utilisent la hauteur visible (repliée) des autres containers au lieu de leur hauteur ouverte — on peut de nouveau placer un container juste en dessous d'un container fermé.
- **Android Folder** : les tuiles sont dessinées avant les autres containers, donc un container ouvert par-dessus passe devant.
- **Follow teams (drag)** : déplacer la fenêtre ne trace plus de rectangle de sélection sur le bureau (sa zone est exclue des interactions desktop).
- Tests : 57 verts.

### Follow teams : vraie fenêtre de recherche + option « Show resize handle » + fermeture des menus en fade (2026-12-20)
- **Football > Favorites** : fenêtre « Follow teams » 320×420 fidèle au .NET — champ de recherche (focus auto, accents ignorés, alias français), ligues proposées à cocher, équipes du monde ESPN chargées à la demande (endpoint `site.api /teams`, cache mémoire), compteur, bouton Refresh et bouton Close.
- **Dashboard > Settings** : nouvelle carte « Desktop » avec « Show resize handle » (défaut activé) pour masquer la poignée visuelle des widgets/containers ; la zone de redimensionnement reste active.
- **Menus contextuels overlay** : ne se ferment plus qu'au-delà de 120 px autour du menu (au lieu du bord exact), puis fade-out de 180 ms (opacité décroissante, clics ignorés pendant le fade).
- Test : `favorites_search_normalizes_accents_and_aliases` — 57 tests verts.

### Edit Properties ramène le dashboard au premier plan + Card Size actif en thème classic (2026-12-20)
- **Edit Properties** (menus overlay, widgets, island, containers) : le dashboard est restauré s'il est minimisé et passé au premier plan (`ViewportCommand::Focus` + fallback Win32 `focus_window`, 3 frames).
- **Football Card Size** : le curseur n'agissait que sur les cartes sombres (`dark`) ; les lignes `classic` appliquent maintenant `CardScale` (hauteur, polices, écussons, score, espacements). Affichage du curseur à 2 décimales quand la plage est petite.
- Tests : 56 verts.

### Football : logos/écussons nets (fin de la pixelisation) (2026-12-20)
- **Cause** : les logos ESPN sont des PNG 500×500 dessinés à 12-18 px ; la minification linéaire sans mipmaps ne lisait que 4 texels et pixelisait les écussons (et le logo de ligue).
- **Fix** : les textures distantes (`texture_from_bytes`) sont préréduites à 128 px max (filtre Triangle) puis chargées avec mipmaps linéaires (`TextureOptions::LINEAR` + `mipmap_mode: Linear`, supporté par egui_glow). Les icônes shell extraites utilisent aussi les mipmaps.
- Test : `large_remote_image_is_downscaled_before_texture` (500×500 → 128×128) — 56 tests verts.

### Curtains latéraux : dégradé du thème appliqué au header (2026-12-20)
- **Header (bande verticale) des curtains gauche/droite** : il utilisait un aplat `header_color` alors que le corps utilisait le dégradé du thème (`header_gradient_enabled` + `gradient_end_color`/`gradient_angle`). La bande verticale dessine maintenant le même dégradé que le reste du thème.
- Test : `side_curtain_header_uses_theme_gradient_headless` (LeftToRight et RightToLeft) — 55 tests verts.

### Presse-papiers dans le dashboard/overlay : bridge sur les viewports immédiats (2026-12-20)
- **Cause du Ctrl+C/X/V inopérant dans le dashboard** : `App::raw_input_hook` et `App::output_hook` d'eframe ne sont appelés que pour le viewport racine (hôte 1x1) ; les viewports immédiats (dashboard, overlay, Island, barre Now Playing) passent directement par `render_immediate_viewport` sans ces hooks. La traduction Ctrl+C/X/V et l'écriture Windows des `CopyText` sont maintenant appliquées au début et à la fin de chaque passe de viewport immédiat (`clipboard_bridge_begin`/`clipboard_bridge_end`).
- **Presse-papiers fichiers** : `clipboard_get_text` lit `CF_UNICODETEXT`, sinon `CF_TEXT`, sinon le premier chemin d'un `CF_HDROP` (fichier/dossier copié dans l'Explorateur) pour coller directement un chemin dans « Shortcut / folder path ».
- Test : traduction vérifiée aussi via `ctx.input_mut` (viewports immédiats) ; 54 tests verts.

### Post-it : listes numérotées/puces, taille de texte par sélection, menu ☰ fiable (2026-12-20)
- **Listes** : Entrée sur `1. item` poursuit automatiquement avec `2. `, puis `3. `, etc. ; même logique pour `• ` et `☐ ` (item vide → Entrée retire le préfixe). Les boutons `•`, `1.` et `☑` insèrent le préfixe, rendent le focus au texte et placent le curseur à la fin.
- **Taille de texte par sélection/ligne** : `A+` / `A-` appliquent désormais la taille au texte sélectionné (ou à la ligne du curseur si aucun sélection), pas à toute la note. Les tailles par caractère sont conservées (`char_sizes` dans `custom`) à travers les éditions.
- **Menu ☰ / A** : les boutons du header sont interactifs en permanence (même hors survol) et le menu ne se referme plus sur la frame d'ouverture ; il reste ouvert jusqu'à un choix de couleur ou un clic à l'extérieur.
- Tests : `postit_menu_stays_open_until_choice_or_outside_click_headless`, tests unitaires `list_enter_continues_numbering_and_bullets`, `font_size_applies_to_selection_then_other_line`, `reconcile_sizes_preserves_around_edit` (54 tests verts).

### Presse-papiers, drag sans header et aperçu des snapshots (2026-12-20)
- **Ctrl+C / Ctrl+X / Ctrl+V** : eframe sans feature clipboard ; `raw_input_hook` traduit les raccourcis en événements Copy/Cut/Paste via le presse-papiers Windows (`CF_UNICODETEXT`), `output_hook` recopie les copies. Menus contextuels Cut/Copy/Paste/Select All sur tous les champs texte (hors mots de passe) — ADR-019.
- **Header masqué** : un widget avec `hide_header` se déplace par tout son corps ; un container sans titre se déplace aussi par son corps.
- **Snapshots** : chaque snapshot stocke la taille d'écran (`screen_w`/`screen_h`) et affiche une miniature schématique du layout (containers + gadgets + barre des tâches stylisée, sans capture d'écran système) ; clic = aperçu agrandi modal, Échap/clic pour fermer.
- Tests : `clipboard_ctrl_c_x_translated_and_ctrl_v_uses_clipboard_headless`, `hidden_header_widget_and_container_drag_headless`.

### Android Folder : refonte fidèle .NET (2026-12-20)
- **Tuile fermée** : aperçu 2×2 des 4 premiers raccourcis (icônes 26 px), fond teinté, reflet et bord optionnel, label en pilule sous la tuile, hover scale 1.05, drag de la tuile (le déplacement persiste) et clic droit = menu contextuel du container.
- **Panneau ouvert** : centré sur la tuile (`android_open_at_click`) ou au centre de l'écran, borné à 8 px du bord ; titre centré semi-gras (2 lignes optionnel) avec double-clic pour renommer inline (Entrée valide, Échap annule) ; grille d'icônes défilante, hover `#18FFFFFF`, clic = lancer + fermer, clic droit = menu shell Windows ; clic sur le fond ou hors panneau = fermer.
- **Animations** : `Scale`, `Fade`, `Zoom`, `SlideUp`, `Elastic` (courbes Cubic/Back/Elastic) avec fermeture miroir et réapparition progressive de la tuile ; backdrop `Panel`/`FullScreen` et styles `Color`/`Blur`/`Darkening` avec dim.
- **Réglages** : nouveaux champs `android_panel_background_opacity`, `android_panel_gradient_end_color`, `android_panel_show_border`, `android_open_opacity`, `android_closed_opacity`, `android_title_two_line`, `android_open_animation`, `android_backdrop_mode` et défauts alignés sur `ContainerModel.cs` (tuile 96×96, radius 12, durée 320 ms, dim 0.70, `open_at_click` true) ; aperçu de carte dashboard corrigé (rayon de tuile).
- Tests : `android_tile_click_opens_and_right_click_menu_headless`, `android_panel_open_close_animated_headless`.

### Curtains : resize fiabilisé et curtains latéraux redimensionnables (2026-12-20)
- **Largeur des curtains bas/haut** : le resize de largeur arrondissait au pas d'icônes à chaque frame ; avec des mouvements souris de 1-3 px, la largeur revenait toujours à la même valeur (blocage). Le resize des curtains est maintenant continu (plus de snap par frame) ; largeur via bords gauche/droite (le bord gauche déplace aussi X), hauteur via le bord libre (haut pour `BottomToTop`, bas pour `TopToBottom`).
- **Curtains latéraux (`LeftToRight`/`RightToLeft`)** : redimensionnables quand ouverts/épinglés — bord intérieur (droite pour `LeftToRight`, gauche pour `RightToLeft`) pour la largeur ouverte (`curtain_open_width`), bords haut/bas pour la hauteur (longueur de la bande/header). Bandes de 6 px et curseurs adaptés, comme les bords Resize du .NET.
- Tests : `bottom_curtain_can_be_resized_headless` passe en mouvements incrémentaux (4 px/frame) et vérifie la largeur exacte ; nouveau `side_curtains_can_be_resized_both_axes_headless` (47 tests verts).

### Curtain bas : redimensionnable (2026-12-20)
- **Agrandir un curtain ancré en bas** : la poignée de resize n'était affichée que pour un conteneur normal déployé ; elle est maintenant disponible aussi pour un curtain horizontal ouvert/épinglé (masquée quand il est fermé). Le redimensionnement modifie `curtain_open_height` (hauteur ouverte) et la largeur au lieu de `height` (ignoré par le rendu des curtains).
- **Bords de resize façon .NET** : pour un curtain bas, bande de 6 px en haut (tirer vers le haut agrandit la hauteur, curseur vertical) et bande de 6 px à droite (tirer vers la droite élargit, curseur horizontal), sans recouvrir le chevron du header. Le coin bas-droit reste utilisé pour les conteneurs normaux et les curtains `TopToBottom`.
- Test : `bottom_curtain_can_be_resized_headless` (46 tests verts).

### Curtain bas : header standard .NET + déplacement horizontal (2026-12-19)
- **Style du header des curtains bas/haut** : suppression de l'ancien onglet `⌃ Name` ; le curtain `BottomToTop` fermé utilise le layout normal du .NET (`NormalLayoutRoot`) — header 34 px avec titre centré semi-gras, hamburger/recherche/chevron (rotation 180° fermé / 0° ouvert), header transparent sur le fond arrondi du corps (DataTrigger `IsCurtainMode && IsVisuallyCollapsed`), contenu masqué. Le contenu est aussi clippé au cadre (`frame`) pour éviter tout débordement dans les marges.
- **Déplacement gauche/droite des curtains bas** : le titre du header n'intercepte plus le drag (alloc `Sense::hover`, double-clic renommage et clic droit détectés via `drag_resp`), la bande pendant le drag part de sa position ancrée en bas et le calcul de ré-ancrage utilise les dimensions réelles de la bande (plus le panneau ouvert). On peut déplacer un curtain bas horizontalement ; il reste en bas (ou se ré-ancre sur un côté si on le tire assez loin).
- Tests : `bottom_curtain_closed_uses_normal_header_style_headless`, `bottom_curtain_drags_horizontally_headless` (45 tests verts).

### Curtains BottomToTop ancrés au-dessus de la barre des tâches (2026-12-19)
- **Curtains collés en bas** : comme `Screen.WorkingArea.Bottom` du .NET, les curtains `BottomToTop` (fermés et ouverts) et le ré-ancrage au relâchement utilisent le bas de la zone de travail (`SPI_GETWORKAREA`, hors barre des tâches) au lieu du bas de l'écran. Plus de bande/panneau masqué sous la taskbar. Les curtains latéraux sont aussi bornés à la zone de travail en bas. Test `bottom_curtain_docks_above_taskbar` (43 tests verts).

### Perf animations : cache négatif des icônes (2026-12-19)
- **Cause du ralentissement des animations** : `IconCache::get` ne mémorisait que les extractions réussies ; pour chaque chemin en échec (raccourcis/URLs/fichiers sans icône), le dashboard (aperçus des cartes) et les conteneurs relançaient l'extraction shell/COM à chaque frame. Mesure : ~10 ms/frame pour le dashboard + ~8 ms pour les conteneurs All Apps/Jeux → animations à 27-48 fps.
- **Fix** : cache négatif `IconCache.failed` (vidé avec le cache par RefreshIcons). Dashboard ~2 ms, conteneurs ~0,5 ms. Mesure réelle release après fix (dashboard ouvert, profilage) : **77-115 fps**, p50 8-11 ms, total ~10-13 ms par frame (overlay UI ~1 ms, Island ~2 ms, eframe ~2-4 ms), slow8 encore fréquent mais drop16 quasi nul.
- **Instrumentation** : `PALISADES_PROFILE=1` (désactivé par défaut) écrit `%TEMP%\palisades_profile.log` avec le découpage overlay/upd/eframe/icônes/conteneurs/dashboard/island/par conteneur (voir docs/PERF.md).

### Titres des headers de conteneurs centrés comme le XAML (2026-12-19)
- **Titre du header** : centré horizontalement sur toute la largeur du header (`Grid ColumnSpan=3 HorizontalAlignment=Center`) et verticalement au milieu de la barre de 34 px (17 px depuis le haut du cadre, au lieu de 15 px dans la cellule entre boutons qui le décalait de 2 px vers le haut et ~15 px vers la droite). Police `semibold` comme le `FontWeight=SemiBold` du XAML (avant : proportionnelle regular), troncature à la largeur disponible entre les boutons (`…`). Test headless `container_header_title_centered_in_header_headless` (42 tests verts).

### Coins arrondis des conteneurs repliés de la taille du header (2026-12-19)
- **Collapsed Height ≈ taille du header (ex. 49 px)** : le header replié ne passe plus en coins bas carrés quand sa hauteur visible est proche de 34 px. Une fois l'animation terminée, le header replié remplit la coque visible (`max(34, hauteur visible)`) et arrondit toujours ses 4 coins (fond + bordure), quelle que soit la `Collapsed Height` (30, 49, 55…). Pendant l'animation de repli, le header reste à 34 px pour laisser le contenu visible sous lui. Test headless `collapsed_container_same_height_as_header_keeps_rounded_bottom_headless` (41 tests verts).

### Fermeture au clic pour tous les conteneurs + hauteur des conteneurs repliés (2026-12-19)
- **Fermeture au clic (tous conteneurs, pas seulement les curtains)** : sur un conteneur ouvert (normal ou auto-hide), cliquer le chevron le replie immédiatement et le garde replié tant que la souris reste sur sa bande (`container_suppressed`) ; `update_auto_hide` ne le rouvre plus au survol dans la foulée. Dès que la souris sort puis revient, le survol rouvre normalement. Sur un conteneur replié, le clic rouvre et désactive l'AutoHide. Détection de survol combinant curseur Win32 et pointeur egui.
- **Hauteur des conteneurs repliés** : le header des conteneurs repliés (AutoHide/collapsed) aurait dû garder sa hauteur visible de 34 px ; le borner au cadre de 26 px rognait 8 px en bas. Il reprend 34 px avec les 4 coins arrondis (bordure comprise). Test headless `container_chevron_close_stays_closed_under_pointer_headless` (40 tests verts).

### Fermeture au clic des curtains épinglés + coins bas arrondis des conteneurs repliés (2026-12-19)
- **Curtain épinglé** : cliquer le chevron le désépingle et le referme immédiatement, même si la souris reste sur le conteneur ; le survol ne le rouvre plus tant que la souris n'a pas quitté sa zone (`curtain_suppressed`). Un clic sur la bande ou un nouveau clic chevron rouvre/épingle normalement.
- **Coins bas des conteneurs repliés** : le header plein de la coque repliée (AutoHide/collapsed, ~40 px) est borné au cadre visible (`frame`) et arrondit ses quatre coins comme le corps, au lieu de déborder de 7 px sous la coque avec des coins carrés.

### Curseur main sur les contrôles (2026-12-19)
- Curseur `PointingHand` au survol des boutons du header de container (hamburger, recherche, titre, chevron) et de la bande d'un curtain fermé ; curseur resize (`ResizeNwSe`) sur la poignée de redimensionnement ; curseur main sur les entrées de menus activées. 39 tests verts.

### Chevron cliquable sur conteneur replié (2026-12-19)
- **Flèche incliquable (conteneurs repliés AutoHide/collapsed)** : la poignée de resize (18×18 en bas à droite) se superposait au chevron du header quand le conteneur fait ~40 px de haut et volait le clic (drag resize). La poignée n'est plus affichée/active que lorsque le contenu est déployé (`is_expanded && !animating`) ; le chevron tout à droite reçoit bien le clic et rouvre le conteneur. Test headless `collapsed_container_chevron_clickable_not_stolen_by_resize_headless` (39 tests verts).

### Curtains fidèles .NET (titre vertical, drag/ré-ancrage, chevron) + picker de couleurs (2026-12-19)
- **Curtains latéraux (`LeftToRight`/`RightToLeft`)** : layout `CurtainLayoutRoot` du XAML — bande verticale 34 px côté écran + zone de contenu à côté ; le viewport ouvert fait `48 + CurtainOpenWidth` et reste ancré au bord pendant l'animation ; le mode épinglé (`Curtain pinned`) reste en layout curtain au lieu du layout horizontal.
- **Titre vertical** : titre penché à 90° selon le côté (`-90°` bande gauche, `+90°` bande droite) via `TextShape::with_angle` (remplace les lettres empilées) ; mode `Vertical`/`Stacked`/`Hidden` réglable dans le dashboard.
- **Chevron / barre de contrôle** : la barre du haut du contenu du curtain a hamburger + recherche à gauche et le chevron tout à droite (marge 2 px), sans poignée de resize ; chevron rotaté selon le côté/état (`ChevronAngle` .NET). Plus de zone morte : bande et panneau sont dans la même Area, le clic sur la bande ouvre le curtain, le clic chevron épingle/désépingle. Chevron des conteneurs normaux aussi poussé tout à droite (largeur de titre calculée).
- **Déplacement des curtains** : drag libre sur les deux axes depuis la bande ou la barre de contrôle (bande fermée affichée pendant le drag, plus de fermeture pendant le drag), puis ré-ancrage automatique au bord le plus proche (gauche/droite/bas) au relâchement avec changement de direction ; Alt+relâcher sort du mode curtain sur place.
- **Picker de couleurs visuel** : le champ hexadécimal du dashboard ouvre maintenant le sélecteur visuel egui (carré SV, teinte, alpha, RVB) en plus des pastilles ; ajout de `border_color` par conteneur (défaut `#25FFFFFF`, utilisé au rendu et éclairci au survol) avec picker dans Customization et Defaults ; couleurs Android panel/backdrop passées aussi par le picker.
- **Tests** : 38 headless verts, dont `curtain_side_layout_vertical_title_chevron_and_open_click_headless` (titre tourné, chevron extrême droite, clic chevron, clic bande ouvre).

### Correctifs icônes .lnk, glyphes widgets, ligne blanche Island (2026-12-19)
- **Icônes raccourcis** : `PrivateExtractIconsW` sur l'`IconLocation` du `.lnk` puis sur l'exe/dll cible (tailles 128→16, variables `%VAR%` étendues) avant le shell — `IShellItemImageFactory` renvoyait pour certains vieux exe (Automatic Mouse and Keyboard) une icône 32 px minuscule centrée dans un canevas 256 transparent.
- **Glyphes widgets** : ajout de `seguisym.ttf` (Segoe UI Symbol) en secours de la police proportionnelle — ★ ☆ ● ⚽ ⟳ ⏸ ▶ ⏮ ⏭ 🔍 🔊, ☐ ☑ et ⚙/⚡ s'affichent au lieu de carrés « tofu » (Football, Radio, Island, dashboard).
- **Ligne blanche Dynamic Island** : même artefact DWM que l'overlay ; `DwmSetWindowAttribute` bordure/corners + `SetWindowRgn` découpant la 1re rangée en haut appliqués à `Palisades Island` et `Palisades Now Playing` (`dwm::cut_top_line`, réappliqué pendant l'animation resize).

### Post-it, Radio, Football, icônes .lnk, Dynamic Island, dashboard (2026-12-19)
- **Post-it** : cases à cocher ☐/☑ cliquables (dessinées par-dessus le glyphe, toggle du caractère dans le texte, sauvegarde config) ; Entrée intelligente (case vide → retire la case sans nouvelle ligne, tâche non vide → insère `☐ ` sur la ligne suivante, curseur replacé). Test headless `postit_task_checkbox_toggles_headless`.
- **Radio** : widget réécrit fidèle à `RadioPlugin.cs` — header 📻 Radio + pilule statut + bouton 🔍, carte dégradée avec logo 46, nom/tags/EQ, étoile favori + bouton play 42 dégradé, ⏮ ⏭ + slider volume slim + 🔊, puces favoris en wrap ou hint. Panneau de recherche sombre 340×460 « Find stations » (debounce 350 ms, lignes icône/nom/sous-titre/étoile, clic joue sans fermer, Close), favoris persistés `settings.radio_favorites`, favicons chargés en asynchrone (`RadioEvent::Icon`).
- **Football** : widget et données réécrits fidèles à `FootballPlugin.cs` — config parsée depuis `gadget.custom` (objet ou chaîne JSON héritée .NET, clés PascalCase insensibles à la casse, défauts .NET 6 ligues / MaxMatches 8 / FinishedHours 24 / top / #808080 / classic / text / scale 1.0) ; migration unique `custom.Teams` → `settings.football_favorites` / `football_favorite_leagues` ; fetch multi-ligues parallèle avec cache images ; filtrage favoris / rétention / classement live-upcoming-finished ; `MaxMatches` ; filtres rapides au survol (Finished (N), jours, ligues avec logo) ; thème classic (lignes 2 colonnes équipes + score + ligue cliquable) et dark (bandeaux date + cartes 3 colonnes) ; clic équipe → Google, clic score/carte → page match ESPN ou Google selon `MatchClickAction`, étoiles favoris ; réglages Football complets dans la personnalisation du dashboard (Refresh, Max Matches, Show Crests, Finished hours/position/text color/header/dates, Theme, Date Format, Card Size, Match Click, Show Live on Discord).
- **Icônes raccourcis** : extraction d'abord sur le `.lnk` d'origine (respecte l'`IconLocation` personnalisé, ex. profils TcNo), puis fallback cible résolue ; fallback `SHGetFileInfoW` en grande icône.
- **Dynamic Island extérieur** : piloté par `DynamicIslandControl.xaml` — pilule compacte 340×56 (point 8 px play/pause, horloge `HH:mm` SemiBold 12, centre artiste Now Playing ou nom du widget courant, droite EQ animé 3 barres + titre 130 + bouton play 26 + chevron 26) ; molette = changement de widget, clic = expand/collapse ; panneau étendu (carte interne radius 16 #0DFFFFFF, rangée de cartes widgets icône+nom avec sélection bord accent, header widget pochette 44×44 + titre/artiste ou nom+date, contrôles média précédent/play/suivant + seek bar `MediaCmd::Seek`, hôte du widget courant, poignée resize 44×4) ; hauteur étendue calculée sur la hauteur du widget + chrome.
- **Dashboard** : colonne droite 340 px fixe à côté de la colonne gauche (plus de débordement sous le pli, test headless `dashboard_right_panel_stays_beside_left_column_headless`).
- **Tests** : 37 tests headless verts (`cargo test --locked --offline`), dont case Post-it, panneau droit dashboard, config Football héritée + dates.

### UI anglaise, dashboard responsive, widgets/containers fidèles .NET (2026-12-19)
- **Dashboard responsive + pages refaites** : suppression du panneau latéral global (colonne 340 uniquement sur Dashboard, pleine largeur ailleurs) ; cartes adaptatives (1 colonne si étroit) et lignes `horizontal_wrapped` avec largeurs de champs bornées à la largeur disponible (Containers, Snapshots, Desk, Island, Customization, App Settings) : plus de débordement sous le panneau ou hors carte. Themes Manager refait (carte unique, liste thèmes presets/XAML + suppression, aperçu « Sync » 260×170, Apply to All / Specific Container, Create theme from container) ; Plugins Manager refait (liste plugins avec switch compact, panneau détails + « Add {widget} to Desktop », colonnes empilées si < 640 px, hauteurs correctes sans chevauchement) ; App Settings refait en anglais (Application Settings, Desktop Auto-Sort, Discord Rich Presence, Snapshots & Auto-backup, Backup & Administration, Updates, Performance, Palisades) avec dialogues Windows natifs `GetOpenFileNameW`/`GetSaveFileNameW` (`platform/dialogs.rs`, feature `Win32_UI_Controls_Dialogs` du crate `windows` existant) pour « Choose export/import file... » et Backup/Restore Configuration.
- **Logo Palisades** : icône de fenêtre (`ViewportBuilder::with_icon`) sur les 5 viewports (Host, Overlay, Dashboard, Island, Now Playing) et icône tray 32×32 générée depuis `assets/logo.png`.
- **100 % anglais** : traduction des chaînes visibles restantes (menus contextuels bureau/containers/icônes, hints clavier, Discord presence, défauts de config « Welcome »/« Clock »/« System Monitor »/« New Container », shell « New folder/text document/compressed folder », radio/football/post-it/nowplaying/clock/sysmon). Format horloge/dates anglais (`Saturday, 19 December 2026`, 12h/24h).
- **Containers** : header hybride loupe (champ de recherche intégré à la place du titre, pill #33FFFFFF bord #66FFFFFF, focus auto, Escape/Entrée/perte de focus ou 3 s d'inactivité ferment et vident le filtre) ; chevron exact `ToggleCollapseCommand` (curtain = épingler/désépingler, AutoHide = désactiver, sinon replier + AutoHide) ; onglet et panneau curtain déplaçables le long de leur bord (sans aimant/collision), clic droit fiabilisé (`Sense::click_and_drag()`).
- **Widgets (wrapper fidèle `PluginGadgetWrapper.xaml`)** : fond noir opacité 0,15 × opacité gadget, bordure 1,5 px #35FFFFFF, radius 8 ; header 28 px #25101520 avec ligne #20FFFFFF, titre 11 SemiBold #7DD3FC (double-clic = renommage inline), bouton ✕ 20×20 #40663333 ; drag par le header hors ✕, poignée resize 12×12 (3 traits, min 120×80) ; clic droit sur tout le wrapper → menu complet ; « Rename Widget » lance le renommage inline. Post-it refait (note radius 10, padding, menus ☰/A couleurs fond 9/text 5, barre flottante B/I/U, listes, A+/A-, pastilles) avec persistance `bg_color`/`text_color`/`font_size`/`text` ; Clock, System Monitor, Now Playing (5 layouts peint, anglais) et Radio/Football traduits.
- **Tests** : 34 tests headless verts (`cargo test --locked --offline`), dont clic loupe/chevron, drag curtain, suppression widget ✕ et formats horloge anglais.

### Fluidité curseur/animations, aimant fidèle .NET, icônes bureau (2026-12-19)
- **Fluidité** : hook souris `WH_MOUSE_LL` déplacé sur un thread dédié qui poste un message non bloquant à l'overlay (avant, le hook s'exécutait sur le thread UI et chaque mouvement attendait la fin du rendu) ; `PALISADES_FRAMESTATS=1` confirmé ~96-110 fps. Vsync coupé par défaut sur l'overlay layered (`glow_options.vsync = false`, réactivable via `PALISADES_VSYNC=1`) : le swap synchronisé bloquait 3-4 vblanks par frame (16-20 fps mesurés).
- **Drag / aimant** : port fidèle de `ApplySnap` .NET (`overlay::snap_position`) : bords ET centres du container aimantés aux bords/centres de l'écran et des autres containers visibles, seuil 25 px, hystérésis 35 px une fois accroché, Alt désactive, guides bleus. La position proposée est recalculée depuis l'origine du drag (container + curseur au clic) pour que l'aimant ne décale jamais durablement le container du curseur. Anti-collision et clamp 40 px appliqués une seule fois au relâchement (comme `ResolveCollisions` au MouseUp .NET). Plus de sauvegarde JSON par frame pendant drag/resize.
- **Aimant assoupli (2e passe)** : seuil 25 → 12 px, suppression de l'hystérésis 35 px et de l'aimant aux centres (centre écran / centres des containers) qui bloquaient le container au milieu de l'écran. Seuls les bords s'aimantent aux bords de l'écran et des autres containers ; au-delà de 12 px le container se décolle immédiatement.
- **Drag décollé du curseur** : le drag reste actif tant que le bouton est tenu, même sur une frame sans mouvement (avant, `pos_delta == 0` était pris pour un relâchement → anti-collision + réinit de l'origine du drag, donc l'aimant décalait le container du curseur et il restait bloqué pendant que la souris partait). Origine du drag initialisée une seule fois par drag (`drag_origin` libéré au vrai relâchement).
- **Tirets parasites corrigés** : le tiret jaune à droite venait du Post-it situé sur le 2e écran (x=2669) : sans texte « text » (config .NET = `XamlText`), il rendait un cadre vide de 0 px de haut, et egui `Area::constrain` le ramenait au bord de l'écran principal. Fix : lecture/migration `XamlText` (FlowDocument → texte brut), Post-it toujours rendu avec hauteur, `.constrain(false)` sur toutes les Areas de l'overlay. Le tiret blanc en haut = ligne de 1 px dessinée dans la rangée 0 de la fenêtre overlay (bordure/artefact DWM/GL, insensible à `DWMWA_BORDER_COLOR` et `DWMWA_WINDOW_CORNER_PREFERENCE`, présent même en config vide) : fix définitif par région Windows `SetWindowRgn` qui découpe le 1er px du haut (`(0,1)-(w,h)`), réappliquée à chaque `enforce_desktop_window`. Overlay interactif sur tout l'écran + `WM_MOUSEACTIVATE → MA_NOACTIVATE` pour ne jamais passer devant les fenêtres.
- **Couche bureau .NET (dessin au clic gauche)** : icônes du bureau non assignées affichées sur l'overlay (positions persistées `desktop_icon_positions`, sélection clic/Ctrl, rectangle de sélection, drag, double-clic lance, dépôt sur un container = ajout). Clic gauche maintenu sur une zone vide → rectangle → menu de création (`Palisades`, `Standard Container`, `SVG Button Container`, `Folder Portal`, `Android Folder`, `Widgets`) qui crée le container/le widget aux dimensions tracées. Rescan bureau toutes les 2 s (fichiers ajoutés/retirés).
- **Sous-menus qui disparaissaient + débordement des cartes Containers** : un sous-menu restait ouvert tant que la souris est dans le panneau parent (zone de padding droit) et chevauche désormais le bord du menu parent de 4 px — plus de fermeture quand on va vers « Nouveau ▸ » ou tout sous-menu à droite. Les cartes du dashboard ont une largeur bornée (`arctic_card`) et les lignes larges de la page Containers s'adaptent (champ chemin du raccourci, sélecteur/nom de container, boutons qui passent à la ligne, chemin Folder Portal) : la carte Shortcuts ne déborde plus sous le panneau latéral et garde sa marge à droite.
- **Correctifs dashboard et création** : nouvel élément créé sur le bureau placé à la case libre la plus proche du clic droit (au lieu de la première case libre) ; sous-menu `Nouveau` aussi sur le clic droit d'un dossier (bureau et container, crée dedans) ; panneau latéral de personnalisation (pages Containers/Widgets) encadré en carte avec marges 12/20/16 et largeur bornée (fini le texte coupé à droite), titre « Style & Theme Customization » ; en-tête du dashboard (Dashboard + thème + New +) cadré en hauteur 78 px — la ligne ne s'étire plus sur tout le viewport, la liste des containers et widgets réapparaît immédiatement sous le titre.
- **Ouverture des dossiers fiabilisée + menu « Nouveau »** : lancement des dossiers via `explorer.exe` (fallback `ShellExecuteW`) ; lignes de la vue Détails d'un container entièrement cliquables (double-clic sur le nom, plus seulement l'icône) ; sous-menu `Nouveau ▸ Dossier / Document texte (.txt) / Dossier compressé (.zip)` dans le menu du bureau et dans le clic droit des containers Folder Portal (noms uniques façon Windows `(2)`, `(3)`…, renommage inline après création sur le bureau).
- **Dashboard fidèle au thème Arctic Shelter .NET** : vrai logo Palisades (rendu exact des Path/gradients du XAML, PNG embarqué) dans la barre de titre (16 px) et la sidebar (54 px) ; icônes de navigation exactes du XAML ; titre « Palisades Desktop Suite » ; boutons − et × dessinés (plus de glyphes manquants) ; police Segoe UI Semibold pour les titres ; contenu en marges 20/16 ; cartes containers sans bande d'en-tête, fond dégradé du body, bordure couleur header à 50 % (accent au survol), grille icônes 2 colonnes (cases 72 px, boîte 44 px, icône 32 px) hauteur 212 px et croix dessinées ; listes et panneau de personnalisation alignés XAML.
- **Menus .NET complets portés dans Rust** (inventaire exhaustif dans `docs/MENUS_DOTNET_RUST.md`) : menu icône bureau multi-sélection (Ouvrir tout (N), Créer un conteneur avec la sélection) + collage façon .NET ; menu bureau enrichi (Paramètres d'affichage, Personnaliser, Menu du bureau natif) ; menus widgets complets (Now Playing : Design 5 layouts, Show Seek Bar/Controls/App Label/Album Cover, Dark mode, couleurs Accent/Buttons/Text ; Radio : Show in Now Playing/Discord, Artwork, Accent ; System Monitor : Refresh Rate 0.5–5 s ; Post-it : Note Color 9 + Text Color 5) ; menu clic droit barre Now Playing (Design, Media Source, options d'affichage, couleurs, Show resize handle, Full width, Hide in fullscreen, Unpin, Edit Properties) ; menus Dynamic Island (pilule : Edit Properties, Pin to taskbar, Expand upwards, Expand on hover ; widget déployé : réglages + Remove from island + Edit Properties) ; item de container aligné .NET (loc seulement raccourcis, admin fichier existant, Copier met aussi CF_HDROP). Nouveaux champs `Settings` sérialisés avec défauts (nowplaying_*, radio_*, island_*), layouts Now Playing renommés Classic/Compact/Fluent/Taskbar/Taskbar Slim (anciens noms acceptés).
- **Focus clavier de l'overlay au clic** : l'overlay n'a plus `WS_EX_NOACTIVATE` ; tout clic reçu (bureau vide, icône, menu) appelle `dwm::focus_keyboard()` (AttachThreadInput + SetForegroundWindow + SetFocus) puis remet l'overlay au fond du z-order (Progman) sans le désactiver. Le renommage inline (F2 / menu) reçoit enfin la saisie au lieu de taper dans une autre appli ; F2/Entrée/Suppr/Ctrl+C/X/V/Alt+Entrée fonctionnent aussi.
- **Clic droit sur une icône du bureau** : menu contextuel complet style Kali (icônes + raccourcis, inspiré de rustyfiles) — Ouvrir (Entrée), Ouvrir l'emplacement du fichier, Exécuter en tant qu'administrateur (exécutables), Ouvrir avec ▸, Couper/Copier/Coller (presse-papiers Windows CF_HDROP + Preferred DropEffect, Coller actif sur dossier), Copier le chemin/nom/nom sans extension, Renommer en place (F2), Supprimer vers la corbeille (Suppr), Propriétés (Alt+Entrée), Afficher plus d'options (menu natif Explorer). Raccourcis clavier bureau : Entrée, F2, Suppr, Ctrl+C/X/V, Alt+Entrée. `menu::Entry::with_hint` pour la colonne raccourci. Icônes des lignes dessinées en vectoriel style Lucide (16 px, plus de dépendance aux emoji) et raccourcis affichés en badges de touches (keycaps sombres bordés, un badge par touche : Ctrl / X).
- **Grille bureau Windows 11 + clic droit + fermeture menu** : icônes du bureau aimantées sur une grille 84×96 (origine 12 px), remplissage colonne par colonne, aucun chevauchement entre icônes ni avec les containers/gadgets (case libre la plus proche au relâchement et au scan, positions recalculées). Clic droit sur le bureau vide → même menu de création (à la position du clic, taille par défaut). Tous les menus overlay se ferment automatiquement 300 ms après que la souris en est sortie (en plus du clic à l'extérieur).
- **Icônes du bureau** : `desktop::hide_icons()` appelé au démarrage, `show_icons()` au quit/fermeture de l'app, à la sortie de boucle eframe et en Suspend (réactivé en reprenant).

### CI GitHub Actions (2026-12-19)
- Workflow `.github/workflows/ci.yml` (`windows-latest`) : `cargo check --locked --all-targets` puis `cargo test --locked` sur push `rust_dev`, PR et lancement manuel, cache Cargo, annotations `::error` sur les erreurs de compilation. Run verte 50492940879 (commit `31dec03`). Validation runtime Windows (overlay, hooks, hotkeys, auto-hide, island, etc.) toujours à faire sur la machine locale.

### Parties 17-24 partielles (2026-12-19, codé sans build ni test)
- **Dynamic Island (17)** : 7 placements (`island_placement`), offsets X/Y, opacité, rayon de coins, liste ordonnée de widgets activables (`island_widgets` : NowPlaying/Clock/System/Radio/Football/PostIt/Portal) et hauteur étendue par widget (`island_widget_heights`). `IslandState::viewport_sized` calcule taille/position ; le panneau étendu et la pilule repliée parcourent la liste dynamique ; widgets Post-it et Portail (lancement des items du premier container) ajoutés dans l'île.
- **Now Playing (18)** : 5 layouts (`Default`, `Compact`, `Minimal`, `Card`, `Bar`) dans `gadgets/nowplaying.rs` (`draw_styled`, wrapper `draw` conservé), barre de progression avec libellés temps `mm:ss`, couleurs bg/texte/accent configurables (gadget + barre + île), source épinglée persistée (`nowplaying_pinned_source`, renvoyée au worker au démarrage, bouton Unpin).
- **Radio (20)** : pause/reprise (`RadioCmd::TogglePause` → `Player::pause/play`), en plus des ajouts précédents.
- **Discord (21 partiel)** : champs `show_elapsed`, `show_app`, `buttons_enabled` + 2 boutons label/URL dans `DiscordSettings` ; `DiscordUpdate` et `write_activity` envoient `buttons` et `timestamps` conditionnels ; UI dans App Settings.
- **Football (22 partiel)** : `FootballState::favorite_leagues`, filtre de ligues, sections ★ Favorites / Other matches, styles `Default`/`Cards`/`Compact` (`draw_styled`), toggle crests, auto-refresh `football_refresh_minutes` (envoi `FootballCmd::Refresh` dans `poll_channels`), réglages Desk Settings.
- **Thèmes / DB (23 partiel)** : `theme::themes_dir`, `create_xaml_theme`, `delete_custom_theme` ; dashboard : create theme from selected container, open Themes folder, bouton supprimer sur les thèmes XAML, bouton « Reset database ».
- **Divers (24 partiel)** : réglage `language` persisté (English/Français), tooltip tray « Palisades (suspended) », champs GUI `gui_accent/gui_bg/gui_text` ajoutés au modèle.

### Parties 11-16 + fixes Post-it/Radio (2026-12-19, codé sans build ni test)
- **Auto-hide réel** : `update_auto_hide` replie un container `auto_hide` après `auto_hide_delay_ms` (défaut 1000 ms si 0) et le rouvre au survol, avec l'animation de hauteur existante et repaint programmé à l'échéance.
- **Private Box** : auto-lock après `settings.private_box_auto_lock_seconds` (0 = off, défaut 300 s, compteur remis à zéro au survol), bouton « Lock now » dans les réglages container ; `crypto::random_bytes` passe par `BCryptGenRandom` (CSPRNG Windows, feature `Win32_Security_Cryptography`) et `verify_password` compare les hashes à temps constant.
- **Snap / anti-collision / clamp** : pendant le drag, aimantation à 25 px aux bords d'écran et des autres containers (`overlay::snap_position`, désactivable via `settings.snap_enabled` ou Alt), guides bleus dessinés, anti-collision (`overlay::resolve_collision`), clamp avec 40 px visibles ; resize arrondi aux multiples de la cellule d'icônes. 3 tests unitaires ajoutés dans `window/overlay.rs`.
- **Hotkeys globaux** : `platform/hotkeys.rs` (parse « Ctrl+Alt+K », « Win+Shift+1 », F1-F24, touches nommées) + `RegisterHotKey` sur l'overlay ; les `WM_HOTKEY` sont captés par le sous-classement WndProc et lancent le raccourci correspondant. Ré-enregistrement automatique si la config ou le hwnd overlay change. 1 test de parsing.
- **Auto-backup / instance unique / crash.log** : copie des `*.json` vers `backups/` toutes les 5 min et au démarrage, purge aux 20 derniers fichiers ; mutex global `Global\Palisades_SingleInstance` (`--restart` attend l'ancienne instance) ; hook de panique écrivant dans `%APPDATA%\Palisades\crash.log`. Features Cargo ajoutées au crate `windows` existant : `Win32_Security`, `Win32_Security_Cryptography`.
- **Export/Import config JSON** : chemins éditables dans App Settings, `AppConfig::export_to` / `import_from` (avertissement si version plus récente), message de résultat ; snapshots enrichis (`kind` Manual/Auto, thème, opacité globale), auto-snapshot au changement de résolution, limite `max_snapshots` (défaut 10) appliquée à la capture manuelle et auto.
- **Post-it** : l'édition du texte ne réécrit plus tout `custom` (conserve `bg_color`, `text_color`, marges/paddings) et le titre du gadget est affiché.
- **Radio** : volume persisté dans `settings.radio_volume` (envoyé au worker au démarrage), boutons favori précédent/suivant en boucle, recherche fusionnée nom → fallback tag dans `radio_browser::search`.

### Repaint événementiel passthrough, tick ralenti (2026-12-19, non buildé)
- **Fin du polling 100 ms en passthrough** : un hook souris bas niveau (`WH_MOUSE_LL`, `dwm::install_mouse_hook`, exécuté sur le thread UI) compare le curseur aux rectangles interactifs publiés par l'overlay à chaque frame (`dwm::set_interactive_rects` : containers visibles, onglets/panneaux curtain, gadgets, plein écran pendant drag/menu) et ne demande un repaint que lorsque le mode clic-traversant doit basculer. Aucun réveil quand une app plein écran a le focus. L'overlay réagit toujours au survol des containers, mais sans 10 fps de rendu permanent au repos.
- **Tick de secours 500 ms → 2 s** (`HOUSEKEEPING_MS`) pour le z-order, la restauration Win+D et la détection de changement de résolution ; horloge/sysmon repassent sur le tick de secours 1 Hz (plus de 250 ms). Suspend efface les zones interactives publiées au hook.

### Animations Island/Android, transitions hover et tests headless (2026-12-19, non vérifié en runtime)
- **Island expand/collapse animé** : `IslandState::viewport` (`src/window/island.rs` + `ExpandAnimator` ease-out-cubic dans `src/core/anim.rs`, durée `island_expand_duration_ms`) avance la progression et calcule la taille du viewport (340×56 ↔ 380×300) et sa position centrée en haut d'écran ; `update_impl` l'applique avant le rendu overlay. Le contenu bascule quand la fenêtre est presque à sa taille finale (progression > 0,9, pour éviter le clip des onglets) et le rayon s'interpole. Le délai d'ouverture/fermeture au survol réveille le viewport à échéance même souris immobile. Les frames de l'animation Island comptent dans les rafales `PALISADES_FRAMESTATS=1`.
- **Panneau Android animé** : ouverture/fermeture temporelle (fade + slide-up 18 px + backdrop dim, `android_animation_duration_ms`) ; le panneau reste monté pendant le repli et les clics sont ignorés pendant la fermeture.
- **Transitions hover** : opacité idle↔active, bordure, teinte du header et boutons du header en fondu 180 ms (`animate_bool_with_time`, repaint uniquement pendant le fondu).
- **Tests headless egui** : `cargo test --offline` rend l'overlay (containers de tous types, gadgets, transitions hover), le dashboard (9 pages + personnalisation container/gadgets), l'Island (5 widgets, progressions intermédiaires, géométrie du viewport), la barre Now Playing et l'animation du panneau Android dans un `egui::Context` en mémoire, sans fenêtre ni worker (`PalisadesApp::for_test`, framestats désactivés). 24 tests. Limite : `update_impl`, les vrais viewports, le redimensionnement réel, les fondus hover en conditions réelles et le rendu visuel ne sont pas exercés ; ils restent à valider en runtime.

### Transparence overlay AMD (2026-12-18)
- **Fond noir opaque corrigé** : l'overlay est rendu dans un viewport enfant transparent (`Palisades Overlay`) et l'hôte racine eframe est réduit à une fenêtre 1x1 (`Palisades Host`). Sur AMD, le driver présentait OpenGL via DXGI et ignorait l'alpha ; la fenêtre overlay reçoit désormais `WS_EX_LAYERED` dès sa création (via `with_mouse_passthrough(true)`), puis `enforce_desktop_window` retire `WS_EX_TRANSPARENT` et appelle `SetLayeredWindowAttributes(255, LWA_ALPHA)` avant le premier swap. Vérifié par capture : bureau et fond d'écran visibles à travers l'overlay, seuls les containers sont dessinés.
- Taille des viewports enfants calculée depuis `dwm::screen_size()` / `pixels_per_point` (l'hôte 1x1 ne définit plus la géométrie) ; commandes de restauration Win+D adressées au viewport overlay (`send_viewport_cmd_to`).
- Hôte 1x1 parqué dans le coin bas-droit (sous la barre des tâches) ; sous-classement `install_no_minimize` réinstallé à chaque tick (les fenêtres enfants naissent après le premier frame), blocage effectif de `SC_MINIMIZE` / `WM_WINDOWPOSCHANGING` rétabli (ADR-015), `WS_MAXIMIZE` retiré par `enforce_desktop_window`, `HTTRANSPARENT` limité à l'overlay (l'île reste cliquable) ; `set_mouse_passthrough` ne retire plus `WS_EX_LAYERED`.

### Fluidité — moteur d'animation et instrumentation (2026-12-18)
- **Animation collapse/expand des containers** : nouveau moteur temporel `src/core/anim.rs` (`Tween` from/to/start/duration, smoothstep, ease-out-cubic, retarget sans saut, 4 tests unitaires). Le repli/dépli anime la hauteur visible sur `animation_speed_ms` (smoothstep, fin exacte, repaint uniquement pendant l'animation) ; le contenu garde sa hauteur pleine et est clippé (équivalent WPF `ClipHeight`, aucun re-layout).
- **Instrumentation frame time** (`PALISADES_FRAMESTATS=1`, désactivée par défaut) : `src/core/framestats.rs` mesure les intervalles entre frames de l'overlay uniquement pendant les animations (rafales actives ; le repos et le polling ne polluent pas les stats) et ajoute une ligne par animation terminée dans `%TEMP%\palisades_frames.log` : `n`, `fps`, `avg`, `p50/p95/p99`, `max`, `slow8` (> 8 ms), `drop16` (> 16 ms). 6 tests anim + 5 tests framestats.

### Ajouté
- Win+D / Win+M : quand la minimisation est interceptée, la surface GL est recréée (Visible(false) -> (true) + Maximized + resize sur frames consécutives avec request_repaint) pour retrouver la transparence.
- Win+D / Win+M : l'overlay, l'île et la barre Now Playing ne sont plus minimisés ni fermés (sous-classement WndProc `install_no_minimize` dans `dwm.rs` : blocage SC_MINIMIZE, réécriture du WINDOWPOS de minimisation vers le dernier rect normal, WM_SIZE(SIZE_MINIMIZED) avalé) ; la restauration périodique existante reste en filet de sécurité.
- Auto-organisation du bureau (`src/core/autosort.rs`) : catégories complètes du .NET (Applications/Documents/Images/Vidéos/Musique/Archives/Liens/Dossiers), watcher Win32 sans polling (FindFirstChangeNotification + debounce 1,2 s), ajout automatique des nouveaux raccourcis `.lnk`/`.url`/dossiers du bureau au container cible (destination globale ou par catégorie), boutons « Import matching » et « Sort all », cases « Auto-Sort Categories » par container, réglages dans Dashboard App Settings ; `Item::category()` aligné sur les extensions du .NET et gagne la catégorie Videos.
- Menu shell natif Windows (`src/platform/shellmenu.rs`) : IContextMenu/2/3 COM sur thread worker STA, fenêtre hôte cachée, popup sombre, verbes interceptés (`delete` → dialogue « Delete from container or from desktop? »), disponible par container (« Use shell context menu ») ; menu tray complet (9 entrées .NET avec cases Suspend/Disable presence) ; Toggle Desktop Icons (`src/platform/desktop.rs`) ; Install Desktop Context Menu (registre HKCU) + `--create-container` au curseur ; Restart ; New Container / Show-Hide All par tray.
- Fidélité XAML (suite) : panneau Android dessiné sur mesure (dégradé, coins, titre + fermeture, tuiles bord/hover, backdrop animé cliquable) + réglages Android complets ; marges/paddings des widgets (appliqués au rendu + réglages Dashboard) ; dialogue « Favorite teams » du widget football ; choix de la source Now Playing (sous-menu « Source » du menu widget, épinglage SMTC par AUMID) ; éditeur de boutons SVG dans Containers ; import des thèmes XAML personnalisés (`%APPDATA%/Palisades/Themes` + `<exe>/Themes`) avec application en un clic dans Themes Manager.
- Phases 1-5 implémentées : import de l'ancienne config .NET (12 containers, gadgets, snapshot vérifiés par test + capture), overlay egui plein écran avec containers déplaçables/redimensionnables, icônes shell en cache, drag&drop Explorer, lancement + admin, menus contextuels, curtain mode, Android Folders, snapshots, tray + autostart, gadgets horloge/système/post-it/Now Playing/radio/football, Dynamic Island dans la fenêtre overlay, présence Discord (pipe IPC), workers SMTC/radio/football hors thread UI.
- Mesures release @2560x1440 : RAM privée repos 184 Mo (budget 50 Mo non atteint, voir docs/PERF.md), CPU idle 0,005 cœur dashboard ouvert.

### Design/bureau alignés sur le .NET (2026-12-12)
- Containers au design d'origine : header 34px (hamburger/recherche/titre centré/chevron vectoriels), dégradés header/body, bordure hover, grille à cellules fixes, opacité idle/active, écran verrouillé PBKDF2 dé compatible .NET, recherche inline, édition du titre au double-clic, menus hamburger/options fidèles au XAML, raccourcis clavier (Delete, Ctrl+C/X/V/Z).
- Fenêtre overlay bureau-only (TOOLWINDOW bas de z-order, ADR-010) : cachée derrière les apps, visible sur le bureau, clics conteneurs fonctionnels (vérifié).
- Dashboard Arctic Shelter : sidebar 220px (Dashboard/Containers/Defaults/Desk Settings/Snapshots/Themes/Plugins/Dynamic Island/App Settings), cartes containers, panneau Widget Customization, thèmes exacts du .NET (8 presets + 10 island).
- Gadgets redesignés : horloge FR, sysmon EN, post-it jaune, Now Playing avec pochette SMTC + barre taskbar, football avec crests ESPN, favoris radio persistés, portails dossier vivants.
- Icônes raccourcis en haute résolution : IShellItemImageFactory 256px (résolution .lnk vers la cible), downscale 128px, fallback SHGetFileInfo.

### Fidélité visuelle containers vs XAML d'origine (2026-12-13)
- Police : chargement de Segoe UI (+ Semibold) depuis C:\Windows\Fonts au démarrage (egui utilisait sa police par défaut, d'où un rendu qui ne ressemblait pas au WPF).
- Dégradés : nouveau `gradient_rounded_rect` (maillage en éventail, coins arrondis, angle du modèle respecté) à la place des bandes de rectangles verticaux/horizontaux qui produisaient du banding.
- Géométrie : coque en retrait de 7 px comme le Grid Margin="7" de ContainerControl.xaml ; contenu, header, poignée de resize et calcul de colonnes alignés sur cette coque.
- Header : suppression du trait de séparation inventé sous la barre de titre ; survol = #303030 comme le DataTrigger WPF ; icônes de header à HeaderIconSize (13 px) au lieu de 1,5×.
- Titre : FontSize = TitleFontSize du modèle (14,7 px) au lieu de ×1,3.
- Cellules d'icônes : Border Margin=4 Padding=4,2, hover #25FFFFFF rayon 6, icône Grid Margin=4,2,4,4, libellé Segoe UI 10 px centré sur la largeur de l'icône (ellipsis / 2 lignes).

### Bureau transparent + fenêtres sans chrome Windows (2026-12-13)
- **Voile gris supprimé** : `eframe::App::clear_color` renvoie désormais `[0,0,0,0]`. eframe effaçait chaque fenêtre avec `rgba(12,12,12,180)` — c'était le gris opaque par-dessus tout le bureau.
- **Overlay = calque de bureau** : `enforce_desktop_window()` (dwm.rs) retire WS_CAPTION / WS_THICKFRAME / WS_SYSMENU / MINBOX / MAXBOX, force WS_POPUP, ajoute WS_EX_TOOLWINDOW + WS_EX_NOACTIVATE et retire WS_EX_APPWINDOW. Résultat vérifié par EnumWindows : `style=0x96000000 ex=0x8000090`, rect 0,0 2560x1440 (plus de bordures à -8 px), absent de la barre des tâches et d'Alt+Tab, non activable.
- Styles réaffirmés à chaque tick de 500 ms : winit réécrit les styles de fenêtre à chaque changement d'état.
- **Île et barre Now Playing** : `enforce_tool_window()` → même traitement (vérifié : `ex=0x8000098`).
- **Dashboard** : fenêtre sans décoration avec barre de titre maison de 48 px (marque accent, « Palisades Suite », — et ✕ 46x34, drag par la barre), fond opaque peint + bordure 1 px `#222A35` comme le `Border BorderThickness=1` du XAML.
- **Style Arctic Shelter appliqué aux widgets** (`arctic_style`) : coins carrés partout (CornerRadius=0 comme le thème), boutons transparents à bordure 1 px avec survol accent `#7DD3FC` texte sombre, champs `#0B0F13`, ombres de fenêtre/menus supprimées, sélection accent 60 alpha.
- Titres de page à 28 px SemiBold, boutons « New + » en accent, logo de sidebar carré (le XAML n'a ni tuile arrondie ni radius 12).

### Profils par résolution (2026-12-17)
- Les positions de containers sont mémorisées par signature écran (`2560x1440+0+0`, format identique au .NET) : au changement de résolution/écran détecté au tick 500 ms, les positions courantes sont sauvées sous l'ancienne signature puis celles de la nouvelle sont restaurées (même logique que `SavePositionsForScreen` / `RestorePositionsForScreen`).

### Fonctionnalités 2026-12-17 (compile non testé en runtime)
- Menu contextuel tray (clic droit) : Ouvrir le dashboard / Quitter.
- Barre Now Playing masquée quand une application plein écran a le focus.
- Football : suivi d'équipes favorites (☆/★ par équipe, persisté dans settings.football_favorites, matchs favoris triés en tête).
- Version affichée dans le dashboard (sidebar + App Settings).
- ADR-012 : installateur Inno Setup pour la phase packaging.

### Fidélité menus + dashboard vs .NET (2026-12-17)
- **Menus style Kali** (`src/app/menu.rs`) : panneau #F2181E26 coins 12, bord cyan #3D00E5FF, ombre, items 30 px coins 8, survol #232D3B + bord cyan, point de coche cyan, séparateurs #2A3340, sous-menus au survol avec flèche ›, largeur mini 230/200.
- Menus réécrits avec la structure et les libellés exacts du .NET : clic droit container (Lock / Auto-Hide / Curtain Mode / Edit Properties / Duplicate / Delete Container), hamburger complet (Create shortcut, Display > Filter/Show counters/View mode/Icon size, Options, Actions, Configuration, Delete), clic droit item (Open / Open file location / Run as administrator / Copy path / Copy / Delete / Properties), clic droit widget (Rename, Show Header Bar, Lock, Pin to taskbar, Clock Settings… avec couleurs/tailles, Football Refresh now/Favorites…, Edit Properties, Delete Widget).
- Doublon du bloc d'actions de menu supprimé (les actions de menu étaient exécutées deux fois).
- Dashboard : sidebar 220 px avec icônes vectorielles, bord actif 4 px #7DD3FC, fonds #0F7DD3FC/#087DD3FC, libellés .NET (Restart Palisades…) ; page Dashboard en 2 colonnes (liste containers + widgets actifs | Widget Customization 340 px), cartes containers style XAML (rayon 12, aperçu header/body, 4 icônes, compteur, ✕), vue Simple list, bouton New + #3B82F6 avec menu Kali (Standard/SVG/Android/Folder Portal/Widgets), contrôles Arctic custom (toggle switch 36x20, checkbox 16x16, sliders piste 4 px/pouce 12x20, combo thème 180 px).
- Libellés français résiduels des pages/menus passés en anglais (langue par défaut du .NET).

### Pages dashboard + header container alignés sur le XAML (2026-12-17)
- Toutes les pages passent en cartes Arctic (rayon 8, padding 20, marge 12, titres 16 SemiBold accent) : Containers (Container Properties, Shortcuts, Android Folder Settings, Behavior, Containers, Colors avec pastilles, Application Settings, Folder Portal, Private Box, Backup & Administration), Defaults (5 cartes), Desk Settings, Snapshots (liste avec ↩/✎/✕, renommage inline), Themes Manager (liste + aperçu + apply to all/specific), Plugins Manager (2 colonnes + ajout de widgets), Dynamic Island, App Settings (Application/Performance/Discord/Backup/Updates/About).
- Header container : boutons hamburger 34x30 / recherche 30x30 / lock 30x30 / chevron 34x30, masqués (opacité 0, non cliquables) hors survol sauf AutoHide/Curtain, comme le XAML ; icônes de sous-menus 🎨 ⚙ ⚡ 🔧.
- Menu widget : sous-menu System Monitor Settings… (Show CPU/Memory), flags appliqués au gadget sysmon ; horloge 12h/24h.

### Limites connues
- Écran principal uniquement (pas de multi-écran runtime), pas d'ancrage WorkerW derrière les icônes (send_to_bottom en passthrough).
- Pochette SMTC non récupérée, crests football en URL non affichés en texture, pas de menu tray, pas d'auto-organize (filtre par type seulement), Dynamic Island sans fenêtre taskbar séparée.
