# <img src="src/k.png" width="32" height="32" alt=""> Klipra

Klipra is a compact video trimmer for Windows x64, built with Rust and Slint. Trim a single selection, combine clips from multiple videos, or export each clip as a separate file.

![Klipra editor with the video preview, timeline, and clip list](docs/images/klipra.png)

## Trim a video

The interface is in Turkish. The steps below use the labels shown in the app.

1. Drop a video into the window or choose **Video ekle** (Add video).
2. Drag the selection handles on the timeline to set the start and end. For a single cut, leave **Bölümler** (Clips) empty. For multiple cuts, choose **Bölüm ekle** (Add clip) for each range. Once the list has entries, only the listed clips are exported.
3. Choose **Kayıpsız kaydet** (Save losslessly) to copy the original streams without re-encoding. The output may start earlier or end later to align with keyframes.
4. When the export finishes, choose **Klasörü aç** (Open folder) to find your files.

To resume editing later, use **Projeyi kaydet** (Save project) and **Proje aç** (Open project). Keep the original videos in place.

## Export options

Open **Seçenekler…** (Options) to choose MP4, MKV, or MOV and set the output location.

![Klipra export options for format, cut mode, quality, resolution, and destination](docs/images/export.png)

| Goal | Setting |
| --- | --- |
| Keep the selected boundaries | **Kesim → Kesin** (Exact). Klipra re-encodes when needed. |
| Copy streams without re-encoding | **Kesim → Kayıpsız** (Lossless). Joining clips requires compatible streams. |
| Combine multiple clips | **Çıktı → Tek dosya** (One file) |
| Save numbered clips individually | **Çıktı → Ayrı dosyalar** (Separate files) |

Choose **Gözat** (Browse) to set the destination, then **Kaydı başlat** (Start export). Klipra leaves existing files untouched.

## Build and run on Windows x64

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload and Windows SDK. Install the stable x64 MSVC Rust toolchain with [rustup](https://rustup.rs/).

Download the two runtime archives and [verify their checksums](THIRD_PARTY.md#verify-the-windows-downloads). Create the following folders in the repository root.

| Download | Files to extract | Destination |
| --- | --- | --- |
| [FFmpeg 8.1.1 full shared](https://github.com/GyanD/codexffmpeg/releases/download/8.1.1/ffmpeg-8.1.1-full_build-shared.7z) | `ffmpeg.exe`, `ffprobe.exe`, and all DLLs from `bin` | `runtime\tools\` |
| [libmpv 0.42.0 x64 LGPL](https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip) | `libmpv-2.dll` | `runtime\` |

Run these commands in PowerShell from the repository root. Cargo downloads Rust dependencies on the first build.

```powershell
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Build failed' }
Copy-Item .\runtime\libmpv-2.dll .\target\release\ -Force
New-Item -ItemType Directory -Force .\target\release\tools | Out-Null
Copy-Item .\runtime\tools\* .\target\release\tools\ -Force
& .\target\release\Klipra.exe
```

## Media tests

The integration tests generate short videos with FFmpeg to check cut boundaries, clip ordering, cancellation, and output resolution.

```powershell
$env:KLIPRA_RUNTIME_DIR = (Resolve-Path .\runtime).Path
cargo test --locked --release --test media
```

## License

The [MIT license](LICENSE) covers Klipra’s own code and documentation. [Third-party components](THIRD_PARTY.md) retain their respective licenses.
