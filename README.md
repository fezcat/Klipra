# <img src="src/k.png" width="32" height="32" alt=""> Klipra

Trim a video, combine clips from multiple sources, or save each clip separately on Windows x64.

[![Download for Windows](https://img.shields.io/badge/Download_for_Windows-176B58?style=for-the-badge)](https://github.com/fezcat/Klipra/releases/latest/download/Klipra-Setup.exe) &nbsp; [**Portable ZIP**](https://github.com/fezcat/Klipra/releases/latest/download/Klipra-Portable.zip) &nbsp; [All releases](https://github.com/fezcat/Klipra/releases)

<a href="https://slint.dev/"><img src="https://raw.githubusercontent.com/slint-ui/slint/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/logo/MadeWithSlint-logo-whitebg.png" width="148" alt="Made with Slint"></a>

**Windows 10 or 11 (x64) · Unsigned builds.** Windows may show an unknown publisher warning. Download from the official release links above.

Run **Klipra-Setup.exe** to install for your account, or extract **Klipra-Portable.zip** to a writable folder and run **Klipra.exe**.

**First launch requires internet access for a download of about 165 MB.** A setup window opens while Klipra downloads missing media tools (FFmpeg, FFprobe, and libmpv) and checks each archive’s [SHA-256 hash](THIRD_PARTY.md#verify-the-windows-downloads) before extraction. If setup is interrupted, reconnect and restart Klipra. Once the tools are in place, you can edit offline.

![Klipra editor with the video preview, timeline, and clip list](docs/images/klipra.png)

## Quick start

1. Drop a video into the window or choose **Add video**.
2. Drag the green handles to set the start and end. For multiple cuts, choose **Add clip** for each range.
3. Choose **Save losslessly** for a quick copy, or **Options… → Exact → Start export** for precise cuts. Choose **Open folder** when the export finishes.

With an empty **Clips** list, Klipra exports the current selection. Once you add a clip, only the listed clips are exported. Lossless cuts may start earlier or end later to align with keyframes.

To resume editing later, use **Save project** and **Open project**. Keep the original videos in place.

## Export options

Open **Options…** to choose MP4, MKV, or MOV and set the output location.

![Klipra export options for format, cut mode, quality, resolution, and destination](docs/images/export.png)

| Goal | Setting |
| --- | --- |
| Keep the selected boundaries | **Cut mode → Exact**. Klipra re-encodes when needed. |
| Copy streams without re-encoding | **Cut mode → Lossless**. Joining clips requires compatible streams. |
| Combine multiple clips | **Output → Single file** |
| Save numbered clips individually | **Output → Separate files** |

Choose **Browse** to set the destination, then **Start export**. Klipra leaves existing files untouched.

## Build and run on Windows x64

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload and Windows SDK. Install the stable x64 MSVC Rust toolchain with [rustup](https://rustup.rs/).

Run these commands in PowerShell from the repository root. Cargo downloads Rust dependencies on the first build. Launch Klipra once to set up the [media tools](THIRD_PARTY.md#media-tools).

```powershell
cargo build --locked --release
if ($LASTEXITCODE) { throw 'Build failed' }
& .\target\release\Klipra.exe
```

## Media tests

The integration tests generate short videos with FFmpeg to check cut boundaries, clip ordering, cancellation, and output resolution.

```powershell
$env:KLIPRA_RUNTIME_DIR = (Resolve-Path .\target\release).Path
cargo test --locked --release --test media
```

## License

The [MIT license](LICENSE) covers Klipra’s own code and documentation. [Third-party components](THIRD_PARTY.md) retain their respective licenses.
