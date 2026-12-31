# Roadmap / Yol Haritası

This roadmap outlines realistic, incremental priorities for Smooth TR while keeping the application lightweight, local-first, and easy to sync selectively with upstream [`fursonek/smooth`](https://github.com/fursonek/smooth).

Bu yol haritası, Smooth TR’yi hafif, tamamen yerel ve upstream [`fursonek/smooth`](https://github.com/fursonek/smooth) ile kontrollü biçimde sürdürülebilir tutarak planlanan geliştirme adımlarını özetler.

## Current Focus (0.5.0-tr.x — Stabilization & Maintainability)

- Independent Smooth-TR release channel (`ardakrt/Smooth-TR`) with `vX.Y.Z-tr.N` revision semantics, SHA-256 verification, and safe manual ZIP / verified EXE handover support.
- Automated Windows CI, `cargo audit`, translation parity checks, and automated tag-based release packaging (`smooth.exe`, portable ZIP, and `SHA256SUMS.txt`).
- Usage profiles (`Work`, `Gaming`, `Minimal`), portable JSON settings export/import with automatic backup, and privacy-sanitized `--diagnose` reporting.
- Reduced idle background work in Explorer badge polling and hardened Win32 handle lifecycle.

## Next Milestones (0.6.x / 0.7.x — Selective Upstream Alignment)

- Evaluate and selectively adopt upstream `v0.6.0`–`v0.7.1` stability fixes and platform improvements without regressing Smooth-TR’s interactive drag mode, snap guides, profiles, or Turkish UX (see [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md)).
- Custom named user layout profiles saved in `config.toml` and switchable from the tray/bar menu.
- Per-monitor independent bar layouts for mixed-DPI / ultrawide multi-monitor setups.
- Expanded Turkish quick-add date/time patterns and UI render verification snapshots (`--render ... tr`).

## Long-Term Principles / Uzun Vadeli İlkeler

- **Zero telemetry, zero accounts, zero ads.**
- **Taskbar always recoverable:** Every taskbar change must survive abrupt process termination.
- **No unnecessary idle wakeups:** Stay event-driven and verify idle resource behavior after changes.
- **Upstream citizenship:** Contribute broadly useful fixes and localization improvements back to `fursonek/smooth` whenever appropriate.
