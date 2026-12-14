//! One-time, app-local Windows setup. Never run or unpack an unverified download.
use std::{
    ffi::OsString,
    fs, io,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

struct Package {
    name: &'static str,
    url: &'static str,
    sha256: &'static str,
    // Archive member, app-relative destination. The license is installed first.
    files: &'static [(&'static str, &'static str)],
}
const PACKAGES: &[Package] = &[
    Package {
        name: "FFmpeg and FFprobe 8.1.1 (109 MB)",
        url: "https://github.com/GyanD/codexffmpeg/releases/download/8.1.1/ffmpeg-8.1.1-essentials_build.zip",
        sha256: "6f58ce889f59c311410f7d2b18895b33c03456463486f3b1ebc93d97a0f54541",
        files: &[
            (
                "ffmpeg-8.1.1-essentials_build/LICENSE",
                "tools/FFmpeg-LICENSE.txt",
            ),
            (
                "ffmpeg-8.1.1-essentials_build/bin/ffmpeg.exe",
                "tools/ffmpeg.exe",
            ),
            (
                "ffmpeg-8.1.1-essentials_build/bin/ffprobe.exe",
                "tools/ffprobe.exe",
            ),
        ],
    },
    Package {
        name: "libmpv 0.42.0 LGPL (56 MB)",
        url: "https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip",
        sha256: "8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce",
        files: &[
            ("LICENSE.LGPL", "libmpv-LICENSE.LGPL.txt"),
            ("libmpv-2.dll", "libmpv-2.dll"),
        ],
    },
];

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemDirectoryW(buf: *mut u16, len: u32) -> u32;
    fn AllocConsole() -> i32;
    fn FreeConsole() -> i32;
    fn MoveFileW(from: *const u16, to: *const u16) -> i32;
}

fn system_directory() -> io::Result<PathBuf> {
    let mut buf = [0u16; 32768];
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(OsString::from_wide(&buf[..n]).into())
}

// MoveFileW publishes a complete file without replacing a user's existing copy
// or one just installed by a concurrent launch.
fn publish(from: &Path, to: &Path) -> io::Result<()> {
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    if unsafe { MoveFileW(wide(from).as_ptr(), wide(to).as_ptr()) } == 0 && !to.is_file() {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn install(package: &Package, app: &Path, stage: &Path, system: &Path) -> io::Result<()> {
    let tool = |name: &str| {
        let mut command = Command::new(system.join(name));
        command.current_dir(stage);
        command
    };
    println!("Downloading {}\n{}", package.name, package.url);
    let status = tool("curl.exe")
        .args([
            "--disable",
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "20",
            "--max-time",
            "900",
            "--progress-bar",
            "--output",
            "download.zip",
            package.url,
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!("Download failed ({status}).")));
    }
    println!("Verifying SHA-256...");
    let hash = tool("certutil.exe")
        .args(["-hashfile", "download.zip", "SHA256"])
        .output()?;
    if !hash.status.success()
        || !String::from_utf8_lossy(&hash.stdout)
            .lines()
            .any(|line| line.trim().eq_ignore_ascii_case(package.sha256))
    {
        return Err(io::Error::other(
            "SHA-256 verification failed. The download was not extracted.",
        ));
    }
    println!("Installing verified files...");
    let result = tool("tar.exe")
        .args(["-xf", "download.zip"])
        .args(package.files.iter().map(|(src, _)| src))
        .status()?;
    if !result.success() {
        return Err(io::Error::other("Could not extract the verified archive."));
    }
    for (member, name) in package.files {
        let destination = app.join(name);
        fs::create_dir_all(destination.parent().unwrap())?;
        publish(&stage.join(member), &destination)?;
    }
    Ok(())
}

pub fn ensure() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let app = exe.parent().ok_or("Could not locate Klipra.")?;
    let mut missing = PACKAGES
        .iter()
        .filter(|p| {
            p.files[1..]
                .iter()
                .any(|(_, file)| !app.join(file).is_file())
        })
        .peekable();
    if missing.peek().is_none() {
        return Ok(());
    }
    let system = system_directory().map_err(|e| e.to_string())?;
    let console = unsafe { AllocConsole() } != 0;
    println!(
        "Klipra first-time setup\nInstalling missing media tools in {}\n",
        app.display()
    );
    let result = missing.try_for_each(|package| {
        let id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let stage = app.join(format!(".klipra-setup-{}-{id}", std::process::id()));
        fs::create_dir(&stage)
            .map_err(|e| format!("Cannot create a setup folder in {}. {e}", app.display()))?;
        let result = install(package, app, &stage, &system);
        result
            .and(fs::remove_dir_all(&stage))
            .map_err(|e| format!("{}\n{e}", package.name))
    });
    if console {
        unsafe {
            FreeConsole();
        }
    }
    result
}
