# Third-party components

Klipra’s source repository excludes runtime binaries. [Cargo.lock](Cargo.lock) records the Rust dependency versions and registry checksums.

| Component | Role | License information |
| --- | --- | --- |
| [Slint 1.19.1](https://crates.io/crates/slint/1.19.1) | Desktop interface | [Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md). The [public download page](https://github.com/fezcat/Klipra#readme) displays the Made with Slint badge under section 2(b). |
| [FFmpeg and FFprobe 8.1.1](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) | Separate processes for media inspection and export | [Gyan’s Essentials build](https://www.gyan.dev/ffmpeg/builds/) is licensed under GPLv3. See [FFmpeg’s distribution guidance](https://ffmpeg.org/legal.html). |
| [libmpv 0.42.0](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) | Video preview through a dynamically loaded DLL | Klipra uses the Windows x64 LGPL build. |

Before distributing a compiled application, review each dependency’s license, notice requirements, and obligations to provide corresponding source code.

## Media tools

When media tools are missing, Klipra downloads the archives below from their publishers’ GitHub releases. Setup uses the Windows utilities `curl.exe` for HTTPS downloads, `certutil.exe` for SHA-256 verification, and `tar.exe` for ZIP extraction. The application folder must be writable.

For manual setup, download and verify both archives, then place the following files relative to `Klipra.exe`.

| Archive | Files | Destination |
| --- | --- | --- |
| [FFmpeg Essentials ZIP](https://github.com/GyanD/codexffmpeg/releases/download/8.1.1/ffmpeg-8.1.1-essentials_build.zip) | `ffmpeg.exe` and `ffprobe.exe` from `bin` | `tools\` beside `Klipra.exe` |
| [libmpv LGPL ZIP](https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip) | `libmpv-2.dll` | Beside `Klipra.exe` |

Keep the license files with the tools. Automatic setup copies FFmpeg’s `LICENSE` to `tools\FFmpeg-LICENSE.txt` and libmpv’s `LICENSE.LGPL` to `libmpv-LICENSE.LGPL.txt` beside `Klipra.exe`.

## Verify the Windows downloads

The [FFmpeg download page](https://ffmpeg.org/download.html) links to the Windows builds from Gyan. The mpv project publishes the libmpv archive. Run the following in PowerShell from your download folder and compare each hash with the release values below.

```powershell
Get-FileHash -Algorithm SHA256 .\ffmpeg-8.1.1-essentials_build.zip
Get-FileHash -Algorithm SHA256 .\libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip
```

| Archive | SHA-256 |
| --- | --- |
| [ffmpeg-8.1.1-essentials_build.zip](https://github.com/GyanD/codexffmpeg/releases/tag/8.1.1) | `6f58ce889f59c311410f7d2b18895b33c03456463486f3b1ebc93d97a0f54541` |
| [libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip](https://github.com/mpv-player/mpv/releases/tag/v0.42.0) | `8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce` |

## Screenshot photo credits

- [California coast at dusk](https://commons.wikimedia.org/wiki/File:California_coast_at_dusk.jpg) by the U.S. Fish and Wildlife Service, public domain.
- [Surfer catching waves at sunset in Venice Beach, Los Angeles](https://commons.wikimedia.org/wiki/File:Surfer_catching_waves_at_sunset_in_Venice_Beach,_Los_Angeles.jpg) by Levi Clancy, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
