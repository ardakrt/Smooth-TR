# Upstream Synchronization Guide / Upstream Senkronizasyon Rehberi

Smooth TR (`ardakrt/Smooth-TR`) is an independent, Turkish-first community edition built on top of [`fursonek/smooth`](https://github.com/fursonek/smooth). This document defines how upstream changes are tracked, evaluated, and integrated without breaking Smooth-TR features or losing attribution.

## Baseline & Tracking / Temel ve Takip

| Field | Value |
| --- | --- |
| Upstream repository | `https://github.com/fursonek/smooth` |
| Current tracked upstream base commit | `54532c464760170e32c128003fa35e560bff170e` (post-`v0.5.0`) |
| Latest verified upstream stable release | `v0.7.1` (verified 2026-12-31) |
| License | `GPL-3.0-only` (sub-crates `motion`, `shapes`, `compose` remain `MIT OR Apache-2.0`) |

## Boundary of Smooth-TR Divergences / Ayrışan Alanlar

Keeping Smooth-TR additions isolated in dedicated modules minimizes merge conflicts during upstream updates:

| Area | Files | Category | Maintenance Note |
| --- | --- | --- | --- |
| Independent release channel & `vX.Y.Z-tr.N` versioning | `crates/core/src/release.rs`, `crates/shell/src/update.rs`, `crates/shell/src/views/update.rs`, `.github/workflows/release.yml` | **Smooth-TR only** | Never overwrite `REPO = "ardakrt/Smooth-TR"` during upstream syncs. |
| Interactive island drag mode & snap guides | `crates/core/src/islands.rs`, `crates/core/src/layout.rs`, `crates/shell/src/layout.rs`, `crates/shell/src/views/bar.rs`, `crates/shell/src/views/settings.rs` | **Smooth-TR only** | Preserve `Bar::positions`, `Bar::align`, `Bar::snap`, `Bar::greeting`, `Bar::start_in_apps`, and `Edit`. |
| Usage profiles & JSON settings backup/restore | `crates/core/src/profiles.rs`, `crates/shell/src/main.rs`, `crates/shell/src/acts.rs`, `crates/shell/src/views/settings.rs` | **Smooth-TR only** | Self-contained in `core/profiles.rs`; thin wiring in `shell`. |
| Privacy-sanitized local diagnostics (`--diagnose`) | `crates/core/src/diag.rs`, `crates/platform/src/util.rs`, `crates/shell/src/main.rs` | **Smooth-TR only** | Self-contained in `core/diag.rs`. |
| Turkish localization & quick-add grammar | `crates/core/src/tr.txt`, `crates/core/src/i18n.rs`, `crates/core/src/quickadd.rs`, `crates/core/src/date.rs`, `crates/core/src/search.rs` | **Upstreamable / Shared** | Upstream merged Turkish (`#36`); compare `tr.txt` carefully when syncing newer upstream versions. |
| Win32 handle/UIA/storage hardening | `crates/platform/src/badges.rs`, `crates/platform/src/privacy.rs`, `crates/platform/src/wins.rs`, `crates/platform/src/taskbar.rs`, `crates/platform/src/stats.rs`, `crates/core/src/store.rs` | **Upstreamable** | Clean, minimal fixes suitable for standalone upstream PRs. |

## Manual Sync Procedure / Kontrollü Senkronizasyon Süreci

Never perform automated or blind merges from upstream `main`. Follow this manual workflow on a dedicated sync branch:

1. **Fetch upstream tags and inspect changes:**
   ```powershell
   git remote add upstream https://github.com/fursonek/smooth.git  # once
   git fetch upstream --tags
   git log --oneline 54532c4..v0.7.1
   ```
2. **Create an isolated sync branch:**
   ```powershell
   git checkout -b sync/upstream-vX.Y.Z main
   ```
3. **Selectively port or cherry-pick commits / releases:**
   - Check whether upstream modified `crates/core/src/release.rs` or `.github/workflows/release.yml` — always retain `ardakrt/Smooth-TR` channel safety.
   - Check whether upstream adopted a feature already present in Smooth-TR (for example, Turkish localization in `#36` or taskbar badges in `v0.7.0`) and reconcile cleanly instead of duplicating logic.
   - Keep `crates/core/src/islands.rs`, `crates/core/src/profiles.rs`, and `crates/core/src/diag.rs` intact.
4. **Reconcile translations:**
   - Add Turkish translations for any new upstream `tr("...")` strings.
   - Ensure `cargo test -p smooth-core` and `search::tests::everything_has_a_translation` pass.
5. **Run full verification before merging into `main`:**
   ```powershell
   cargo fmt --all --check
   cargo clippy --workspace --all-targets --locked
   cargo test --workspace --locked
   cargo build --release --locked -p smooth-shell
   ```
6. **Update documentation:**
   - Update `UPSTREAM_BASE` in `crates/core/src/release.rs`, this file, `CHANGELOG.md`, and the upstream comparison table in `README.md` / `README.tr.md`.

## Preparing Upstream Contributions / Upstream’e Katkı Gönderme

Changes in the **Upstreamable** category (Win32 handle fixes, storage resilience, Turkish localization fixes, bug fixes without Smooth-TR-only dependencies) should be cherry-picked onto a clean branch based directly on `upstream/main` and submitted as focused pull requests to `fursonek/smooth`.
