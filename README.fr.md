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

## Aperçu

<p align="center">
  <img src="docs/screenshots/ambient-scene.jpg" width="860" alt="Ambient Scene avec la Dynamic Island sur le bureau"/>
</p>

<p align="center">
  <img src="docs/screenshots/dashboard-containers.png" width="420" alt="Réglages des conteneurs"/>
  <img src="docs/screenshots/dashboard-themes.png" width="420" alt="Themes Manager"/>
</p>

---

## Ce qu'il y a dedans

- **Conteneurs et curtains** — regroupez raccourcis, fichiers et dossiers dans des boîtes redimensionnables et recolorables ; ancrez-les à un bord de l'écran en panneaux coulissants.
- **Android folders et Folder Portals** — tuiles givrées qui s'ouvrent en grille centrée ; transformez n'importe quel dossier en conteneur vivant.
- **Gadgets** — horloge, moniteur système, Post-it, Radio (40 000+ stations), scores Football (ESPN) et Now Playing avec Discord Rich Presence.
- **Dynamic Island** — n'importe quel gadget en widget pilule : molette pour changer, déplier, épingler à la barre des tâches ou déplacer librement.
- **Ambient Scene** — 9 scènes animées (pluie, orage, brouillard, aurore, neige, étoiles, braises…) avec planning, fondus et scènes personnalisées.
- **Macros et Private Box** — raccourcis globaux clavier/souris pour applis, fichiers, URL, commandes et textes ; conteneurs verrouillés par mot de passe.
- **Dashboard et thèmes** — thèmes intégrés et `.xaml`, matériaux verre, snapshots, tri automatique des nouveaux raccourcis, sauvegarde/export JSON.
- **Prêt pour le bureau** — multi-écrans, compatible Win+D, glisser-déposer, noms CJK lisibles, icône de notification, interface française/anglaise.

---

## 🚀 Démarrage rapide

1. Téléchargez `Palisades_setup.exe` ou `palisades-rust-portable.zip` depuis les [Releases](https://github.com/Walkoud/Palisades/releases).
2. Installez et lancez — Palisades vit dans la zone de notification.
3. Glissez des raccourcis, fichiers ou dossiers dans un conteneur ; clic droit sur l'en-tête pour le personnaliser.
4. Appuyez sur `F9` (ou cliquez l'icône de notification) pour ouvrir le Dashboard.

> **Alerte SmartScreen ?** Les builds ne sont pas signés, Windows peut afficher « Éditeur inconnu » — cliquez sur *Informations complémentaires → Exécuter quand même*.

Vous venez du Palisades .NET ? Lancez simplement l'installeur : il remplace silencieusement l'ancienne version et importe conteneurs, gadgets, snapshots, thèmes et réglages au premier démarrage. L'import/export manuel reste dans **App Settings → Backup & Administration**.

---

## 🔄 Mises à jour automatiques

Palisades vérifie les releases GitHub au démarrage et toutes les 6 heures. Quand une nouvelle version Rust sort, il télécharge l'installeur, l'installe silencieusement et redémarre tout seul — aucun clic. En cas d'échec, la même version n'est pas retentée avant 30 minutes ; un bouton manuel reste disponible dans **App Settings → Updates**.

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
