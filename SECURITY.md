# Security Policy / Güvenlik Politikası

## Supported Versions / Desteklenen Sürümler

Only the latest stable release published on [`ardakrt/Smooth-TR/releases`](https://github.com/ardakrt/Smooth-TR/releases) receives security fixes.

Yalnızca [`ardakrt/Smooth-TR/releases`](https://github.com/ardakrt/Smooth-TR/releases) sayfasında yayımlanan en güncel kararlı sürüm için güvenlik düzeltmeleri sağlanır.

| Version / Sürüm | Supported / Destek |
| --- | --- |
| Latest `v0.5.0-tr.*` | Yes / Evet |
| Older builds / Eski derlemeler | No / Hayır |

## Reporting a Vulnerability / Güvenlik Açığı Bildirimi

Please **do not** report security vulnerabilities through public GitHub issues.

Use GitHub's private vulnerability reporting channel instead:
- **[Report a vulnerability privately](https://github.com/ardakrt/Smooth-TR/security/advisories/new)**

Lütfen güvenlik açıklarını herkese açık GitHub Issue olarak **paylaşmayın**. Bunun yerine yukarıdaki gizli GitHub Güvenlik Danışma (Security Advisory) bağlantısını kullanın.

Include as much of the following as you can:
- Smooth-TR version (`smooth.exe --version`) and Windows build (`winver`)
- Clear steps to reproduce or proof-of-concept
- Potential impact (e.g., update integrity, file access, privilege boundary, Win32 IPC)

If the vulnerability also affects upstream [`fursonek/smooth`](https://github.com/fursonek/smooth), please note that in your report so it can be coordinated responsibly with upstream maintainers.

## Security Architecture & Boundaries / Güvenlik Mimarisi

Smooth TR is designed as a local-first Windows 11 desktop shell with strict boundaries:

- **No process injection or system-file modification:** Smooth never injects DLLs into Explorer or other applications and does not modify Windows system files.
- **No account or telemetry:** All user data (`config.toml`, notes, clipboard stash, screen time) stays locally under `%LOCALAPPDATA%\Smooth` (or `SMOOTH_HOME`).
- **HTTPS-only network fetches:** `crates/platform/src/web.rs` rejects non-HTTPS URLs.
- **Verified independent update channel:** Smooth TR queries only `ardakrt/Smooth-TR` releases over HTTPS, rejects drafts/prereleases and foreign repositories, requires a matching SHA-256 digest before any in-place executable update, verifies `--version` before swapping, and keeps a 20-second rollback handover guard.
- **Unsigned community binaries:** Prebuilt Windows executables are not signed with a commercial Authenticode code-signing certificate; SHA-256 checksums are published in `SHA256SUMS.txt` alongside every release, and users can always build directly from source.
