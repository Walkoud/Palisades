# Palisades — Your desktop, finally organized

<p align="center">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/github/license/Walkoud/Palisades?style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/Walkoud/Palisades?filter=rust-v*&label=release&style=flat-square"/></a>
  <a href="https://github.com/Walkoud/Palisades/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Walkoud/Palisades/total?style=flat-square"/></a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white&style=flat-square"/>
  <img alt="Windows 10+" src="https://img.shields.io/badge/Windows-10%2B-0078D4?style=flat-square"/>
  <img alt="No .NET / No WebView" src="https://img.shields.io/badge/.NET%20%2F%20WebView-none-22c55e?style=flat-square"/>
</p>

<p align="center">
  <img src="assets/logo.png" width="112" alt="Palisades logo"/>
</p>

<p align="center">
  <b>Containers</b> for your icons · <b>live gadgets</b> on your wallpaper · <b>ambient scenes</b> · <b>total theming</b> · zero clutter.
</p>

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/releases"><b>⬇ Download the latest release</b></a>
  &nbsp;·&nbsp;
  <a href="README.fr.md">🇫🇷 Lire en français</a>
  &nbsp;·&nbsp;
  <a href="#-quick-start">Quick start</a>
  &nbsp;·&nbsp;
  <a href="docs/DECISIONS.md">Documentation</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/palisade_github.jpg" width="850" alt="Palisades desktop"/>
</p>

---

## Why Palisades Rust?

Palisades Rust is a native rewrite of the original .NET/WPF Palisades. Same desktop-organizing magic, rebuilt from scratch as a single Windows executable: **no .NET runtime, no Electron, no WebView**, native Win32/DWM/COM everywhere.

- 🪶 **Light on your PC** — event-driven repaint, no polling loop, bounded icon caches, native rendering.
- 🖥️ **Made for Windows 10/11 x64** — desktop overlay, tray icon, acrylic/glass surfaces, multi-monitor, Win+D safe.
- 🔄 **Self-updating** — new releases are downloaded, installed and relaunched automatically, no clicks needed.
- 📦 **Zero-friction migration** — detects the old Palisades .NET install and imports containers, gadgets, notes, snapshots, themes and settings.
- 🌍 **English & French UI** — switch language live from App Settings; Chinese, Japanese and Korean names render with Microsoft YaHei fallback.

---

## ✨ Features at a glance

| | |
|---|---|
| 📦 **Containers** | Group shortcuts, files and folders into resizable, recolorable boxes that remember their position on every monitor and resolution. |
| 🎭 **Curtain mode** | Turn any container into a sliding panel docked to a screen edge — hover to open, move away and it slides shut. |
| 📱 **Android Folders** | Frosted 96 px tiles that expand into a centered grid with animations, themes and per-folder settings. |
| 🧩 **Gadgets** | Digital clock, system monitor, Post-it notes, web radio, live football scores and Now Playing. |
| 🏝️ **Dynamic Island** | Any gadget as a pill widget: scroll between widgets, expand, pin to taskbar or drag anywhere. |
| 🌌 **Ambient Scene** | Rain, Thunderstorm, Fog, Aurora, Snow, Starfield, Embers… live on your wallpaper, with schedules and custom scenes. |
| 🎨 **Theming** | Built-in presets, custom `.xaml` themes, per-container colors, gradients, opacity, radius, fonts and glass materials. |
| 🎛️ **Macros** | Global keyboard, mouse and Fn shortcuts for apps, files, folders, URLs, commands and text snippets — with notifications. |
| 🔒 **Private Box** | Password-lock any container with auto-lock and encrypted storage. |
| 📸 **Snapshots** | Save and restore your whole layout, including desktop screenshots, in one click. |
| 🪄 **Auto-organize** | New desktop shortcuts are sorted automatically by type: programs, documents, images, music, archives, links, folders. |
| 🖥️ **Multi-monitor** | One overlay across the virtual desktop, per-screen positions, cross-monitor snapping, adaptive to resolution and DPI. |

---

## 📦 Containers & curtains

Drag folders and files into groups. Rename, recolor, reorder, resize, hide, tune transparency per container, filter contents, switch to a detailed list, or restore the whole layout from a snapshot.

Curtain containers dock to the top, bottom, left or right edge and open on hover or click; the header and body can use gradients and custom borders.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-left.gif" width="400" alt="Curtain panel docked left"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-buttom.gif" width="400" alt="Curtain panel docked bottom"/>
</p>

### Android folders & Folder Portals

Frosted Android-style tiles expand into a centered grid exactly where you click, with custom themes, animations, opacity and auto-close. Folder Portals turn any folder on disk into a live container, including inside Android folders.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview-android-folders.gif" width="400" alt="Android folder expanding"/>
</p>

---

## 🧩 Gadgets

Personalize, pin, drag and resize every gadget right on the desktop. Each plugin has its own settings page in the dashboard.

### 📻 Radio

Stream 40,000+ stations free via Radio Browser — no API key. Search, preview and pin favorites as chips. Volume slider, previous/next favorite, live status, animated equalizer, auto-reconnect on stream errors.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/radio_widget.png" width="450" alt="Radio widget"/>
</p>

### ⚽ Football

Live scores, upcoming fixtures and finished results with team crests. Follow your clubs and leagues, pick dark cards or classic rows, click a match for details, and optionally show live games on Discord.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_darkcard.png" width="350" alt="Football widget dark cards"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_classic_preview.gif" width="350" alt="Football widget classic rows"/>
</p>

### 🎵 Now Playing

Follows whatever plays on your PC — Spotify, browser, any app. Five layouts (Classic, Compact, Fluent, Taskbar, Taskbar Slim), album cover from Windows SMTC, 12 accent colors, resizable, auto-hides in fullscreen, pins as a slim bar in front of the taskbar.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/nowplaying_widget.png" width="450" alt="Now Playing widget"/>
</p>
<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/taskbar_nowplaying.png" width="850" alt="Now Playing taskbar bar"/>
</p>

**Discord Rich Presence** — broadcast the track playing from any source: title, artist, app, elapsed timer, cover art, clickable buttons, private mode and per-app priority with automatic fallback.

### 🕒 Clock · System Monitor · Post-it

Digital clock with date, CPU/RAM/process memory monitor, and rich Post-it notes with checklists, bullet/numbered lists, inline formatting and color picker.

---

## 🏝️ Dynamic Island

One pill hosting **any gadget as a widget** — clock, system monitor, radio, football, Now Playing, Post-it, even container portals. Scroll to switch widgets, click to expand, hover to open.

Customize everything: themes, background opacity, corner radius, pill width, expand direction, expand-on-hover delays, per-widget height, bottom/top placement, pin in front of the taskbar or drag it freely around the screen.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_preview_multi_widgets.gif" width="430" alt="Dynamic Island switching widgets"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_themes_preview.gif" width="430" alt="Dynamic Island themes"/>
</p>

---

## 🌌 Ambient Scene

Turn your wallpaper into a living scene rendered in real time:

- **9 built-in scenes**: Rain, Rain 2, Thunderstorm, Thunderstorm 2, Fog, Aurora, Snow, Starfield, Embers.
- **Custom scenes** created from the current scene, with editable colors, intensity, speed, wind, clouds, stars, aurora ribbons, vignette and effect zone.
- **Scheduled playback** by `HH:MM` time slots with night wrapping, plus crossfades between scenes and `None`.
- **Target choice**: overlay behind your icons, transparent background, or a dedicated fullscreen window.
- **Optional Now Playing card** with controls and clickable seek bar inside the scene.
- Idle-aware frame limiter: smoothly drops to 10 FPS after 60 s without input.

---

## 🎛️ Macros & Private Box

Create global hotkeys from the dashboard: keyboard combinations, mouse buttons, `Fn`, `Menu` and modifier + mouse combos. Actions include launching apps, opening files/folders/URLs, sending arbitrary keyboard shortcuts, running CMD/PowerShell commands, and typing multiline text into the active window. Optional tray notification and sound on trigger.

Private containers can be password-protected, auto-lock after a configurable delay, and lock/unlock from the dashboard or tray.

---

## 🖥️ Dashboard

Everything is configurable from the Arctic Shelter dashboard: containers, defaults, desk settings, snapshots, themes, plugins, Dynamic Island, macros, Ambient Scene and App Settings.

- **Sidebar** with global search across every setting.
- **Categories panel** on each page: click **Categories** to browse the page's cards and jump straight to the exact setting with a highlight.
- **Page search** with Strict mode and match navigation (`1/5`, `2/5`, ...).
- **Create anything** from the `New +` menu: containers, gadgets, notes, Android folders, SVG buttons.
- **Backup / Restore / Export / Import** with selective JSON export and .NET-compatible format.
- **Auto-backup** every 5 minutes (last 20 files kept), plus auto-snapshots on resolution changes.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_dashboard.png" width="650" alt="Palisades dashboard"/>
</p>

---

## 🚀 Quick start

1. Download `Palisades_setup.exe` (installer) or `palisades-rust-portable.zip` from [Releases](https://github.com/Walkoud/Palisades/releases).
2. Install and launch — Palisades lives in your system tray.
3. Drag desktop shortcuts, files or folders into a container.
4. Right-click a container header to rename, recolor, resize or tweak it.
5. Open the **Dashboard** from the tray icon (`F9` toggles it) for global settings.
6. Enable **Start with Windows** in App Settings to keep it running discreetly.

> **SmartScreen / antivirus warning?** The builds are unsigned (no paid code-signing certificate), so Windows may show "Unknown publisher". Click *More info → Run anyway*. The source and CI workflow are public.

### Upgrading from the .NET version

Just run the Rust installer. It detects the old Palisades installation, uninstalls it silently, keeps your `%LOCALAPPDATA%\Palisades` data and imports containers, gadgets, snapshots, themes, notes and settings on first launch. You can also import/export configurations manually from **App Settings → Backup & Administration**.

---

## 🔄 Automatic updates

Palisades keeps itself up to date with **no manual steps**:

- Checks GitHub Releases at startup and every 6 hours.
- Only Rust releases (`rust-vX.Y.Z`) are considered; `.NET` releases are ignored.
- Downloads `Palisades_setup.exe` silently in the background.
- Installs it silently and **relaunches itself automatically** in desktop mode (overlay only, dashboard closed) — no need to click anything.
- Anti-loop guard: if an update attempt fails, the same version is not retried for 30 minutes; a manual **Restart & update** fallback stays available in App Settings → Updates.

---

## 📁 Files & paths

| What | Where |
|---|---|
| Configuration | `%APPDATA%\Palisades\config.json` |
| Automatic backups | `%APPDATA%\Palisades\backups\` |
| Custom themes / plugins / snapshots | `%APPDATA%\Palisades\Themes`, `Plugins`, `snapshots\` |
| Crash log | `%APPDATA%\Palisades\crash.log` |
| Update attempt marker | `%APPDATA%\Palisades\update_attempt.json` |
| Installed program | `%LOCALAPPDATA%\Programs\Palisades\Palisades.exe` |
| Downloaded update installer | `%TEMP%\Palisades_update_setup.exe` |
| Autostart entry | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Palisades` |

---

## 🛠️ Build from source

Requirements: Rust stable (2021 edition), Windows 10/11 x64. For the installer, Inno Setup 6.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

The binary is written to `target/release/palisades.exe`.
To build the installer, compile `installer/Palisades.iss` with Inno Setup (`ISCC.exe`); the output is `dist/Palisades_setup.exe`.

Release builds are published automatically by `.github/workflows/release-rust.yml` when a `rust-v*` tag is pushed.

---

## 📚 Documentation

| Document | Content |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Modules, rendering windows, threads, data flow, persistence |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Architecture Decision Records (every design choice, in order) |
| [docs/PERF.md](docs/PERF.md) | Performance budget, measurement methods, repaint rules |
| [docs/GADGETS.md](docs/GADGETS.md) | Gadget specifications |
| [docs/IMPORT.md](docs/IMPORT.md) | Import and migration rules from the .NET version |
| [docs/MENUS_DOTNET_RUST.md](docs/MENUS_DOTNET_RUST.md) | Context menu parity map |
| [docs/COVERAGE_DOTNET_RUST.md](docs/COVERAGE_DOTNET_RUST.md) | Feature coverage from .NET to Rust |
| [docs/WORKFLOW_IA.md](docs/WORKFLOW_IA.md) | AI-assisted development workflow |
| [CHANGELOG.md](CHANGELOG.md) | Release-by-release history (French) |
| [TODO.md](TODO.md) | Roadmap and delivered parts |

---

## 🧰 Built with

- [Rust](https://www.rust-lang.org/) 2021
- [egui / eframe](https://github.com/emilk/egui) — native immediate-mode GUI (glow renderer)
- [`windows`](https://github.com/microsoft/windows-rs) — Win32, DWM, COM, SMTC, Shell APIs
- [rodio](https://github.com/RustAudio/rodio) — audio streaming
- [ureq](https://github.com/algesten/ureq) — lightweight HTTP for Radio, Football, Discord and updates
- [serde](https://serde.rs/) — JSON configuration and backups

---

## Credits

- Original Palisades .NET: [Walkoud](https://github.com/Walkoud), with contributions from [Xstoudi](https://github.com/Xstoudi).
- Inspired by [Twometer's NoFences](https://github.com/Twometer/NoFences) and [Stardock Fences](https://www.stardock.com/products/fences/).

## License

[MIT](LICENSE) — free to use, modify and share.

---

<p align="center">
  <a href="https://buymeacoffee.com/walkoud"><img alt="Buy me a coffee" src="assets/icons/coffee.png" width="22"/> Buy me a coffee</a>
</p>

## Star History

[![Star History Chart](https://api.star-history.com/chart?repos=walkoud/palisades&type=date&legend=top-left)](https://www.star-history.com/?repos=walkoud%2Fpalisades&type=date&legend=top-left)
