# Contributing to Smooth TR / Smooth TR’ye Katkıda Bulunma

Start with [docs/DESIGN.md](docs/DESIGN.md); it is short and explains the architecture rules that must hold. For upstream synchronization guidelines, see [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md).

Önce [docs/DESIGN.md](docs/DESIGN.md) belgesini okuyun; mimari kuralları kısa ve net biçimde açıklar. Upstream senkronizasyon süreci için [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md) dosyasına bakın.

## Building / Derleme

[Rust](https://rustup.rs) (1.90+, MSVC toolchain) and the Visual Studio C++ Build Tools (with Windows 11 SDK) are required on Windows.

```powershell
cargo build -p smooth-shell --profile fast     # builds in seconds, runs like release
target\fast\smooth.exe --try                   # beside your Windows taskbar, no keys taken
```

Always use `--try` (and optionally a separate `$env:SMOOTH_HOME`) while developing. If the Windows taskbar stays hidden after a crash or experiment, run `smooth.exe --restore` to bring it back immediately.

## Before You Send a Pull Request / PR Göndermeden Önce

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
```

- **Pure logic lives in `crates/core` with tests.** Every bug fix that can be unit-tested should include a regression test that fails without the fix.
- **Visual changes include renders:** run `smooth.exe --render <view> out.png` in dark and light mode, and verify `tr` (and `pl`) to ensure longer labels fit cleanly.
- **Zero idle wakeups:** nothing should poll needlessly while the desktop is idle. Check idle CPU usage after changing timers, hooks, or animations.
- **Taskbar recoverability:** anything touching the Windows taskbar must survive `taskkill /F` at any moment.
- **Scoped `unsafe`:** keep `unsafe` inside `platform`, `compose`, and the narrow window-handling files of `shell`.
- **Translations:** interface strings go through `tr("…")`. English is the key; Turkish (`crates/core/src/tr.txt`) and Polish (`crates/core/src/pl.txt`) must keep identical keys, non-empty values, and matching `{}` placeholders.
- **Minimal dependencies:** do not add crates without a strong, justified reason.
- **Respect upstream boundaries:** keep Smooth-TR-only features isolated and preserve upstream copyright/license notices. Broadly useful fixes should also be considered for upstream [`fursonek/smooth`](https://github.com/fursonek/smooth).

## Release Process (Maintainers) / Sürüm Süreci

1. Add a `## x.y.z-tr.n` section at the top of [CHANGELOG.md](CHANGELOG.md).
2. Ensure `version = "x.y.z"` in [Cargo.toml](Cargo.toml) and `pub const EDITION_REVISION: u32 = n;` in [crates/core/src/release.rs](crates/core/src/release.rs) agree, then run `cargo check --locked` (or update `Cargo.lock` if `Cargo.toml` changed).
3. Verify `cargo fmt`, `cargo clippy`, `cargo test`, and `cargo build --release --locked -p smooth-shell` locally on Windows 11.
4. Push a signed/verified tag `vx.y.z-tr.n`. [`.github/workflows/release.yml`](.github/workflows/release.yml) verifies tag/version/changelog alignment, runs all checks, builds `smooth.exe`, packages the portable ZIP, generates `SHA256SUMS.txt`, and creates the GitHub Release.

## Reporting a Problem / Hata Bildirimi

Use the [Bug Report template](.github/ISSUE_TEMPLATE/bug_report.yml) and include `winver`, `smooth.exe --version`, monitor resolution/DPI scaling, whether it reproduces under `--try`, and the privacy-sanitized output of `smooth.exe --diagnose`.

## Licence / Lisans

Contributions to `motion`, `shapes`, and `compose` are dual-licensed under `MIT OR Apache-2.0`; everything else in Smooth TR is licensed under `GPL-3.0-only` (matching upstream `fursonek/smooth`).
