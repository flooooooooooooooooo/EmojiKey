// Embeds the app icon, an application manifest (per-monitor DPI v2, Windows 10/11) and version
// info into EmojiKey.exe - without any build dependencies. Uses rc.exe from the Windows SDK
// (installed with the Visual Studio C++ build tools that Rust's MSVC toolchain needs anyway).

use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod icon_art {
    include!("src/icon_art.rs");
}

fn find_rc() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let arch = match std::env::var("HOST").unwrap_or_default() {
        h if h.starts_with("aarch64") => "arm64",
        h if h.starts_with("i686") => "x86",
        _ => "x64",
    };
    let mut best: Option<(String, PathBuf)> = None;
    for root in [r"C:\Program Files (x86)\Windows Kits\10\bin", r"C:\Program Files\Windows Kits\10\bin"] {
        let Ok(dir) = std::fs::read_dir(root) else { continue };
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let cand = entry.path().join(arch).join("rc.exe");
            if name.starts_with("10.") && cand.exists() && best.as_ref().is_none_or(|b| name > b.0) {
                best = Some((name, cand));
            }
        }
    }
    best.map(|b| b.1)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.manifest.xml");

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico = out.join("app.ico");
    std::fs::write(&ico, icon_art::build_ico(&[16, 20, 24, 32, 40, 48, 64])).unwrap();

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    // Windows Explorer sometimes appends ".xml" to the name; accept both.
    let manifest = ["app.manifest", "app.manifest.xml"]
        .iter()
        .map(|n| assets.join(n))
        .find(|p| p.exists())
        .unwrap_or_else(|| assets.join("app.manifest"));
    let version = env!("CARGO_PKG_VERSION");
    let parts: Vec<&str> = version.split('.').collect();
    let v = format!("{},{},{},0", parts[0], parts.get(1).unwrap_or(&"0"), parts.get(2).unwrap_or(&"0"));
    let esc = |p: &Path| p.display().to_string().replace('\\', "\\\\");

    match find_rc() {
        Some(rc) => {
            let rc_file = out.join("app.rc");
            std::fs::write(
                &rc_file,
                format!(
                    "1 ICON \"{ico}\"\n\
                     1 24 \"{man}\"\n\
                     1 VERSIONINFO\nFILEVERSION {v}\nPRODUCTVERSION {v}\nFILEOS 0x40004\nFILETYPE 0x1\n\
                     BEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n BLOCK \"040904B0\"\n BEGIN\n\
                     VALUE \"FileDescription\", \"EmojiKey - emoji picker\"\n\
                     VALUE \"ProductName\", \"EmojiKey\"\n\
                     VALUE \"FileVersion\", \"{version}\"\n\
                     VALUE \"ProductVersion\", \"{version}\"\n\
                     VALUE \"OriginalFilename\", \"EmojiKey.exe\"\n\
                     END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n VALUE \"Translation\", 0x409, 1200\n END\nEND\n",
                    ico = esc(&ico),
                    man = esc(&manifest),
                ),
            )
            .unwrap();
            let res = out.join("app.res");
            let status = Command::new(&rc).arg("/nologo").arg("/fo").arg(&res).arg(&rc_file).status();
            if matches!(status, Ok(s) if s.success()) {
                println!("cargo:rustc-link-arg-bins={}", res.display());
                return;
            }
            println!("cargo:warning=rc.exe failed; building without icon resource");
        }
        None => println!("cargo:warning=rc.exe (Windows SDK) not found; building without embedded icon"),
    }
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
}
