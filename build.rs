// Embed the SF Surf icon + VERSIONINFO metadata into the Windows .exe.
// Metadata (CompanyName/ProductName/version...) is NOT code signing:
// SmartScreen still shows "unknown publisher" until a real certificate
// (OV/EV/Azure Trusted Signing) signs the binary.
// No extra crates: decode assets/icon.ico.b64 (text, so it can live in the
// repo), then compile app.rc with windres (GNU target) or rc.exe (MSVC).
// If no resource compiler is found, the build still succeeds without it.
use std::path::{Path, PathBuf};
use std::process::Command;

fn b64decode(s: &str) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for &c in s.as_bytes() {
        if c == b'=' { break; }
        if let Some(v) = val(c) {
            acc = (acc << 6) | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
            }
        }
    }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico.b64");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let Ok(b64) = std::fs::read_to_string(root.join("assets/icon.ico.b64")) else { return };
    let ico = out.join("icon.ico");
    if std::fs::write(&ico, b64decode(&b64)).is_err() { return; }
    let rc = out.join("app.rc");
    let ver = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.6".into());
    let mut parts = [0u32; 4];
    for (i, part) in ver.split('.').take(3).enumerate() {
        parts[i] = part.parse().unwrap_or(0);
    }
    let (a, b, c, d) = (parts[0], parts[1], parts[2], parts[3]);
    let rc_text = format!(
        "1 ICON \"{icon}\"\n\
         1 VERSIONINFO\n\
         FILEVERSION {a},{b},{c},{d}\n\
         PRODUCTVERSION {a},{b},{c},{d}\n\
         FILEFLAGSMASK 0x3fL\n\
         FILEFLAGS 0x0L\n\
         FILEOS 0x40004L\n\
         FILETYPE 0x1L\n\
         FILESUBTYPE 0x0L\n\
         BEGIN\n\
           BLOCK \"StringFileInfo\"\n\
           BEGIN\n\
             BLOCK \"040904b0\"\n\
             BEGIN\n\
               VALUE \"CompanyName\", \"ORNBUZZ / Leonardo\"\n\
               VALUE \"FileDescription\", \"SF Surf - light, safe, non-profit browser\"\n\
               VALUE \"FileVersion\", \"{ver}\"\n\
               VALUE \"InternalName\", \"SF-Surf\"\n\
               VALUE \"LegalCopyright\", \"Copyright (c) ORNBUZZ / Leonardo - SF Surf non-profit project\"\n\
               VALUE \"OriginalFilename\", \"SF-Surf.exe\"\n\
               VALUE \"ProductName\", \"SF Surf\"\n\
               VALUE \"ProductVersion\", \"{ver}\"\n\
             END\n\
           END\n\
           BLOCK \"VarFileInfo\"\n\
           BEGIN\n\
             VALUE \"Translation\", 0x409, 1200\n\
           END\n\
         END\n",
        icon = ico.display().to_string().replace('\\', "/"),
    );
    if std::fs::write(&rc, rc_text).is_err() { return; }

    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if env == "gnu" {
        for tool in ["x86_64-w64-mingw32-windres", "windres"] {
            let obj = out.join("app_icon.o");
            let ok = Command::new(tool)
                .args([rc.as_os_str(), "-O".as_ref(), "coff".as_ref(), "-o".as_ref(), obj.as_os_str()])
                .status().map(|s| s.success()).unwrap_or(false);
            if ok {
                println!("cargo:rustc-link-arg={}", obj.display());
                return;
            }
        }
    } else {
        // MSVC: find rc.exe in PATH or the Windows 10/11 SDK.
        let mut candidates: Vec<PathBuf> = vec![PathBuf::from("rc.exe")];
        for base in [r"C:\Program Files (x86)\Windows Kits\10\bin", r"C:\Program Files\Windows Kits\10\bin"] {
            if let Ok(entries) = std::fs::read_dir(base) {
                for e in entries.flatten() {
                    candidates.push(e.path().join("x64/rc.exe"));
                }
            }
        }
        for tool in candidates {
            if tool != Path::new("rc.exe") && !tool.exists() { continue; }
            let res = out.join("app_icon.res");
            let ok = Command::new(&tool)
                .arg(format!("/fo{}", res.display()))
                .arg(&rc)
                .status().map(|s| s.success()).unwrap_or(false);
            if ok {
                println!("cargo:rustc-link-arg={}", res.display());
                return;
            }
        }
    }
    println!("cargo:warning=SF Surf icon not embedded (no resource compiler found)");
}
