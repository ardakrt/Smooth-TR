<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth görev çubuğunun üç farklı duvar kâğıdındaki görünümü"></p>

# Smooth TR

Windows 11 görev çubuğunu kendi düzenime göre değiştirmek için [Smooth](https://github.com/fursonek/smooth) üzerinde çalışmaya başladım. Türkçe arayüzü ve günlük kullandığım ek özellikleri bu depoda paylaşıyorum.

**[Windows 11 x64 için indir · 0.5.0 TR](https://github.com/ardakrt/Smooth-TR/releases/download/v0.5.0-tr.1/Smooth-0.5.0-TR-Win11-x64.zip)**  ·  [Sürüm notları](https://github.com/ardakrt/Smooth-TR/releases/latest)  ·  [Özgün README](README.upstream.md)

Bu bağımsız bir topluluk derlemesi. Smooth ekibinin resmî sürümlerini [özgün projenin sürümler sayfasında](https://github.com/fursonek/smooth/releases) bulabilirsiniz.

## Önce deneyin

1. ZIP dosyasını bir klasöre çıkarın. Smooth zaten açıksa tepsi menüsünden **Çık** seçeneğini kullanın.
2. Klasörde PowerShell açıp aşağıdaki komutları çalıştırın. Deneme ayrı bir profil kullanır ve Windows görev çubuğu yerinde kalır.

```powershell
$env:SMOOTH_HOME = Join-Path $PWD 'DenemeProfili'
.\smooth.exe --try
```

3. Denemeyi bitirmek için aynı pencerede `.\smooth.exe --quit` yazın. Ardından o PowerShell penceresini kapatın.
4. Normal kullanım için `smooth.exe` dosyasını açın. Dili **Ayarlar → Genel → Dil** bölümünden değiştirebilirsiniz.

> [!NOTE]
> Windows 11 x64 için hazırlanan EXE dijital imza taşımıyor. İlk açılışta Windows uyarı gösterebilir. İsterseniz aşağıdaki komutlarla kaynak kodundan derleyebilirsiniz.

## Kendi düzeninizi oluşturun

| İstediğiniz | Nereden yapılır? |
| --- | --- |
| Simgeleri ekranda istediğiniz yere taşımak | Başlat’a sağ tıklayın, **Sürükleme modu** ile adaları taşıyın. **Hizalama**, **Simetri** veya **Eşit aralık** ile düzenleyin. |
| Belirli tepsi simgelerini çubukta tutmak | **Ayarlar → Çubuk → Tepsi simgeleri → Seç** yolundan uygulamaları sabitleyin. |
| Menü açılırken simgeleri sabit tutmak | **Ayarlar → Çubuk → Yüzen paneller** seçeneğini açın. |
| Şarkıyı pencereyi açmadan değiştirmek | İmleci desteklenen oynatıcının simgesi üzerinde bekletin. Önizlemenin altından oynatabilir, duraklatabilir veya parça değiştirebilirsiniz. |
| Okunmamış bildirimleri görmek | **Ayarlar → Çubuk → Uygulamalar → Bildirim rozetleri** bölümüne bakın. Görünen bilgi, uygulamanın Windows'a ilettiği rozete bağlıdır. |

## Büyütülmüş pencerelerde çubuk kayboluyorsa

**Ayarlar → Çubuk** bölümünden **Görev çubuğunu otomatik gizle** seçeneğini kapatın. Ardından **Çubuk için yer ayır** seçeneğini açın.

Gerçek tam ekranda Smooth ekran kenarını videoya, oyuna veya uygulamaya bırakır. Örneğin tarayıcıda F11 ile tam ekrandan çıkıp pencereyi büyüttüğünüzde çubuk için yer ayrılır.

![Çubuk ayarlarında otomatik gizleme kapalı, çubuk için yer ayır açık](docs/images/ayarlar-tr.png)

## Geri dönüş ve güncellemeler

- Tepsi menüsünden **Çık** seçeneğini kullanın. Windows görev çubuğu geri gelmezse uygulamanın klasöründe `.\smooth.exe --restore` çalıştırın.
- **Uygulama içindeki güncelleme denetimi özgün Smooth deposuna bağlıdır.** Buradan güncelleme kurarsanız topluluk sürümündeki ek özellikler değişebilir. Türkçe sürüm için [Smooth TR sürümlerini](https://github.com/ardakrt/Smooth-TR/releases) takip edin.

## Kaynaktan derleme

Windows 11 x64, Rust MSVC araç zinciri, Visual Studio C++ Build Tools ve Windows SDK gerekir. Bu sürümü Rust 1.98.1 ile derledim.

```powershell
git clone https://github.com/ardakrt/Smooth-TR.git
cd Smooth-TR
git switch --detach v0.5.0-tr.1
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
$meta = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
Join-Path $meta.target_directory 'release\smooth.exe'
```

Bir sorunla karşılaşırsanız [yeni bir kayıt açıp](https://github.com/ardakrt/Smooth-TR/issues/new) Windows sürümünüzü, kullandığınız Smooth sürümünü ve sorunu nasıl tekrarlayabildiğinizi yazabilirsiniz.

## Kaynak ve lisans

Özgün proje [fursonek/smooth](https://github.com/fursonek/smooth). Emeği geçen tüm geliştiricilere teşekkürler. Bu sürüm [54532c4](https://github.com/fursonek/smooth/commit/54532c464760170e32c128003fa35e560bff170e) üzerine kuruldu. [Türkçe sürümün kod değişikliklerini inceleyin](https://github.com/ardakrt/Smooth-TR/commit/fbd379d0d4325cccd725f7bfc10757ac9d4b7a05).

[GPL-3.0-only](LICENSE) · Alt bileşenlerin lisansları kendi `Cargo.toml` dosyalarında belirtilmiştir.
