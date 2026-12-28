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

## Preview

<p align="center">
  <img src="docs/screenshots/ambient-scene.jpg" width="860" alt="Ambient Scene with Dynamic Island on the desktop"/>
</p>

<p align="center">
  <img src="docs/screenshots/dashboard-containers.png" width="420" alt="Containers settings"/>
  <img src="docs/screenshots/dashboard-themes.png" width="420" alt="Themes Manager"/>
</p>

---

## What's inside

- **Containers & curtains** — group shortcuts, files and folders into resizable, recolorable boxes; dock them to any screen edge as hover-opening curtains.
- **Android folders & Folder Portals** — frosted tiles that expand into a centered grid; turn any folder on disk into a live container.
- **Gadgets** — digital clock, system monitor, Post-it notes, Radio (40,000+ stations), Football scores (ESPN) and Now Playing with Discord Rich Presence.
- **Dynamic Island** — any gadget as a pill widget: scroll between widgets, expand, pin to the taskbar or drag it anywhere.
- **Ambient Scene** — 9 live wallpaper scenes (Rain, Thunderstorm, Fog, Aurora, Snow, Starfield, Embers…) with schedules, crossfades and custom scenes.
- **Macros & Private Box** — global keyboard/mouse shortcuts for apps, files, URLs, commands and text snippets; password-locked containers.
- **Dashboard & themes** — built-in and `.xaml` themes, glass materials, snapshots, automatic sorting of new desktop shortcuts, JSON backup/export.
- **Desktop-ready** — multi-monitor, Win+D safe, drag & drop, CRT/LCD-crisp CJK names, tray icon, English/French UI.

---

## 🚀 Quick start

1. Download `Palisades_setup.exe` or `palisades-rust-portable.zip` from [Releases](https://github.com/Walkoud/Palisades/releases).
2. Install and launch — Palisades lives in the system tray.
3. Drag shortcuts, files or folders into a container; right-click a container header to customize it.
4. Press `F9` (or click the tray icon) to open the Dashboard.

> **SmartScreen warning?** Builds are unsigned, so Windows may show "Unknown publisher" — click *More info → Run anyway*.

Upgrading from the original Palisades .NET? Just run the installer: it silently replaces the old version and imports containers, gadgets, snapshots, themes and settings on first launch. Manual import/export is in **App Settings → Backup & Administration**.

---

## 🔄 Automatic updates

Palisades checks GitHub Releases at startup and every 6 hours. When a new Rust version is out, it downloads the installer, installs it silently and restarts itself — no clicks. If an attempt fails, the same version is not retried for 30 minutes; a manual fallback button stays available in **App Settings → Updates**.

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
