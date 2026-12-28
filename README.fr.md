# Palisades — Votre bureau, enfin organisé

<p align="center">
  <a href="LICENSE"><img alt="Licence MIT" src="https://img.shields.io/github/license/Walkoud/Palisades?style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Dernière version" src="https://img.shields.io/github/v/release/Walkoud/Palisades?filter=rust-v*&label=version&style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/Walkoud/Palisades/total?style=flat-square"/></a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white&style=flat-square"/>
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-0078D4?style=flat-square"/>
  <img alt="Sans .NET ni WebView" src="https://img.shields.io/badge/.NET%20%2F%20WebView-aucun-22c55e?style=flat-square"/>
</p>

<p align="center">
  <img src="assets/logo.png" width="112" alt="Logo Palisades"/>
</p>

<p align="center">
  Des <b>conteneurs</b> pour vos icônes · des <b>gadgets en direct</b> sur votre fond d'écran · des <b>scènes ambiantes</b> · un <b>thème total</b> · zéro encombrement.
</p>

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/releases"><b>⬇ Télécharger la dernière version</b></a>
  &nbsp;·&nbsp;
  <a href="README.md">🇬🇧 Read in English</a>
  &nbsp;·&nbsp;
  <a href="#-démarrage-rapide">Démarrage rapide</a>
  &nbsp;·&nbsp;
  <a href="docs/DECISIONS.md">Documentation</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/palisade_github.jpg" width="850" alt="Bureau Palisades"/>
</p>

---

## Pourquoi Palisades Rust ?

Palisades Rust est une réécriture native du Palisades .NET/WPF d'origine. La même magie pour organiser votre bureau, reconstruite de zéro en un seul exécutable Windows : **pas de runtime .NET, pas d'Electron, pas de WebView**, uniquement des API natives Win32/DWM/COM.

- 🪶 **Léger** — rendu à la demande sur événement, aucun polling en boucle, caches d'icônes bornés, rendu natif.
- 🖥️ **Pensé pour Windows 10/11 x64** — overlay de bureau, icône de zone de notification, surfaces acryliques/verre, multi-écrans, compatible Win+D.
- 🔄 **Mise à jour automatique** — les nouvelles versions sont téléchargées, installées et relancées seules, sans aucun clic.
- 📦 **Migration sans friction** — détecte l'ancienne installation Palisades .NET et importe conteneurs, gadgets, notes, snapshots, thèmes et réglages.
- 🌍 **Interface française et anglaise** — changement de langue à chaud dans App Settings ; les noms en chinois, japonais et coréen s'affichent avec la police de secours Microsoft YaHei.

---

## ✨ Fonctionnalités en bref

| | |
|---|---|
| 📦 **Conteneurs** | Regroupez raccourcis, fichiers et dossiers dans des boîtes redimensionnables et recolorables qui mémorisent leur position par écran et résolution. |
| 🎭 **Mode Curtain** | Transformez un conteneur en panneau coulissant ancré à un bord de l'écran — survolez pour ouvrir, éloignez la souris et il se referme. |
| 📱 **Android Folders** | Tuiles givrées de 96 px qui s'ouvrent en grille centrée, avec animations, thèmes et réglages par dossier. |
| 🧩 **Gadgets** | Horloge numérique, moniteur système, Post-it, radio web, scores de football en direct et Now Playing. |
| 🏝️ **Dynamic Island** | N'importe quel gadget en widget pilule : molette pour changer de widget, déplier, épingler à la barre des tâches ou déplacer librement. |
| 🌌 **Ambient Scene** | Pluie, orage, brouillard, aurore, neige, champ d'étoiles, braises… en direct sur votre fond d'écran, avec planning et scènes personnalisées. |
| 🎨 **Thèmes** | Presets intégrés, thèmes `.xaml` personnalisés, couleurs par conteneur, dégradés, opacité, arrondis, polices et matériaux verre. |
| 🎛️ **Macros** | Raccourcis globaux clavier, souris et Fn pour lancer des applis, fichiers, dossiers, URL, commandes et textes — avec notifications. |
| 🔒 **Private Box** | Verrouillez un conteneur par mot de passe avec verrouillage automatique et stockage chiffré. |
| 📸 **Snapshots** | Sauvegardez et restaurez toute votre disposition, capture d'écran du bureau comprise, en un clic. |
| 🪄 **Auto-organisation** | Les nouveaux raccourcis du bureau sont triés automatiquement par type : programmes, documents, images, musique, archives, liens, dossiers. |
| 🖥️ **Multi-écrans** | Un overlay sur tout le bureau virtuel, positions par écran, aimantation entre écrans, adaptation résolution et DPI. |

---

## 📦 Conteneurs et curtains

Glissez des dossiers et des fichiers dans des groupes. Renommez, recolorez, réordonnez, redimensionnez, masquez, ajustez la transparence par conteneur, filtrez le contenu, passez en liste détaillée ou restaurez toute la disposition depuis un snapshot.

Les conteneurs curtain s'ancrent en haut, en bas, à gauche ou à droite et s'ouvrent au survol ou au clic ; l'en-tête et le corps acceptent dégradés et bordures personnalisées.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-left.gif" width="400" alt="Panneau curtain ancré à gauche"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-buttom.gif" width="400" alt="Panneau curtain ancré en bas"/>
</p>

### Android folders et Folder Portals

Les tuiles façon Android s'ouvrent en grille centrée exactement là où vous cliquez, avec thèmes, animations, opacité et fermeture automatique. Les Folder Portals transforment n'importe quel dossier du disque en conteneur vivant, y compris dans un Android folder.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview-android-folders.gif" width="400" alt="Android folder qui s'ouvre"/>
</p>

---

## 🧩 Gadgets

Personnalisez, épinglez, déplacez et redimensionnez chaque gadget directement sur le bureau. Chaque plugin a sa propre page de réglages dans le dashboard.

### 📻 Radio

Plus de 40 000 stations gratuites via Radio Browser — sans clé API. Recherche, écoute rapide et favoris en pastilles. Volume, favori précédent/suivant, statut en direct, égaliseur animé, reconnexion automatique en cas de coupure.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/radio_widget.png" width="450" alt="Widget Radio"/>
</p>

### ⚽ Football

Scores en direct, prochains matchs et résultats terminés avec écussons. Suivez vos clubs et ligues, choisissez cartes sombres ou lignes classiques, cliquez un match pour les détails, et affichez éventuellement les matchs en direct sur Discord.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_darkcard.png" width="350" alt="Widget Football cartes sombres"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_classic_preview.gif" width="350" alt="Widget Football lignes classiques"/>
</p>

### 🎵 Now Playing

Suit tout ce qui se lit sur votre PC — Spotify, navigateur, n'importe quelle app. Cinq dispositions (Classic, Compact, Fluent, Taskbar, Taskbar Slim), pochette via Windows SMTC, 12 couleurs d'accent, redimensionnable, masquage auto en plein écran, épinglage en barre fine devant la barre des tâches.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/nowplaying_widget.png" width="450" alt="Widget Now Playing"/>
</p>
<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/taskbar_nowplaying.png" width="850" alt="Barre Now Playing dans la barre des tâches"/>
</p>

**Discord Rich Presence** — diffusez le morceau en cours depuis n'importe quelle source : titre, artiste, appli, minuteur, pochette, boutons cliquables, mode privé et priorité par appli avec repli automatique.

### 🕒 Horloge · Moniteur système · Post-it

Horloge numérique avec date, moniteur CPU/RAM/mémoire du processus, et Post-it riches avec cases à cocher, listes à puces/numérotées, mise en forme en ligne et sélecteur de couleurs.

---

## 🏝️ Dynamic Island

Une pilule qui héberge **n'importe quel gadget en widget** — horloge, moniteur système, radio, football, Now Playing, Post-it, et même les portails de conteneurs. Molette pour changer de widget, clic pour déplier, survol pour ouvrir.

Tout est réglable : thèmes, opacité du fond, arrondi, largeur de la pilule, sens d'ouverture, délais d'ouverture au survol, hauteur par widget, placement haut/bas, épinglage devant la barre des tâches ou déplacement libre à l'écran.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_preview_multi_widgets.gif" width="430" alt="Dynamic Island qui change de widget"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_themes_preview.gif" width="430" alt="Thèmes de la Dynamic Island"/>
</p>

---

## 🌌 Ambient Scene

Transformez votre fond d'écran en scène vivante rendue en temps réel :

- **9 scènes intégrées** : Rain, Rain 2, Thunderstorm, Thunderstorm 2, Fog, Aurora, Snow, Starfield, Embers.
- **Scènes personnalisées** créées depuis la scène en cours, avec couleurs, intensité, vitesse, vent, nuages, étoiles, rubans d'aurore, vignette et zone d'effet modifiables.
- **Planning horaire** par créneaux `HH:MM` avec passage de minuit, et fondus enchaînés entre scènes ou vers `None`.
- **Cible au choix** : overlay derrière vos icônes, fond transparent, ou fenêtre dédiée en plein écran.
- **Carte Now Playing optionnelle** avec contrôles et barre de progression cliquable dans la scène.
- Cadence adaptée à l'inactivité : passage à 10 FPS après 60 s sans entrée.

---

## 🎛️ Macros et Private Box

Créez des raccourcis globaux depuis le dashboard : combinaisons clavier, boutons de souris, `Fn`, `Menu`, ou modificateur + souris. Actions : lancer une appli, ouvrir un fichier/dossier/URL, envoyer un raccourci clavier, exécuter une commande CMD/PowerShell, ou taper un texte multiligne dans la fenêtre active. Notification et son optionnels au déclenchement.

Les conteneurs privés peuvent être protégés par mot de passe, se verrouiller automatiquement après un délai réglable, et se verrouiller/déverrouiller depuis le dashboard ou la zone de notification.

---

## 🖥️ Dashboard

Tout se configure depuis le dashboard Arctic Shelter : conteneurs, défauts, réglages du bureau, snapshots, thèmes, plugins, Dynamic Island, macros, Ambient Scene et App Settings.

- **Barre latérale** avec recherche globale dans tous les réglages.
- **Panneau Catégories** sur chaque page : cliquez sur **Catégories** pour parcourir les cartes de la page et sauter directement au réglage exact avec surbrillance.
- **Recherche de page** avec mode Strict et navigation entre résultats (`1/5`, `2/5`, ...).
- **Tout créer** depuis le menu `New +` : conteneurs, gadgets, notes, Android folders, boutons SVG.
- **Sauvegarde / Restauration / Export / Import** avec export JSON sélectif et format compatible .NET.
- **Auto-backup** toutes les 5 minutes (20 derniers fichiers conservés) et snapshots automatiques au changement de résolution.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_dashboard.png" width="650" alt="Dashboard Palisades"/>
</p>

---

## 🚀 Démarrage rapide

1. Téléchargez `Palisades_setup.exe` (installeur) ou `palisades-rust-portable.zip` depuis les [Releases](https://github.com/Walkoud/Palisades/releases).
2. Installez et lancez — Palisades vit dans la zone de notification.
3. Glissez des raccourcis, fichiers ou dossiers du bureau dans un conteneur.
4. Clic droit sur l'en-tête d'un conteneur pour le renommer, le recolorer, le redimensionner ou l'ajuster.
5. Ouvrez le **Dashboard** depuis l'icône de notification (`F9` l'affiche/masque) pour les réglages globaux.
6. Activez **Start with Windows** dans App Settings pour le garder en arrière-plan.

> **Alerte SmartScreen / antivirus ?** Les builds ne sont pas signés (pas de certificat payant), Windows peut donc afficher « Éditeur inconnu ». Cliquez sur *Informations complémentaires → Exécuter quand même*. Le code source et le workflow CI sont publics.

### Mise à niveau depuis la version .NET

Lancez simplement l'installeur Rust. Il détecte l'ancienne installation Palisades, la désinstalle silencieusement, conserve vos données `%LOCALAPPDATA%\Palisades` et importe conteneurs, gadgets, snapshots, thèmes, notes et réglages au premier démarrage. L'import/export manuel reste disponible dans **App Settings → Backup & Administration**.

---

## 🔄 Mises à jour automatiques

Palisades se met à jour tout seul, **sans aucune action manuelle** :

- Vérifie les releases GitHub au démarrage et toutes les 6 heures.
- Seules les releases Rust (`rust-vX.Y.Z`) sont prises en compte ; les releases `.NET` sont ignorées.
- Télécharge `Palisades_setup.exe` silencieusement en arrière-plan.
- L'installe silencieusement et **se relance automatiquement** en mode bureau (overlay seul, dashboard fermé) — aucun clic nécessaire.
- Anti-boucle : si une tentative échoue, la même version n'est pas retentée avant 30 minutes ; un bouton manuel **Restart & update** reste disponible dans App Settings → Updates.

---

## 📁 Fichiers et chemins

| Quoi | Où |
|---|---|
| Configuration | `%APPDATA%\Palisades\config.json` |
| Sauvegardes automatiques | `%APPDATA%\Palisades\backups\` |
| Thèmes / plugins / snapshots personnalisés | `%APPDATA%\Palisades\Themes`, `Plugins`, `snapshots\` |
| Journal de crash | `%APPDATA%\Palisades\crash.log` |
| Marqueur de tentative de mise à jour | `%APPDATA%\Palisades\update_attempt.json` |
| Programme installé | `%LOCALAPPDATA%\Programs\Palisades\Palisades.exe` |
| Installeur de mise à jour téléchargé | `%TEMP%\Palisades_update_setup.exe` |
| Entrée de démarrage auto | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Palisades` |

---

## 🛠️ Compiler depuis les sources

Prérequis : Rust stable (édition 2021), Windows 10/11 x64. Pour l'installeur : Inno Setup 6.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

Le binaire est produit dans `target/release/palisades.exe`.
Pour l'installeur, compilez `installer/Palisades.iss` avec Inno Setup (`ISCC.exe`) ; le résultat est `dist/Palisades_setup.exe`.

Les releases sont publiées automatiquement par `.github/workflows/release-rust.yml` quand un tag `rust-v*` est poussé.

---

## 📚 Documentation

| Document | Contenu |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Modules, fenêtres de rendu, threads, flux de données, persistance |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Décisions d'architecture (ADR, dans l'ordre) |
| [docs/PERF.md](docs/PERF.md) | Budget de performance, mesures, règles de repaint |
| [docs/GADGETS.md](docs/GADGETS.md) | Spécifications des gadgets |
| [docs/IMPORT.md](docs/IMPORT.md) | Règles d'import et de migration depuis .NET |
| [docs/MENUS_DOTNET_RUST.md](docs/MENUS_DOTNET_RUST.md) | Correspondance des menus contextuels |
| [docs/COVERAGE_DOTNET_RUST.md](docs/COVERAGE_DOTNET_RUST.md) | Couverture des fonctionnalités .NET → Rust |
| [docs/WORKFLOW_IA.md](docs/WORKFLOW_IA.md) | Workflow de développement assisté par IA |
| [CHANGELOG.md](CHANGELOG.md) | Historique version par version |
| [TODO.md](TODO.md) | Feuille de route et parties livrées |

---

## 🧰 Construit avec

- [Rust](https://www.rust-lang.org/) 2021
- [egui / eframe](https://github.com/emilk/egui) — interface native immédiate (rendu glow)
- [`windows`](https://github.com/microsoft/windows-rs) — API Win32, DWM, COM, SMTC, Shell
- [rodio](https://github.com/RustAudio/rodio) — lecture audio en streaming
- [ureq](https://github.com/algesten/ureq) — HTTP léger pour Radio, Football, Discord et mises à jour
- [serde](https://serde.rs/) — configuration et sauvegardes JSON

---

## Crédits

- Palisades .NET original : [Walkoud](https://github.com/Walkoud), avec les contributions de [Xstoudi](https://github.com/Xstoudi).
- Inspiré par [NoFences de Twometer](https://github.com/Twometer/NoFences) et [Stardock Fences](https://www.stardock.com/products/fences/).

## Licence

[MIT](LICENSE) — libre d'utilisation, de modification et de partage.

---

<p align="center">
  <a href="https://buymeacoffee.com/walkoud"><img alt="Buy me a coffee" src="assets/icons/coffee.png" width="22"/> Buy me a coffee</a>
</p>

## Star History

[![Star History Chart](https://api.star-history.com/chart?repos=walkoud/palisades&type=date&legend=top-left)](https://www.star-history.com/?repos=walkoud%2Fpalisades&type=date&legend=top-left)
