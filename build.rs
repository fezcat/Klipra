use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/k.png");
    if env::var("TARGET").unwrap() != "x86_64-pc-windows-msvc" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // ICO directory with a single embedded 128px PNG, shared with the Slint title bar.
    let png = include_bytes!("src/k.png");
    let mut icon = vec![0, 0, 1, 0, 1, 0, 128, 128, 0, 0, 1, 0, 32, 0];
    icon.extend_from_slice(&(png.len() as u32).to_le_bytes());
    icon.extend_from_slice(&22u32.to_le_bytes());
    icon.extend_from_slice(png);
    fs::write(out.join("Klipra.ico"), icon).unwrap();
    fs::write(out.join("Klipra.rc"), "1 ICON \"Klipra.ico\"\r\n").unwrap();
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let rc = fs::read_dir(kits)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let result = Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "Klipra.rc"])
        .status();
    if result.is_ok_and(|s| s.success()) {
        println!(
            "cargo:rustc-link-arg-bin=Klipra={}",
            out.join("Klipra.res").display()
        );
    } else {
        println!("cargo:warning=Windows SDK rc.exe unavailable, skipping Explorer icon");
    }
}
