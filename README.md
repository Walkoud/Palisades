# Palisades — Your desktop, finally organized

<p align="center">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/github/license/Walkoud/Palisades?style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/Walkoud/Palisades?filter=rust-v*&label=release&style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Walkoud/Palisades/total?style=flat-square"/></a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white&style=flat-square"/>
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-0078D4?style=flat-square"/>
</p>

<p align="center">
  <img src="docs/screenshots/dashboard.png" width="860" alt="Palisades dashboard"/>
</p>

<p align="center">
  <b>Containers</b> for your icons · <b>live gadgets</b> on your wallpaper · <b>ambient scenes</b> · <b>total theming</b>.
</p>

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/releases"><b>⬇ Download the latest release</b></a>
  &nbsp;·&nbsp;
  <a href="README.fr.md">🇫🇷 Lire en français</a>
  &nbsp;·&nbsp;
  <a href="#-quick-start">Quick start</a>
</p>

Palisades organizes your Windows desktop: group shortcuts and files into containers on the wallpaper, add live widgets, and make the whole desktop yours. This is the native Rust rewrite of the original .NET Palisades — one lightweight executable, no .NET runtime, no WebView, and updates install themselves.

---

## 📦 Containers & curtains

Drag folders and files into groups. Rename, recolor, reorder, resize, hide, tune transparency per container, filter contents or restore the layout from a snapshot.

Curtain containers dock to any screen edge and slide open on hover:

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-left.gif" width="400" alt="Curtain panel docked left"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-buttom.gif" width="400" alt="Curtain panel docked bottom"/>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_containers_gadgets.png" width="850" alt="Containers and gadgets on the desktop"/>
</p>

### Android folders & Folder Portals

Frosted Android-style tiles expand into a centered grid exactly where you click. Folder Portals turn any folder on disk into a live container, including inside Android folders.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview-android-folders.gif" width="420" alt="Android folder expanding"/>
</p>

---

## 🧩 Gadgets

### 📻 Radio

40,000+ free stations via Radio Browser, no API key. Search, pin favorites, volume, animated equalizer, auto-reconnect, optional Now Playing and Discord integration.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/radio_widget.png" width="450" alt="Radio widget"/>
</p>

### ⚽ Football

Live scores, fixtures and results with team crests, followed clubs, dark cards or classic rows, match details on click.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_darkcard.png" width="350" alt="Football widget dark cards"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_classic_preview.gif" width="350" alt="Football widget classic rows"/>
</p>

### 🎵 Now Playing & Discord Rich Presence

Follows whatever plays on your PC via Windows SMTC. Five layouts (Classic, Compact, Fluent, Taskbar, Taskbar Slim), album cover, accent colors, auto-hide in fullscreen, optional slim bar pinned in front of the taskbar.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/nowplaying_widget.png" width="450" alt="Now Playing widget"/>
</p>
<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/taskbar_nowplaying.png" width="850" alt="Now Playing taskbar bar"/>
</p>

Discord Rich Presence broadcasts the track playing from any source — title, artist, app, elapsed timer, cover art, buttons and private mode:

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/discord-presence-profile-screenshot.png" width="300" alt="Discord Rich Presence"/>
</p>

Clock, System Monitor and rich Post-it notes complete the gadget set.

---

## 🏝️ Dynamic Island

One pill hosting any gadget as a widget — clock, system monitor, radio, football, Now Playing, Post-it, even container portals. Scroll to switch widgets, click to expand, hover to open. Pin it in front of the taskbar or drag it anywhere.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_preview_multi_widgets.gif" width="420" alt="Dynamic Island switching widgets"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_themes_preview.gif" width="420" alt="Dynamic Island themes"/>
</p>

---

## 🌌 Ambient Scene

Nine live wallpaper scenes — Rain, Rain 2, Thunderstorm, Thunderstorm 2, Fog, Aurora, Snow, Starfield, Embers — plus custom scenes, hourly schedules and crossfades.

<p align="center">
  <img src="docs/screenshots/ambient-scene.jpg" width="860" alt="Ambient Scene aurora with Dynamic Island"/>
</p>

---

## 🎛️ Macros, Private Box & Dashboard

Global keyboard/mouse/Fn shortcuts for apps, files, folders, URLs, commands and text snippets. Password-lock any container with Private Box. Everything is configured from the Arctic Shelter dashboard with themes, `.xaml` support, glass materials, snapshots, auto-sorting and backup/export.

<p align="center">
  <img src="docs/screenshots/dashboard-containers.png" width="420" alt="Containers settings"/>
  <img src="docs/screenshots/dashboard-themes.png" width="420" alt="Themes Manager"/>
</p>

Multi-monitor, Win+D safe, drag & drop, CJK name rendering, tray icon, English/French UI.

---

## 🚀 Quick start

1. Download `Palisades_setup.exe` or `palisades-rust-portable.zip` from [Releases](https://github.com/Walkoud/Palisades/releases).
2. Optional integrity check: each release ships a matching `.sha256` file. Run `Get-FileHash Palisades_setup.exe -Algorithm SHA256` (or `certutil -hashfile Palisades_setup.exe SHA256`) and compare it with the hash in `Palisades_setup.exe.sha256`.
3. Install and launch — Palisades lives in the system tray.
4. Drag shortcuts, files or folders into a container; right-click a container header to customize it.
5. Press `F9` (or click the tray icon) to open the Dashboard.

> **SmartScreen warning?** Builds are unsigned, so Windows may show "Unknown publisher" — click *More info → Run anyway*.

Upgrading from the original Palisades .NET? Just run the installer: it silently replaces the old version and imports containers, gadgets, snapshots, themes and settings on first launch.

---

## 🔄 Automatic updates

Palisades checks GitHub Releases at startup and every 6 hours. When a new Rust version is out, it downloads the installer, installs it silently and restarts itself — no clicks. If an attempt fails, the same version is not retried for 30 minutes.

---

## 🛠️ Build from source

Requires Rust stable (2021) on Windows 10/11 x64. The installer is built with Inno Setup 6 from `installer/Palisades.iss`.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

The binary is written to `target/release/palisades.exe`. Releases are published automatically by `.github/workflows/release-rust.yml` when a `rust-v*` tag is pushed.

---

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md) — modules, windows, threads, data flow
- [Decisions](docs/DECISIONS.md) — every architecture choice, logged as ADRs
- [Performance](docs/PERF.md) — budget, measurements and repaint rules
- [Changelog](CHANGELOG.md) — release-by-release history

Built with [Rust](https://www.rust-lang.org/), [egui / eframe](https://github.com/emilk/egui), [`windows`](https://github.com/microsoft/windows-rs), [rodio](https://github.com/RustAudio/rodio) and [ureq](https://github.com/algesten/ureq).

## Credits & license

Original Palisades .NET by [Walkoud](https://github.com/Walkoud), with contributions from [Xstoudi](https://github.com/Xstoudi). Inspired by [Twometer's NoFences](https://github.com/Twometer/NoFences) and [Stardock Fences](https://www.stardock.com/products/fences/).

[MIT](LICENSE) — free to use, modify and share.

<p align="center">
  <a href="https://buymeacoffee.com/walkoud"><img alt="Buy me a coffee" src="assets/icons/coffee.png" width="22"/> Buy me a coffee</a>
</p>

## Star History

[![Star History Chart](https://api.star-history.com/chart?repos=walkoud/palisades&type=date&legend=top-left)](https://www.star-history.com/?repos=walkoud%2Fpalisades&type=date&legend=top-left)
