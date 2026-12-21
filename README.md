# Palisades Rust — Your desktop, finally organized

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/blob/rust/LICENSE">
    <img alt="MIT" src="https://img.shields.io/github/license/Walkoud/Palisades?style=flat-square"/>
  </a>
  <a href="https://github.com/Walkoud/Palisades/releases">
    <img alt="Version" src="https://img.shields.io/github/v/release/Walkoud/Palisades?label=Version&style=flat-square"/>
  </a>
  <a href="https://github.com/Walkoud/Palisades/releases">
    <img alt="Downloads" src="https://img.shields.io/github/downloads/Walkoud/Palisades/total?style=flat-square"/>
  </a>
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white&style=flat-square"/>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%2B-0078D4?style=flat-square"/>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/palisade_github.jpg" width="850" alt="Palisades hero"/>
</p>

<p align="center">
  <b>Containers</b> for your icons · <b>live gadgets</b> on your wallpaper · <b>total theming</b> · zero clutter.
</p>

<p align="center">
  <a href="https://github.com/Walkoud/Palisades/releases"><b>⬇ Download the latest release</b></a>
</p>

---

## Native Rust port

Palisades Rust is a native rewrite of the original .NET/WPF Palisades: same look, same features, no .NET runtime and no WebView. It imports existing .NET configurations, ships as a per-user installer and a portable zip, and runs all desktop/window/media/Discord work through native Windows APIs.

| | |
|---|---|
| Language | Rust 2021 |
| UI | egui / eframe (native GPU rendering) |
| Platform | Windows 10/11 x64 |
| Persistence | JSON (atomic writes), compatible with the .NET config format |

---

## At a glance

| | |
|---|---|
| 📦 **Containers** | Group shortcuts, files and folders into resizable, recolorable boxes that remember their position on every monitor and resolution. |
| 🧩 **Gadgets** | Clock, system monitor, web radio, live football scores and Now Playing — pinned straight onto your wallpaper. |
| 🎨 **Theming** | Built-in presets, custom `.xaml` themes, per-container colors, gradients, opacity, radius, fonts. |
| 🏝️ **Dynamic Island** | Every gadget as a pill widget — expand, theme, pin to taskbar or anywhere on screen. |
| 📸 **Snapshots** | Save and restore your whole layout in one click. |
| 🪄 **Auto-organize** | Sort shortcuts automatically by type: programs, documents, images, music, archives, links, folders. |

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_containers_gadgets.png" width="850" alt="Containers and gadgets on the desktop"/>
</p>

---

## 📦 Containers

Drag folders and files into groups. Rename, recolor, reorder, hide, or tune transparency per container. Filter contents by file type or custom search. Restore the full layout from a snapshot whenever you want.

**Curtain mode** turns any container into a sliding panel docked to a screen edge — hover to open, move away and it slides shut.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-left.gif" width="400" alt="Curtain panel docked left"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/curtain-preview-buttom.gif" width="400" alt="Curtain panel docked bottom"/>
</p>

**Android Folders** — frosted 96px tiles à la Android launchers that expand into a centered, fully customizable grid exactly where you click.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview-android-folders.gif" width="400" alt="Android folder expanding"/>
</p>

---

## 📻 Radio gadget

Stream 40,000+ stations free via Radio Browser — no API key. Search, preview, and pin favorites as chips. Volume slider, previous/next favorite, live status, optional Now Playing + Discord integration.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/radio_widget.png" width="450" alt="Radio widget"/>
</p>

---

## ⚽ Football gadget

Live scores, upcoming fixtures and finished results with team crests, follow your clubs, two card styles (dark cards or classic rows), match details on click, optional Discord presence when your team plays live.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_darkcard.png" width="350" alt="Football widget dark cards"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/football_widget_classic_preview.gif" width="350" alt="Football widget classic rows"/>
</p>

---

## 🎵 Now Playing

A live media widget that follows whatever plays on your PC — Spotify, browser, any app. Five layouts (Classic, Compact, Fluent, Taskbar, Taskbar Slim), album cover, 12 accent colors, resizable, auto-hides in fullscreen. Pin it as a slim bar in front of your taskbar, follow the active source automatically or pin one manually — the choice survives reboots and backup export/import.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/nowplaying_widget.png" width="450" alt="Now Playing widget"/>
</p>
<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/taskbar_nowplaying.png" width="850" alt="Now Playing taskbar bar"/>
</p>

**Discord Rich Presence** — broadcast what you listen to from any source: title, artist, app, elapsed timer, album cover, clickable links, presence buttons (GitHub link enabled by default), private mode, per-app priority with auto-fallback.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/discord-presence-profile-screenshot.png" width="300" alt="Discord Rich Presence profile"/>
</p>

---

## 🏝️ Dynamic Island

One pill hosting **any gadget as a widget** — clock, system monitor, radio, football, Now Playing, Post-it, even container portals. Scroll to paginate between widgets, click to expand the full view.

Customizable end to end: themes, background opacity, corner radius, pill width, expand up or down, expand on hover with open/close delays, per-widget height via the resize grip.

Pin it **in front of the taskbar** as a slim always-on-top bar, or **free-place it anywhere on screen** by dragging the pill (Alt+drag from anywhere).

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_preview_multi_widgets.gif" width="450" alt="Dynamic Island switching between widgets"/>
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/dynisland_themes_preview.gif" width="450" alt="Dynamic Island themes"/>
</p>

---

## 🖥️ Dashboard

Everything is configurable from the Arctic Shelter dashboard: containers, defaults, gadgets, themes, snapshots, plugins, Discord, global settings. The left sidebar searches every setting across all pages; the page toolbar filters the current page and jumps straight to the matching setting with a highlight.

<p align="center">
  <img src="https://raw.githubusercontent.com/Walkoud/Palisades/main/documentation/medias/preview_dashboard.png" width="650" alt="Palisades dashboard"/>
</p>

---

## 🚀 Quick start

1. Download the installer (`Palisades_setup.exe`) or portable zip (`palisades-rust-portable.zip`) from [Releases](https://github.com/Walkoud/Palisades/releases)
2. Install and launch — Palisades lives in your system tray
3. Drag desktop shortcuts into a container
4. Right-click a container header to rename, recolor or tweak it
5. Open the **Dashboard** from the tray icon for global settings
6. Enable **Start with Windows** to keep it running discreetly

Upgrading from the .NET version works too: Palisades Rust detects the old install and imports containers, gadgets, snapshots, themes and settings.

---

## 🧩 Plugins

A built-in plugin manager enables, disables and configures every gadget and extension. The gadget kinds currently available: Digital Clock, System Resource Monitor, Post-it Note, Now Playing, Radio and Football.

---

## Build from source

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

The binary is written to `target/release/palisades.exe`. The installer is built with Inno Setup from `installer/Palisades.iss`.

---

## Built with

- [Rust](https://www.rust-lang.org/) 2021
- [egui / eframe](https://github.com/emilk/egui) — native immediate-mode GUI
- [`windows`](https://github.com/microsoft/windows-rs) — Win32, DWM, COM, SMTC

## Credits

Inspired by [Twometer's NoFences](https://github.com/Twometer/NoFences) and [Stardock's Fences](https://www.stardock.com/products/fences/).

## Star History

[![Star History Chart](https://api.star-history.com/chart?repos=walkoud/palisades&type=date&legend=top-left)](https://www.star-history.com/?repos=walkoud%2Fpalisades&type=date&legend=top-left)
