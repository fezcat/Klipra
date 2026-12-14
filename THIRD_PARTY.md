# Third-party components

Klipra’s source repository excludes runtime binaries. [Cargo.lock](Cargo.lock) records the Rust dependency versions and registry checksums.

| Component | Role | License information |
| --- | --- | --- |
| [Slint 1.19.1](https://crates.io/crates/slint/1.19.1) | Desktop interface | [Slint licensing options](https://github.com/slint-ui/slint/tree/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/LICENSES) |
| [FFmpeg and FFprobe 8.1.1](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) | Separate processes for media inspection and export | The recommended Windows full shared build is GPL-licensed. See [FFmpeg’s distribution guidance](https://ffmpeg.org/legal.html). |
| [libmpv 0.42.0](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) | Video preview through a dynamically loaded DLL | The recommended Windows archive contains the LGPL build. |

Before distributing a compiled application, review each dependency’s license, notice requirements, and obligations to provide corresponding source code.

## Verify the Windows downloads

The [FFmpeg download page](https://ffmpeg.org/download.html) links to the Windows builds from Gyan. The mpv project publishes the libmpv archive. Run the following in PowerShell from your download folder and compare each hash with the release values below.

```powershell
Get-FileHash -Algorithm SHA256 .\ffmpeg-8.1.1-full_build-shared.7z
Get-FileHash -Algorithm SHA256 .\libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip
```

| Archive | SHA-256 |
| --- | --- |
| [ffmpeg-8.1.1-full_build-shared.7z](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) | `7a6c3e86f54b0dd3bceff31f81bf3b70397171fcf35d1a13b9ed9cbf1040fc18` |
| [libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) | `8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce` |

## Screenshot photo credits

- [California coast at dusk](https://commons.wikimedia.org/wiki/File:California_coast_at_dusk.jpg) by the U.S. Fish and Wildlife Service, public domain.
- [Surfer catching waves at sunset in Venice Beach, Los Angeles](https://commons.wikimedia.org/wiki/File:Surfer_catching_waves_at_sunset_in_Venice_Beach,_Los_Angeles.jpg) by Levi Clancy, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
