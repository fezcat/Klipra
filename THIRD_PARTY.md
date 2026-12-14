# Üçüncü taraf bileşenler

Bu kaynak ağacı bağımlılıkların ikili dosyalarını içermez. Rust bağımlılıklarının sürümleri ve kayıt defteri sağlama toplamları [Cargo.lock](Cargo.lock) içinde sabitlenmiştir.

- [Slint 1.19.1](https://crates.io/crates/slint/1.19.1) arayüzü oluşturur. [Slint lisans seçenekleri](https://github.com/slint-ui/slint/tree/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/LICENSES) ayrı değerlendirilmelidir.
- [FFmpeg ve FFprobe 8.1.1](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) ayrı işlemler olarak çalışır. Önerilen Windows full shared derlemesi GPL kapsamındadır. [FFmpeg dağıtım bilgileri](https://ffmpeg.org/legal.html).
- [libmpv 0.42.0](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) önizleme için çalışma anında yüklenir. Kurulumdaki Windows paketi değiştirilebilir LGPL DLL sürümüdür.

Derlenmiş bir dağıtım hazırlamadan önce her bileşenin lisansını, bildirimlerini ve ilgili kaynak kodunu sağlama koşullarını ayrıca inceleyin.

## Windows arşivlerini doğrulama

Çıkarmadan önce PowerShell’de `Get-FileHash -Algorithm SHA256 <dosya>` sonucunu sürüm sayfalarındaki değerlerle karşılaştırın.

| Arşiv | SHA-256 |
|---|---|
| [ffmpeg-8.1.1-full_build-shared.7z](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) | `7a6c3e86f54b0dd3bceff31f81bf3b70397171fcf35d1a13b9ed9cbf1040fc18` |
| [libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) | `8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce` |
