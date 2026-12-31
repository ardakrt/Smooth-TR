<p align="center">
  <img src="docs/images/banner.webp" width="100%" alt="Smooth TR görev çubuğunun üç farklı Windows 11 duvar kâğıdındaki görünümü">
</p>

<div align="center">

# Smooth TR

**Windows 11 için Rust ile yazılmış, Türkçe öncelikli ve bağımsız olarak bakımı yapılan [Smooth](https://github.com/fursonek/smooth) topluluk sürümü.**

[English](README.md) · **Türkçe** · [Özgün README](README.upstream.md)

[![Sürüm](https://img.shields.io/github/v/release/ardakrt/Smooth-TR?label=s%C3%BCr%C3%BCm)](https://github.com/ardakrt/Smooth-TR/releases/latest)
[![İndirme](https://img.shields.io/github/downloads/ardakrt/Smooth-TR/total?label=indirme)](https://github.com/ardakrt/Smooth-TR/releases)
[![CI](https://github.com/ardakrt/Smooth-TR/actions/workflows/ci.yml/badge.svg)](https://github.com/ardakrt/Smooth-TR/actions/workflows/ci.yml)
[![Lisans: GPL-3.0-only](https://img.shields.io/github/license/ardakrt/Smooth-TR?label=lisans)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows-11%20x64-0078D4)](#kurulum)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-orange)](#kaynaktan-derleme)

</div>

> Smooth TR, [`fursonek/smooth`](https://github.com/fursonek/smooth) tabanlı bağımsız bir topluluk sürümüdür. Resmî upstream sürümleri [`fursonek/smooth/releases`](https://github.com/fursonek/smooth/releases) sayfasında yayımlanır.

---

## Ekran Görüntüleri

| Koyu tema | Açık tema |
| --- | --- |
| ![Windows 11 üzerinde Smooth koyu tema](docs/images/dark.jpg) | ![Windows 11 üzerinde Smooth açık tema](docs/images/light.jpg) |

| Pano geçmişi ve ekran görüntüsü akışı | Türkçe ayarlar (otomatik gizleme ve yer ayırma) |
| --- | --- |
| ![Pano geçmişi ve ekran görüntüsü önizlemesi](docs/images/clipboard.jpg) | ![Çubuk ayarlarında otomatik gizleme kapalı, çubuk için yer ayır açık](docs/images/ayarlar-tr.png) |

---

## Neden Smooth TR?

Smooth TR, Windows 11 görev çubuğunu kendi iş akışına göre özelleştirmek isteyen Türkçe kullanıcılar için geliştirilen, bağımsız bakımlı bir masaüstü kabuğudur. Upstream Smooth’un telemetrisiz, işlem enjeksiyonu yapmayan ve çökme durumunda bile Windows görev çubuğunu geri getirebilen yerel Rust/DirectComposition mimarisini korurken şu katkıları ekler:

- **Etkileşimli sürükleme modu ve hizalama kılavuzları:** Yapılandırma dosyası düzenlemeden adaları ekranda serbestçe taşıyabilir, kenarlara/ortaya/eşit aralıklara yaslayabilirsiniz.
- **Kullanım profilleri (`Çalışma`, `Oyun`, `Sade`) ve taşınabilir JSON yedekleme:** Sabitli uygulamalarınızı ve hesaplarınızı kaybetmeden düzen profilleri arasında tek tıkla geçebilir, ayarlarınızı doğrulanmış JSON olarak dışa/içe aktarabilirsiniz.
- **Bağımsız `ardakrt/Smooth-TR` güncelleme kanalı:** Kullanıcıların yanlışlıkla upstream sürüme geçip Smooth TR’ye özgü düzen özelliklerini kaybetmesini önler.
- **Türkçe öncelikli deneyim:** Türkçe doğal dil tarih/saat ayrıştırma, Türkçe arama karakter normalizasyonu, Türkçe dokümantasyon/şablonlar ve kişisel verilerden arındırılmış yerel tanılama raporu (`--diagnose`).

---

## Temel Özellikler

### Masaüstü Çubuğu ve Yerleşim
- **Yüzen cam çubuk ve dinamik kapsül:** Windows DirectComposition üzerinde çalışan canlı bulanıklık, duvar kâğıdı bulanıklığı veya düz arka plan seçenekleri.
- **Kılavuzlu Sürükleme Modu:** Adaları çubuk üzerinde sürükleyin; ortaya, kenarlara, komşu adalara veya eşit aralıklara yaslayın (`Ortala`, `Simetri`, `Eşit aralık`, `İptal` / `Bitti`).
- **Hizalama ve hazır düzenler:** Sol, Orta, Sağ, İki yana hizalama; `Uygulamalar solda`, `Sade`, `Düzeni sıfırla` seçenekleri; `Başlat’ı uygulamalar adasında aç` ve `Selamlamayı göster` anahtarları.
- **Kullanım profilleri:** `Çalışma`, `Oyun` ve `Sade` profilleri arasında tek tıkla geçiş; sabitlenen uygulamalar, tepsi simgeleri, hava durumu, takvimler ve yapay zekâ hesapları korunur.
- **Çoklu monitör ve DPI desteği:** Monitör başına DPI ölçeklendirme (`PerMonitorV2`), tüm ekranlarda çubuk ve ekran bazlı uygulama filtreleme (`Tümü`, `Ana ekranda tümü`, `Yalnızca kendi pencereleri`).
- **Otomatik gizleme ve yer ayırma:** Otomatik gizleme açılıp kapatıldığında önceki gizleme kipini (`Engel olduğunda` / `Her zaman`) hatırlar; kapalıyken büyütülmüş pencereler için çubuk alanı ayırabilir.

### Üretkenlik ve Windows Entegrasyonu
- **Başlat ve Türkçe karakter duyarlı arama:** Uygulama başlatma, dizinlenmiş dosya arama, hesap makinesi, zamanlayıcı (`timer 10`) ve `ı`/`İ`/`ğ`/`ş`/`ç`/`ö`/`ü` uyumlu arama.
- **Türkçe doğal dil ile hızlı ekleme:** `Yarın 15:30 dişçi`, `Bugün saat 14.00’te toplantı`, `Akşam 8'de yemek`, `haftaya salı sınav`, `öbür gün spor` ve `1 sa 30 dk` gibi ifadeleri anlar.
- **Pano geçmişi (`Win+V`) ve ekran görüntüsü kapsülü:** Metin, bağlantı, renk, dosya ve resimleri yerel olarak saklar; alınan ekran görüntülerini hızlı sürükleyip bırakmak için kapsülde gösterir.
- **Medya denetimleri, bildirimler ve rozetler:** Uygulama pencere önizlemesinden doğrudan oynat/duraklat/parça değiştirme, tek tıkla doğrulama kodu kopyalama ve Explorer’dan yansıtılan bildirim rozetleri.
- **Sistem adaları ve yapay zekâ limitleri:** İşlemci, bellek, disk boş alan/etkinlik, ağ, hava durumu, `.ics` takvimler, GitHub katkıları, ekran süresi ve yerel yapay zekâ limitleri (T3 Code, Codex, Claude Code, özel JSON/HTTPS).
- **Yedekleme ve yerel tanılama:** Doğrulanmış JSON ayar dışa/içe aktarma (`--export-config` / `--import-config`) ve kişisel verilerden arındırılmış hata raporu özeti (`--diagnose` veya Ayarlar → Hakkında).

---

## Upstream ile Farklar

Karşılaştırma **31 Aralık 2026** tarihinde aşağıdaki sürümler incelenerek doğrulanmıştır:
- **Temel alınan upstream commit:** [`fursonek/smooth@54532c4`](https://github.com/fursonek/smooth/commit/54532c464760170e32c128003fa35e560bff170e) (`v0.5.0` sonrası)
- **Güncel kararlı upstream sürümü:** [`fursonek/smooth v0.7.1`](https://github.com/fursonek/smooth/releases/tag/v0.7.1)
- **Smooth TR:** `v0.5.0-tr.2`

| Özellik | Upstream `v0.5.0` (`54532c4`) | Upstream `v0.7.1` | Smooth TR |
| --- | --- | --- | --- |
| Etkileşimli Sürükleme Modu ve hizalama kılavuz araç çubuğu (`core/islands.rs`) | Yok | Yok | **Var (Smooth TR’ye özgü)** |
| Serbest oransal ada yerleşimi (`pin_offset`), Simetri ve Eşit aralık | Yok | Yok | **Var (Smooth TR’ye özgü)** |
| Sabitleri koruyan kullanım profilleri (`Çalışma`, `Oyun`, `Sade`) | Yok | Yok | **Var (Smooth TR’ye özgü)** |
| Kişisel verilerden arındırılmış yerel tanılama (`--diagnose`) | Yok | Yok | **Var (Smooth TR’ye özgü)** |
| Bağımsız `ardakrt/Smooth-TR` güncelleme kanalı (`vX.Y.Z-tr.N`) | Yok | Yok | **Var (Smooth TR’ye özgü)** |
| Türkçe arayüz, Türkçe doğal dil girişi ve Türkçe öncelikli dokümantasyon | Yok | Var (arayüz [#36](https://github.com/fursonek/smooth/pull/36) ile eklendi; 0.7.0’da 40 dil) | **Var** |
| Görev çubuğu bildirim rozetleri | Yok | Var (0.7.0’da eklendi) | **Var** |
| Ayarları dosyaya aktarma / yedekleme | Yok | Var (0.7.0’da eklendi) | **Var (JSON + otomatik yedek)** |
| Özel Smooth tepsi simgesi ve menüsü (`Menu::Smooth`) | Yok | Kısmi / farklı | **Var** |
| Dikey çubuk, sanal masaüstleri, OCR, QR kod, şifreli pano, ARM64 | Yok | **Var (upstream 0.7.0–0.7.1)** | Henüz senkronize edilmedi |

> Tepsi simgesi sabitleme, yüzen paneller, ekran başına uygulama listeleme, pencere önizlemesinden medya denetimi ([#109](https://github.com/fursonek/smooth/pull/109)), ses karıştırıcısı, HDR parlaklık ve yinelenen ekran görüntüsü animasyonu düzeltmesi ([#62](https://github.com/fursonek/smooth/pull/62)) upstream `v0.5.0` özellikleridir ve burada ortak olarak yer alır.

---

## Hızlı Başlangıç

1. **[Smooth TR Sürümler](https://github.com/ardakrt/Smooth-TR/releases/latest)** sayfasından en güncel Windows 11 x64 paketini indirin.
2. Arşivi dilediğiniz bir klasöre çıkarın.
3. İsterseniz önce [Güvenli Deneme Modu](#güvenli-deneme-modu) ile Windows görev çubuğunu gizlemeden deneyin veya doğrudan `smooth.exe` dosyasını açın.
4. Dili dilediğiniz zaman **Ayarlar → Genel → Dil** bölümünden değiştirebilirsiniz (`Otomatik`, `Türkçe`, `English`, `Polski`).

---

## Kurulum

### Taşınabilir Kullanım (Önerilen)
`smooth.exe` dosyasını yazma izniniz olan bir klasöre (ör. `C:\Tools\SmoothTR\`) çıkarın ve çalıştırın.

### Kullanıcı Profiline Kurulum
Smooth TR’yi `%LOCALAPPDATA%\Programs\Smooth` klasörüne kopyalamak, Başlat Menüsü kısayolu oluşturmak ve Windows *Yüklü uygulamalar* listesine eklemek için:

```powershell
.\smooth.exe --install
```

Kurulu kopyayı kaldırmak için:

```powershell
.\smooth.exe --uninstall
```

> [!NOTE]
> Topluluk derlemeleri ticari Authenticode dijital imzası taşımadığı için Windows SmartScreen ilk çalıştırmada uyarı gösterebilir. Her sürümde yayımlanan `SHA256SUMS.txt` dosyası ile `Get-FileHash` üzerinden dosya bütünlüğünü doğrulayabilir veya [kaynak kodundan derleyebilirsiniz](#kaynaktan-derleme).

---

## Güvenli Deneme Modu

Windows görev çubuğunu gizlemeden, sistem kısayollarını devralmadan ve ana profilinizi değiştirmeden deneyin:

```powershell
$env:SMOOTH_HOME = Join-Path $PWD 'DenemeProfili'
.\smooth.exe --try
```

Denemeyi kapatmak için:

```powershell
.\smooth.exe --quit
```

Normal kullanım sonrasında Windows görev çubuğunu hemen geri getirmek gerekirse:

```powershell
.\smooth.exe --restore
```

---

## Yapılandırma

Tüm yerel veriler `%LOCALAPPDATA%\Smooth` klasöründe (veya `SMOOTH_HOME` ile belirtilen dizinde) saklanır:

| Dosya | Açıklama |
| --- | --- |
| `config.toml` | Ayarlar. Hatalı anahtarlar tekil olarak varsayılana döner; okunamayan dosya `config.broken.toml` olarak korunur. |
| `todos.json`, `events.json`, `stash.json`, `screen.json` | Yerel yapılacaklar, etkinlikler, pano geçmişi ve ekran süresi. |
| `backups/` | **Ayarlar → Gizlilik → Ayarları yedekle** ile oluşturulan JSON yedekleri. |
| `update.json` | Son çalışan sürüm ve bildirim durumu. |
| `crash.txt` | Beklenmeyen bir çökme olursa yazılan yerel hata izi (hiçbir yere gönderilmez). |

### Komut Satırından Ayar Yedekleme ve Geri Yükleme

```powershell
.\smooth.exe --export-config .\smooth-yedek.json
.\smooth.exe --import-config .\smooth-yedek.json
```

İçe aktarma sırasında JSON şeması doğrulanır, sınır dışı değerler güvenli aralığa çekilir ve mevcut `config.toml` üzerine yazılmadan önce otomatik olarak `config.backup.toml` yedeği alınır.

---

## Güncelleme

Smooth TR güncellemeleri **yalnızca** [`ardakrt/Smooth-TR/releases`](https://github.com/ardakrt/Smooth-TR/releases) üzerinden HTTPS ile denetler. Taslakları, ön sürümleri (`prerelease`) ve başka depolardan (upstream `fursonek/smooth` dâhil) gelen yanıtları reddeder; böylece ek özellikleriniz yanlışlıkla kaybolmaz.

- **Doğrulanmış EXE güncellemesi:** Sürümde geçerli SHA-256 özetine sahip `smooth.exe` varsa dosya bütünlüğü ve `--version` çıktısı doğrulanır, `smooth.old.exe --handover` ile geçiş yapılır ve yeni sürüm 20 saniye içinde sağlıklı başlamazsa önceki sürüme otomatik geri dönülür.
- **Güvenli manuel ZIP akışı:** Sürüm yalnızca ZIP arşivi olarak yayımlandıysa Smooth yenilikleri gösterir ve güvenli indirme için doğrulanmış GitHub sürüm sayfasını açar.
- **Güncelleme denetimini kapatma:** **Ayarlar → Hakkında → Yeni sürümleri denetle** seçeneğini dilediğiniz zaman kapatabilirsiniz. Çevrimdışı ortamda sessiz ve sorunsuz çalışır.
- **Ayarlarınız korunur:** Ayar ve veri dosyaları `%LOCALAPPDATA%\Smooth` altında ayrı tutulduğu için güncelleme veya geri alma sırasında kaybolmaz.
- **`v0.5.0-tr.1` sürümünden geçiş:** `v0.5.0-tr.1` upstream `fursonek/smooth` kanalına bağlı olduğu için Smooth’u kapatıp [Smooth TR Sürümler](https://github.com/ardakrt/Smooth-TR/releases/latest) sayfasından `v0.5.0-tr.2` sürümünü manuel indirin ve `smooth.exe` dosyasını değiştirin. `%LOCALAPPDATA%\Smooth` altındaki ayarlarınız korunur.

---

## Kaynaktan Derleme

### Gereksinimler
- Windows 11 x64
- Rust `1.90+` (MSVC araç zinciri — [rustup](https://rustup.rs))
- Visual Studio C++ Build Tools ve Windows 11 SDK

### Komutlar

```powershell
git clone https://github.com/ardakrt/Smooth-TR.git
cd Smooth-TR
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
```

Günlük geliştirme için hızlı derleme:

```powershell
cargo build -p smooth-shell --profile fast
.\target\fast\smooth.exe --try
```

---

## Sorun Giderme

- **Büyütülmüş pencerelerde çubuk kayboluyorsa:** **Ayarlar → Çubuk** bölümünden **Görev çubuğunu otomatik gizle** seçeneğini kapatın ve **Çubuk için yer ayır** seçeneğini açın. Gerçek tam ekranda (oyun, video, F11) çubuk tasarım gereği ekran kenarını uygulamaya bırakır.
- **Çıkışta Windows görev çubuğu geri gelmediyse:** Uygulama klasöründe `.\smooth.exe --restore` çalıştırın.
- **Kişisel verilerden arındırılmış hata raporu özeti alma:** `.\smooth.exe --diagnose` çalıştırın (veya **Ayarlar → Hakkında → Tanılama raporu → Kopyala**) ve çıktıyı [Hata Bildirimi formuna](https://github.com/ardakrt/Smooth-TR/issues/new?template=bug_report.yml) yapıştırın. Kullanıcı adları, kişisel yollar, takvim adresleri ve GitHub kullanıcı adı rapora alınmaz veya maskelenir.
- **Bozuk `config.toml`:** Okunamayan dosya `config.broken.toml` olarak saklanır ve uygulama varsayılan ayarlarla güvenli biçimde açılır.

---

## Klavye Kısayolları

| Kısayol | İşlev |
| --- | --- |
| `Win` | Başlat ve arama |
| `Win + 1…9` | Çubuktaki uygulamayı aç veya öne getir |
| `Win + Shift + 1…9` | Uygulamanın yeni penceresini aç |
| `Win + A` | Hızlı ayarlar |
| `Win + B` | Arka plandaki tepsi simgeleri |
| `Win + V` | Pano geçmişi |
| `Alt + Tab` | Canlı pencere değiştirici (yazarak filtrele, `Del` ile pencereyi kapat) |
| `Ctrl + Enter` | Seçili arama sonucunu yönetici olarak çalıştır |
| `Esc` | Açık paneli veya menüyü kapat |

> Not: Yönetici (Administrator) yetkisiyle çalışan bir pencere öndeyken Windows güvenlik modeli gereği genel klavye kancaları standart yetkili uygulamalara iletilmez.

---

## Katkıda Bulunma

Kod, hata bildirimi, Türkçe metin iyileştirmesi ve test katkıları memnuniyetle karşılanır.

- Pull request açmadan önce [CONTRIBUTING.md](CONTRIBUTING.md) ve [docs/DESIGN.md](docs/DESIGN.md) belgelerini inceleyin.
- Upstream ile sürdürülebilir bakım kuralları için [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md) dosyasına bakın.
- Güvenlik açıklarını herkese açık kayıt yerine [SECURITY.md](SECURITY.md) üzerinden gizli olarak bildirin.
- Topluluk katılımı [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) kurallarına tabidir.

---

## Yol Haritası

Güncel kararlılık hedefleri, seçici upstream senkronizasyonu ve uzun vadeli ilkeler için [ROADMAP.md](ROADMAP.md) belgesine bakın.

---

## Bakımcılar

- **Arda Karataş ([@ardakrt](https://github.com/ardakrt))** — Smooth TR bakımcısı ve upstream [`fursonek/smooth`](https://github.com/fursonek/smooth) katılımcısı. Upstream’de kabul edilen PR’lar:
  - [`fursonek/smooth#36`](https://github.com/fursonek/smooth/pull/36) — Türkçe (`tr`) dil desteği
  - [`fursonek/smooth#62`](https://github.com/fursonek/smooth/pull/62) — Kapsülde yinelenen ekran görüntüsü animasyonlarını önleme
  - [`fursonek/smooth#109`](https://github.com/fursonek/smooth/pull/109) — Uygulama pencere önizlemesinden medya oynatma denetimi

---

## Teşekkürler

- Özgün Windows 11 Rust masaüstü kabuğunu, kompozitör katmanını ve mimariyi geliştiren **[`fursonek/smooth`](https://github.com/fursonek/smooth)** ve tüm upstream Smooth geliştiricilerine.
- `docs/DESIGN.md` içinde atıf yapılan Windows bildirim alanı IPC yapılarını belgeleyen **[ManagedShell](https://github.com/cairoshell/ManagedShell)** (Apache-2.0) projesine.

---

## Lisans

- Smooth TR (`smooth-core`, `smooth-platform`, `smooth-shell` ve ana proje): **[GPL-3.0-only](LICENSE)**.
- Yeniden kullanılabilir alt bileşenler (`crates/motion`, `crates/shapes`, `crates/compose`): upstream `fursonek/smooth` ile uyumlu olarak **MIT OR Apache-2.0** çift lisanslıdır.
