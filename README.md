<h1 align="center">TRArke</h1>

<p align="center"><b>A fast file explorer for Windows that speaks your language.</b><br>
GPU-rendered, written in Rust, one small exe. Add a language with a single JSON file.</p>

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="A folder open with the preview pane and the context menu">
</picture>

## Download

**[arke-setup.exe](https://github.com/slaweally/TRArke/releases/latest/download/arke-setup.exe)**
installs TRArke. If Arke is already installed, it installs over it and keeps your settings; there is
nothing to uninstall first. Prefer no installer?
[arke.exe](https://github.com/slaweally/TRArke/releases/latest/download/arke.exe) is portable.

TRArke looks for new releases, verifies their signature and installs them when it next restarts
(Settings › About). The files are not code-signed, so Windows SmartScreen may ask for confirmation.

## Features

- **Stays responsive.** Listing, sorting, thumbnails, search and file operations run off the UI
  thread, so a slow network share doesn't freeze the window.
- **Search** as you type, in a folder or across the computer, with filters and search inside files
  ([syntax](docs/search.md)).
- **Views**: Details, List, icons, columns and Photos, remembered per folder.
- **Many folders at once**: vertical tabs, workspaces, split view with synchronized browsing and
  folder comparison.
- **Files**: pausable jobs, undo and redo, batch rename, a shelf for collecting files.
- **Places**: network shares, OneDrive status, phones, SFTP and WebDAV, zip / 7z / tar / RAR.
- **Keyboard and screen readers**: everything is reachable from the keyboard
  ([guide](docs/keyboard.md)).
- **No telemetry, accounts or ads.**

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/split-view.webp" alt="A tab split into two panes"><br><b>Split view</b></td>
    <td width="50%" valign="top"><img src=".github/assets/quick-look.webp" alt="Quick Look showing a Markdown file"><br><b>Quick Look</b></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/photos.webp" alt="The Photos view"><br><b>Photos</b></td>
    <td width="50%" valign="top"><img src=".github/assets/themes.webp" alt="Theme and accent color settings"><br><b>Themes</b></td>
  </tr>
</table>

## Languages

English, Türkçe, Deutsch, Español, Français, Português (Brasil), Русский, 日本語, 한국어, ภาษาไทย,
简体中文, 繁體中文.

Yours is missing, or a text reads wrong?

1. Copy `locales/en.json` to `locales/<code>.json` (`it.json`, `nl.json`, `az.json`...).
2. Set `"language.name"` to the language's own name and translate. Keep every `%{placeholder}`.
   Texts you leave out show in English.
3. Open a pull request. **Pull requests are welcome.**

Details in [CONTRIBUTING.md](CONTRIBUTING.md).

## Build from source

Needs Windows 10 or 11, [Rust](https://rustup.rs) and the Visual Studio C++ Build Tools.

```bash
cargo build --release --bin arke
```

The program is `target/release/arke.exe`. It keeps its settings in `%APPDATA%\Arke`.

## Layout

| Folder | What is in it |
| --- | --- |
| `locales/` | Interface texts, one file per language |
| `crates/app` | The application: windows, views, settings |
| `crates/ui` | Shared interface components |
| `crates/core` | Folder model, sorting, search, archives |
| `crates/platform` | Calls into the operating system |
| `crates/remote` | SFTP, WebDAV, phones |
| `tools/` | Developer commands (`cargo xtask`) |
| `installer/`, `packaging/` | Setup and packaging |
| `third_party/` | Vendored GPUI and its patches |

More in [docs/architecture.md](docs/architecture.md).

## License

[AGPL-3.0](LICENSE). Built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui);
third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). TRArke is a modified
version of Arke, © 2026 Koimsurai ([NOTICE](NOTICE)).
