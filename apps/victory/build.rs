use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=VICTORY_ICON_PATH");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = std::env::var_os("VICTORY_ICON_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"D:\victory-data\blacksi.ico"));
    if !icon.exists() {
        return;
    }
    println!("cargo:rerun-if-changed={}", icon.display());

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("victory_icon.rc");
    let res_path = out_dir.join("victory_icon.res");
    let escaped = icon.to_string_lossy().replace('\\', "\\\\");
    std::fs::write(&rc_path, format!("1 ICON \"{escaped}\"\n")).unwrap();

    let rc_exe = find_rc_exe().unwrap_or_else(|| PathBuf::from("rc.exe"));
    let status = Command::new(rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg(&rc_path)
        .status();
    if let Ok(s) = status
        && s.success()
    {
        println!("cargo:rustc-link-arg-bin=victory={}", res_path.display());
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut best: Option<PathBuf> = None;
    if let Ok(entries) = std::fs::read_dir(kits) {
        for e in entries.flatten() {
            let p = e.path().join("x64").join("rc.exe");
            if p.exists() {
                best = Some(p);
            }
        }
    }
    best
}
