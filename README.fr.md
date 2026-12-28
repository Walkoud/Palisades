# Palisades — Votre bureau, enfin organisé

<p align="center">
  <a href="LICENSE"><img alt="Licence MIT" src="https://img.shields.io/github/license/Walkoud/Palisades?style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Dernière version" src="https://img.shields.io/github/v/release/Walkoud/Palisades?filter=rust-v*&label=version&style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/Walkoud/Palisades/total?style=flat-square"/></a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white&style=flat-square"/>
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-0078D4?style=flat-square"/>
</p>

<p align="center">
  <img src="docs/screenshots/dashboard.png" width="860" alt="Dashboard Palisades"/>
</p>

<p align="center">
  Des <b>conteneurs</b> pour vos icônes · des <b>gadgets en direct</b> sur votre fond d'écran · des <b>scènes ambiantes</b> · un <b>thème total</b>.
</p>

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/releases"><b>⬇ Télécharger la dernière version</b></a>
  &nbsp;·&nbsp;
  <a href="README.md">🇬🇧 Read in English</a>
  &nbsp;·&nbsp;
  <a href="#-démarrage-rapide">Démarrage rapide</a>
</p>

Palisades organise votre bureau Windows : regroupez raccourcis et fichiers dans des conteneurs sur le fond d'écran, ajoutez des widgets en direct et personnalisez tout. C'est la réécriture native en Rust du Palisades .NET d'origine — un seul exécutable léger, pas de runtime .NET, pas de WebView, et les mises à jour s'installent seules.

---

## 📦 Conteneurs et curtains

Glissez dossiers et fichiers dans des groupes. Renommez, recolorez, réordonnez, redimensionnez, masquez, ajustez la transparence par conteneur, filtrez le contenu ou restaurez la disposition depuis un snapshot.

Les conteneurs curtain s'ancrent à n'importe quel bord de l'écran et s'ouvrent au survol :

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-left.gif" width="400" alt="Panneau curtain ancré à gauche"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-buttom.gif" width="400" alt="Panneau curtain ancré en bas"/>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_containers_gadgets.png" width="850" alt="Conteneurs et gadgets sur le bureau"/>
</p>

### Android folders et Folder Portals

Les tuiles givrées façon Android s'ouvrent en grille centrée exactement là où vous cliquez. Les Folder Portals transforment n'importe quel dossier du disque en conteneur vivant, y compris dans un Android folder.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview-android-folders.gif" width="420" alt="Android folder qui s'ouvre"/>
</p>

---

## 🧩 Gadgets

### 📻 Radio

Plus de 40 000 stations gratuites via Radio Browser, sans clé API. Recherche, favoris en pastilles, volume, égaliseur animé, reconnexion automatique, intégration Now Playing et Discord en option.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/radio_widget.png" width="450" alt="Widget Radio"/>
</p>

### ⚽ Football

Scores en direct, calendrier et résultats avec écussons, clubs suivis, cartes sombres ou lignes classiques, détails au clic.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_darkcard.png" width="350" alt="Widget Football cartes sombres"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_classic_preview.gif" width="350" alt="Widget Football lignes classiques"/>
</p>

### 🎵 Now Playing et Discord Rich Presence

Suit tout ce qui se lit sur votre PC via Windows SMTC. Cinq dispositions (Classic, Compact, Fluent, Taskbar, Taskbar Slim), pochette, couleurs d'accent, masquage auto en plein écran, barre fine épinglée devant la barre des tâches en option.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/nowplaying_widget.png" width="450" alt="Widget Now Playing"/>
</p>
<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/taskbar_nowplaying.png" width="850" alt="Barre Now Playing dans la barre des tâches"/>
</p>

Discord Rich Presence diffuse le morceau en cours depuis n'importe quelle source — titre, artiste, appli, minuteur, pochette, boutons et mode privé :

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/discord-presence-profile-screenshot.png" width="300" alt="Discord Rich Presence"/>
</p>

Horloge, moniteur système et Post-it riches complètent la gamme.

---

## 🏝️ Dynamic Island

Une pilule qui héberge n'importe quel gadget en widget — horloge, moniteur système, radio, football, Now Playing, Post-it, et même les portails de conteneurs. Molette pour changer de widget, clic pour déplier, survol pour ouvrir. Épinglable devant la barre des tâches ou déplaçable librement.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_preview_multi_widgets.gif" width="420" alt="Dynamic Island qui change de widget"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_themes_preview.gif" width="420" alt="Thèmes de la Dynamic Island"/>
</p>

---

## 🌌 Ambient Scene

Neuf scènes vivantes — Rain, Rain 2, Thunderstorm, Thunderstorm 2, Fog, Aurora, Snow, Starfield, Embers — plus les scènes personnalisées, planning horaire et fondus enchaînés.

<p align="center">
  <img src="docs/screenshots/ambient-scene.jpg" width="860" alt="Ambient Scene aurore avec la Dynamic Island"/>
</p>

---

## 🎛️ Macros, Private Box et Dashboard

Raccourcis globaux clavier/souris/Fn pour applis, fichiers, dossiers, URL, commandes et textes. Verrouillez n'importe quel conteneur par mot de passe avec Private Box. Tout se configure depuis le dashboard Arctic Shelter : thèmes, support `.xaml`, matériaux verre, snapshots, tri automatique et sauvegarde/export.

<p align="center">
  <img src="docs/screenshots/dashboard-containers.png" width="420" alt="Réglages des conteneurs"/>
  <img src="docs/screenshots/dashboard-themes.png" width="420" alt="Themes Manager"/>
</p>

Multi-écrans, compatible Win+D, glisser-déposer, noms CJK lisibles, icône de notification, interface française/anglaise.

---

## 🚀 Démarrage rapide

1. Téléchargez `Palisades_setup.exe` ou `palisades-rust-portable.zip` depuis les [Releases](https://github.com/Walkoud/Palisades/releases).
2. Vérification d'intégrité facultative : chaque release fournit un fichier `.sha256` assorti. Lancez `Get-FileHash Palisades_setup.exe -Algorithm SHA256` (ou `certutil -hashfile Palisades_setup.exe SHA256`) et comparez avec l'empreinte dans `Palisades_setup.exe.sha256`.
3. Installez et lancez — Palisades vit dans la zone de notification.
4. Glissez des raccourcis, fichiers ou dossiers dans un conteneur ; clic droit sur l'en-tête pour le personnaliser.
5. Appuyez sur `F9` (ou cliquez l'icône de notification) pour ouvrir le Dashboard.

> **Alerte SmartScreen ?** Les builds ne sont pas signés, Windows peut afficher « Éditeur inconnu » — cliquez sur *Informations complémentaires → Exécuter quand même*.

Vous venez du Palisades .NET ? Lancez simplement l'installeur : il remplace silencieusement l'ancienne version et importe conteneurs, gadgets, snapshots, thèmes et réglages au premier démarrage.

---

## 🔄 Mises à jour automatiques

Palisades vérifie les releases GitHub au démarrage et toutes les 6 heures. Quand une nouvelle version Rust sort, il télécharge l'installeur, l'installe silencieusement et redémarre tout seul — aucun clic. En cas d'échec, la même version n'est pas retentée avant 30 minutes.

---

## 🛠️ Compiler depuis les sources

Prérequis : Rust stable (édition 2021), Windows 10/11 x64. L'installeur est construit avec Inno Setup 6 depuis `installer/Palisades.iss`.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

Le binaire est produit dans `target/release/palisades.exe`. Les releases sont publiées automatiquement par `.github/workflows/release-rust.yml` quand un tag `rust-v*` est poussé.

---

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md) — modules, fenêtres, threads, flux de données
- [Décisions](docs/DECISIONS.md) — chaque choix d'architecture, consigné en ADR
- [Performances](docs/PERF.md) — budget, mesures et règles de repaint
- [Changelog](CHANGELOG.md) — historique version par version

Construit avec [Rust](https://www.rust-lang.org/), [egui / eframe](https://github.com/emilk/egui), [`windows`](https://github.com/microsoft/windows-rs), [rodio](https://github.com/RustAudio/rodio) et [ureq](https://github.com/algesten/ureq).

## Crédits et licence

Palisades .NET original par [Walkoud](https://github.com/Walkoud), avec les contributions de [Xstoudi](https://github.com/Xstoudi). Inspiré par [NoFences de Twometer](https://github.com/Twometer/NoFences) et [Stardock Fences](https://www.stardock.com/products/fences/).

[MIT](LICENSE) — libre d'utilisation, de modification et de partage.

<p align="center">
  <a href="https://buymeacoffee.com/walkoud"><img alt="Buy me a coffee" src="assets/icons/coffee.png" width="22"/> Buy me a coffee</a>
</p>

## Star History

[![Star History Chart](https://api.star-history.com/chart?repos=walkoud/palisades&type=date&legend=top-left)](https://www.star-history.com/?repos=walkoud%2Fpalisades&type=date&legend=top-left)
