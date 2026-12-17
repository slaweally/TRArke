<h1 align="center">TRArke</h1>

<p align="center"><b>Windows için dilinizi konuşan hızlı bir dosya gezgini.</b><br>
GPU ile çizilir, Rust ile yazılmıştır, tek küçük exe. Tek bir JSON dosyasıyla yeni dil eklenir.</p>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Önizleme bölmesi ve sağ tık menüsü açık bir klasör">
</picture>

## İndirme

**[arke-setup.exe](https://github.com/slaweally/TRArke/releases/latest/download/arke-setup.exe)**
TRArke'yi kurar. Arke zaten kuruluysa üzerine kurar ve ayarlarınızı korur; önce bir şey kaldırmanız
gerekmez. Kurulum istemiyorsanız
[arke.exe](https://github.com/slaweally/TRArke/releases/latest/download/arke.exe) taşınabilir sürümdür.

Dil, Windows diliniz Türkçe ise kendiliğinden Türkçe olur. TRArke yeni sürümleri kendisi denetler,
imzasını doğrular ve bir sonraki açılışta kurar (Ayarlar › Hakkında). Dosyalar kod imzalı olmadığı
için Windows SmartScreen onay isteyebilir.

## Özellikler

- **Donmaz.** Listeleme, sıralama, küçük resimler, arama ve dosya işlemleri arayüzden ayrı çalışır;
  yavaş bir ağ paylaşımı pencereyi kilitlemez.
- Klasörde veya tüm bilgisayarda yazdıkça **arama**, filtreler ve dosya içinde arama
  ([sözdizimi](docs/search.md)).
- **Görünümler**: Ayrıntılar, Liste, simgeler, sütunlar ve Fotoğraflar; her klasör için hatırlanır.
- **Aynı anda çok klasör**: dikey sekmeler, çalışma alanları, eşzamanlı gezinen ve klasör
  karşılaştıran bölünmüş görünüm.
- **Dosyalar**: duraklatılabilir işler, geri al ve yinele, toplu yeniden adlandırma, raf.
- **Konumlar**: ağ paylaşımları, OneDrive durumu, telefonlar, SFTP ve WebDAV, zip / 7z / tar / RAR.
- **Klavye ve ekran okuyucu** desteği ([rehber](docs/keyboard.md)).
- **Telemetri, hesap ve reklam yok.**

## Diller

English, Türkçe, Deutsch, Español, Français, Português (Brasil), Русский, 日本語, 한국어, ภาษาไทย,
简体中文, 繁體中文.

Diliniz yok mu, ya da bir metin yanlış mı?

1. `locales/en.json` dosyasını `locales/<kod>.json` adıyla kopyalayın (`it.json`, `nl.json`, `az.json`...).
2. `"language.name"` alanına dilin kendi adını yazın ve çevirin. `%{...}` yer tutucularını koruyun.
   Çevirmediğiniz metinler İngilizce görünür.
3. Pull request açın. **Katkılarınızı bekliyoruz.**

Ayrıntılar: [CONTRIBUTING.md](CONTRIBUTING.md).

## Kaynaktan derleme

Windows 10 veya 11, [Rust](https://rustup.rs) ve Visual Studio C++ Build Tools gerekir.

```bash
cargo build --release --bin arke
```

Program `target/release/arke.exe` olarak oluşur. Ayarlarını `%APPDATA%\Arke` klasöründe tutar.

## Lisans

[AGPL-3.0](LICENSE). [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) üzerine
kuruludur; üçüncü taraf bildirimleri [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) dosyasındadır.
TRArke, Arke'nin (© 2026 Koimsurai) değiştirilmiş bir sürümüdür ([NOTICE](NOTICE)).
