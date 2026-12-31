# Support / Destek

## Getting Help / Yardım Alma

Smooth TR is maintained as a community open-source project on a best-effort basis.

- **Bug reports / Hata bildirimleri:** Open a [Bug Report](https://github.com/ardakrt/Smooth-TR/issues/new?template=bug_report.yml).
- **Feature suggestions / Özellik önerileri:** Open a [Feature Request](https://github.com/ardakrt/Smooth-TR/issues/new?template=feature_request.yml).
- **Turkish translation issues / Çeviri düzeltmeleri:** Open a [Translation Report](https://github.com/ardakrt/Smooth-TR/issues/new?template=translation.yml).
- **Security vulnerabilities / Güvenlik açıkları:** Follow [SECURITY.md](SECURITY.md) and use private reporting.
- **Upstream Smooth:** For official upstream releases or upstream-only issues, visit [`fursonek/smooth`](https://github.com/fursonek/smooth).

## Before Opening an Issue / Kayıt Açmadan Önce

1. **Test in Safe Trial Mode (`--try`) / Güvenli Deneme Modunda test edin:**
   ```powershell
   $env:SMOOTH_HOME = Join-Path $PWD 'TrialProfile'
   .\smooth.exe --try
   ```
2. **Generate a privacy-sanitized diagnostic report / Kişisel verilerden arındırılmış tanılama raporu alın:**
   ```powershell
   .\smooth.exe --diagnose
   ```
   Or copy it directly from **Settings → About → Diagnostic report → Copy** (**Ayarlar → Hakkında → Tanılama raporu → Kopyala**).
3. **If the Windows taskbar did not reappear / Windows görev çubuğu geri gelmediyse:**
   ```powershell
   .\smooth.exe --restore
   ```
4. **If Smooth exited unexpectedly / Smooth kendiliğinden kapandıysa:**
   Check `%LOCALAPPDATA%\Smooth\crash.txt` and remove any personal paths or usernames before attaching it.
