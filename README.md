<p align="center">
  <img src="docs/images/banner.webp" width="100%" alt="Smooth TR floating bar across three Windows 11 wallpapers">
</p>

<div align="center">

# Smooth TR

**An independently maintained, Turkish-first community edition of [Smooth](https://github.com/fursonek/smooth) for Windows 11 — written in Rust.**

**English** · [Türkçe](README.tr.md) · [Upstream README](README.upstream.md)

[![Release](https://img.shields.io/github/v/release/ardakrt/Smooth-TR?label=release)](https://github.com/ardakrt/Smooth-TR/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ardakrt/Smooth-TR/total?label=downloads)](https://github.com/ardakrt/Smooth-TR/releases)
[![CI](https://github.com/ardakrt/Smooth-TR/actions/workflows/ci.yml/badge.svg)](https://github.com/ardakrt/Smooth-TR/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/github/license/ardakrt/Smooth-TR)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows-11%20x64-0078D4)](#installation)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-orange)](#building-from-source)

</div>

> Smooth TR is an independent community edition based on [`fursonek/smooth`](https://github.com/fursonek/smooth). Official upstream releases are published at [`fursonek/smooth/releases`](https://github.com/fursonek/smooth/releases).

---

## Screenshots

| Dark theme | Light theme |
| --- | --- |
| ![Smooth dark theme on Windows 11](docs/images/dark.jpg) | ![Smooth light theme on Windows 11](docs/images/light.jpg) |

| Clipboard stash & screenshot flow | Turkish settings (auto-hide & reserved bar space) |
| --- | --- |
| ![Clipboard stash and screenshot preview](docs/images/clipboard.jpg) | ![Turkish Bar settings with reserved bar space enabled](docs/images/ayarlar-tr.png) |

---

## Why Smooth TR?

Smooth TR started as a daily-driver Windows 11 desktop shell focused on Turkish-speaking users and customizable island layouts. It keeps upstream Smooth’s native Rust/DirectComposition architecture — zero telemetry, no process injection, and recoverable taskbar handling — while adding:

- An **interactive island drag-and-snap layout editor** so you can freely arrange, align, center, or symmetrically distribute islands on the bar without editing config files.
- **Usage profiles** (`Work`, `Gaming`, `Minimal`) and **portable JSON settings export/import** with automatic backup before restore.
- An **independent `ardakrt/Smooth-TR` release channel** that prevents Smooth TR users from accidentally crossgrading to upstream releases and losing community-edition features.
- **Turkish-first documentation, natural-language date/time parsing, issue templates, and privacy-sanitized local diagnostics** (`--diagnose`).

---

## Key Features

### Desktop Shell & Layout
- **Floating glass bar & dynamic pill:** Live host backdrop blur, wallpaper blur, or solid mode driven by Windows’ DirectComposition compositor.
- **Interactive Drag Mode with snap guides:** Drag islands freely along the bar, snap to edges, center, neighbors, or equal gaps, and use quick actions (`Centre bar`, `Symmetry`, `Equal gaps`, `Cancel` / `Done`).
- **Alignment & layout controls:** Left, Center, Right, and Split alignments; `Apps on the left`, `Minimal`, and `Reset layout` presets; `Open Start in Apps` and idle-pill `Show greeting` toggles.
- **Usage profiles:** One-click switching between `Work`, `Gaming`, and `Minimal` profiles without discarding pinned apps, tray pins, calendars, weather, or AI accounts.
- **Multi-monitor & DPI aware:** Per-monitor DPI scaling (`PerMonitorV2`), optional bars on every screen, and per-screen app filtering (`All`, `All on main`, `Only its own`).
- **Auto-hide & reserved space:** Toggle auto-hide while remembering your preferred hide mode (`When in the way` or `Always`), or reserve screen space so maximized windows stop above the bar.

### Productivity & Windows Integration
- **Start & accent-blind search:** Launches apps, searches indexed files, calculates expressions, starts timers (`timer 10`), and supports Turkish character folding (`ı`/`İ`/`ğ`/`ş`/`ç`/`ö`/`ü`).
- **Turkish natural-language quick add:** Understands Turkish day/time expressions such as `Yarın 15:30 dişçi`, `Bugün saat 14.00’te toplantı`, `Akşam 8'de yemek`, `haftaya salı sınav`, and `1 sa 30 dk`.
- **Clipboard stash (`Win+V`) & screenshot pill:** Stores text, links, colors, files, and images locally; screenshots fly into the pill for quick drag-and-drop.
- **Media controls, notifications & badges:** Playback controls directly in window previews, one-click verification code copy, and Explorer-mirrored unread notification badges.
- **System widgets & AI usage limits:** CPU, memory, disk free/activity, network, weather, `.ics` calendars, GitHub contributions, screen time, and local AI plan limits (T3 Code, Codex, Claude Code, custom JSON/HTTPS).
- **Backup & local diagnostics:** Export/import settings as validated JSON (`--export-config` / `--import-config`) and copy a privacy-sanitized diagnostic summary (`--diagnose` or Settings → About).

---

## Differences from Upstream

Comparison verified on **December 31, 2026** against:
- **Base upstream commit:** [`fursonek/smooth@54532c4`](https://github.com/fursonek/smooth/commit/54532c464760170e32c128003fa35e560bff170e) (post-`v0.5.0`)
- **Latest upstream stable:** [`fursonek/smooth v0.7.1`](https://github.com/fursonek/smooth/releases/tag/v0.7.1)
- **Smooth TR:** `v0.5.0-tr.2`

| Capability | Upstream `v0.5.0` (base `54532c4`) | Upstream `v0.7.1` | Smooth TR |
| --- | --- | --- | --- |
| Interactive island Drag Mode & snap-guide toolbar (`core/islands.rs`) | No | No | **Yes (Smooth TR)** |
| Fractional free island placement (`pin_offset`), Symmetry & Equal gaps | No | No | **Yes (Smooth TR)** |
| Usage profiles (`Work`, `Gaming`, `Minimal`) preserving pins & feeds | No | No | **Yes (Smooth TR)** |
| Privacy-sanitized local diagnostic CLI & copy button (`--diagnose`) | No | No | **Yes (Smooth TR)** |
| Independent `ardakrt/Smooth-TR` update channel (`vX.Y.Z-tr.N`) | No | No | **Yes (Smooth TR)** |
| Turkish UI, quick-add grammar & Turkish-first docs | No | Yes (UI merged via [#36](https://github.com/fursonek/smooth/pull/36); 40 languages in 0.7.0) | **Yes** |
| Taskbar notification badges | No | Yes (added in 0.7.0) | **Yes** |
| Portable settings export/import | No | Yes (added in 0.7.0) | **Yes (JSON + auto-backup)** |
| Dedicated Smooth tray icon & menu (`Menu::Smooth`) | No | Partial / changed | **Yes** |
| Vertical bar, virtual desktops, OCR, QR codes, encrypted clipboard, ARM64 | No | **Yes (upstream 0.7.0–0.7.1)** | Not yet synced |

> Upstream’s `v0.5.0` features — including tray pinning, floating panels, per-screen apps, window-preview media controls (contributed in [#109](https://github.com/fursonek/smooth/pull/109)), volume mixer, HDR brightness, and screenshot flight fix ([#62](https://github.com/fursonek/smooth/pull/62)) — belong to upstream Smooth and are shared here.

---

## Quick Start

1. Download the latest release package from **[Smooth TR Releases](https://github.com/ardakrt/Smooth-TR/releases/latest)**.
2. Extract the archive into a folder of your choice.
3. Try it safely beside your existing Windows taskbar first (see [Safe Trial Mode](#safe-trial-mode)), or launch `smooth.exe` directly.
4. Change the language anytime under **Settings → General → Language** (`English`, `Türkçe`, `Polski`, or `Automatic`).

---

## Installation

### Portable (Recommended)
Extract `smooth.exe` to any user-writable folder (for example `C:\Tools\SmoothTR\`) and run `smooth.exe`.

### User Profile Install
To copy Smooth TR to `%LOCALAPPDATA%\Programs\Smooth`, add a Start Menu shortcut, and register an entry in Windows *Installed apps*:

```powershell
.\smooth.exe --install
```

To remove the installed copy cleanly:

```powershell
.\smooth.exe --uninstall
```

> [!NOTE]
> Community releases are not signed with a commercial Authenticode certificate, so Windows SmartScreen may show a warning on first run. Every release includes `SHA256SUMS.txt` so you can verify file hashes with `Get-FileHash`, or you can [build from source](#building-from-source).

---

## Safe Trial Mode

Test Smooth TR without hiding the Windows taskbar, intercepting global keys, or modifying your regular profile:

```powershell
$env:SMOOTH_HOME = Join-Path $PWD 'TrialProfile'
.\smooth.exe --try
```

To stop the trial session cleanly:

```powershell
.\smooth.exe --quit
```

If you run Smooth normally and ever need to restore the Windows taskbar immediately:

```powershell
.\smooth.exe --restore
```

---

## Configuration

All local data is stored in `%LOCALAPPDATA%\Smooth` (or the directory set in `SMOOTH_HOME`):

| File | Purpose |
| --- | --- |
| `config.toml` | Settings. Invalid keys fall back individually; unreadable TOML is preserved as `config.broken.toml`. |
| `todos.json`, `events.json`, `stash.json`, `screen.json` | Local to-dos, events, clipboard history, and screen time. |
| `backups/` | Portable JSON backups created from **Settings → Privacy → Backup settings**. |
| `update.json` | Last version run and update notification state. |
| `crash.txt` | Panic trace if an unexpected crash occurred (never uploaded anywhere). |

### CLI Settings Backup & Restore

```powershell
.\smooth.exe --export-config .\smooth-backup.json
.\smooth.exe --import-config .\smooth-backup.json
```

Importing validates the JSON schema, clamps out-of-range values, and automatically backs up your current `config.toml` to `config.backup.toml` before applying changes.

---

## Updating

Smooth TR checks **only** [`ardakrt/Smooth-TR/releases`](https://github.com/ardakrt/Smooth-TR/releases) over HTTPS and rejects drafts, prereleases, and releases from other repositories (including upstream `fursonek/smooth`), preventing accidental feature loss.

- **Verified EXE handover:** When a release includes `smooth.exe` with a matching SHA-256 digest, Smooth verifies the hash, checks `--version`, swaps safely via `smooth.old.exe --handover`, and automatically rolls back if the new binary fails to start within 20 seconds.
- **Safe manual ZIP fallback:** When a release is distributed only as a ZIP archive, Smooth displays the release notes and opens the verified GitHub release page so you can download and verify it manually.
- **Disable update checks:** Turn off **Settings → About → Look for new versions** at any time. Smooth operates cleanly offline without errors or nag popups.
- **User settings preserved:** Configuration and user data stay in `%LOCALAPPDATA%\Smooth` and are never overwritten during updates or rollbacks.
- **Upgrading from `v0.5.0-tr.1`:** Because `v0.5.0-tr.1` pointed to upstream `fursonek/smooth`, quit Smooth, download `v0.5.0-tr.2` manually from [Smooth TR Releases](https://github.com/ardakrt/Smooth-TR/releases/latest), and replace `smooth.exe`. Your settings in `%LOCALAPPDATA%\Smooth` remain intact.

---

## Building from Source

### Requirements
- Windows 11 x64
- Rust `1.90+` (MSVC toolchain via [rustup](https://rustup.rs))
- Visual Studio C++ Build Tools and Windows 11 SDK

### Commands

```powershell
git clone https://github.com/ardakrt/Smooth-TR.git
cd Smooth-TR
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
```

For fast day-to-day development builds:

```powershell
cargo build -p smooth-shell --profile fast
.\target\fast\smooth.exe --try
```

---

## Troubleshooting

- **Bar disappears when windows are maximized:** Open **Settings → Bar**, turn off **Automatically hide the taskbar**, and turn on **Keep space for the bar**. Note that true full-screen apps (videos, games, F11) still receive the screen edge by design.
- **Windows taskbar did not come back after quitting:** Run `.\smooth.exe --restore` from the application folder.
- **Generating a privacy-safe bug report summary:** Run `.\smooth.exe --diagnose` (or click **Settings → About → Diagnostic report → Copy**) and paste the output into the [Bug Report form](https://github.com/ardakrt/Smooth-TR/issues/new?template=bug_report.yml). Personal names, paths, calendar URLs, and GitHub handles are automatically omitted or redacted.
- **Corrupted `config.toml`:** Smooth preserves unreadable files as `config.broken.toml` and falls back safely to defaults.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Win` | Open Start and search |
| `Win + 1…9` | Open or focus pinned/open app on the bar |
| `Win + Shift + 1…9` | Open a new window of that app |
| `Win + A` | Open Quick settings |
| `Win + B` | Focus background tray icons |
| `Win + V` | Open clipboard stash |
| `Alt + Tab` | Live window switcher (type to filter, `Del` closes window) |
| `Ctrl + Enter` | Launch selected search result as administrator |
| `Esc` | Close active panel or menu |

> Note: While an elevated (Administrator) window has focus, Windows does not forward global keyboard hooks to standard-privilege applications.

---

## Contributing

Contributions — code, bug reports, Turkish copy improvements, and regression tests — are welcome.

- Read [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/DESIGN.md](docs/DESIGN.md) before opening a pull request.
- Review [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md) to keep Smooth-TR-only changes cleanly separated from upstreamable fixes.
- Security issues should be reported privately via [SECURITY.md](SECURITY.md).
- Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

---

## Roadmap

See [ROADMAP.md](ROADMAP.md) for current stabilization goals, selective upstream alignment plans, and long-term design principles.

---

## Maintainers

- **Arda Karataş ([@ardakrt](https://github.com/ardakrt))** — Maintainer of Smooth TR and contributor to upstream [`fursonek/smooth`](https://github.com/fursonek/smooth), including accepted upstream PRs:
  - [`fursonek/smooth#36`](https://github.com/fursonek/smooth/pull/36) — Add Turkish (`tr`) language support
  - [`fursonek/smooth#62`](https://github.com/fursonek/smooth/pull/62) — Prevent duplicate screenshot animations in the pill
  - [`fursonek/smooth#109`](https://github.com/fursonek/smooth/pull/109) — Control playback from an app’s window preview

---

## Acknowledgements

- **[`fursonek/smooth`](https://github.com/fursonek/smooth)** and all upstream Smooth contributors for creating and maintaining the original Windows 11 Rust shell, compositor layer, and architecture.
- **[ManagedShell](https://github.com/cairoshell/ManagedShell)** (Apache-2.0) for documenting Windows notification-area IPC structures referenced in `docs/DESIGN.md`.

---

## License

- Smooth TR (`smooth-core`, `smooth-platform`, `smooth-shell`, and root project): **[GPL-3.0-only](LICENSE)**.
- Reusable foundation crates (`crates/motion`, `crates/shapes`, `crates/compose`): dual-licensed under **MIT OR Apache-2.0**, matching upstream `fursonek/smooth`.
