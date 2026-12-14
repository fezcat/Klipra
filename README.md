# Klipra

Klipra is a compact Windows video trimmer built with Rust and Slint. Save a selection, combine multiple clips or export them separately.

Videoyu açın, başlangıç ve bitişi seçin. Liste boşken geçerli seçim, liste doluyken listedeki bölümler kaydedilir. **Kayıpsız kaydet** yeniden kodlamaz. Sınırlar anahtar karelere kadar genişleyebilir. Seçilen sınırlara bağlı kalmak için kayıt seçeneklerinde **Kesin** modunu kullanın. Bu mod gerektiğinde yeniden kodlar.

## Windows x64 kurulumu

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) üzerinden C++ masaüstü araçlarını ve Windows SDK’yı kurun. [Rustup](https://rustup.rs/) ile kararlı x64 MSVC araç zincirini kurun.
2. [FFmpeg’in yönlendirdiği Windows sağlayıcısından](https://ffmpeg.org/download.html) [8.1.1 full shared](https://github.com/GyanD/codexffmpeg/releases/download/8.1.1/ffmpeg-8.1.1-full_build-shared.7z) arşivini açın. İçindeki `bin` klasöründen `ffmpeg.exe`, `ffprobe.exe` ve tüm DLL’leri proje kökündeki `runtime\tools\` klasörüne çıkarın.
3. [mpv v0.42.0 x64 LGPL](https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip) arşivindeki `libmpv-2.dll` dosyasını `runtime\` altına koyun. Bu ikililer depoya dahil değildir.
4. Proje kökünde PowerShell açın. İlk derleme bağımlılıkları indirir.

```powershell
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Derleme başarısız' }
Copy-Item .\runtime\libmpv-2.dll .\target\release\ -Force
New-Item -ItemType Directory -Force .\target\release\tools | Out-Null
Copy-Item .\runtime\tools\* .\target\release\tools\ -Force
& .\target\release\Klipra.exe
```

## Medya testleri

Testler FFmpeg ile kendi örnek videolarını üretir. Kişisel video gerekmez.

```powershell
$env:KLIPRA_RUNTIME_DIR = (Resolve-Path .\runtime).Path
cargo test --locked --release --test media
```

## Lisans

[MIT lisansı](LICENSE) yalnızca Klipra’nın kendi kodu ve belgeleri için geçerlidir. [Üçüncü taraf bileşenler](THIRD_PARTY.md) kendi lisanslarına tabidir.
