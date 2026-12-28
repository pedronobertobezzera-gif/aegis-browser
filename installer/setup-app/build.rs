use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/setup_ui.html");
    println!("cargo:rerun-if-changed=../../target/release/aegis-browser.exe");
    println!("cargo:rerun-if-changed=../../assets/aegis.ico");
    println!("cargo:rerun-if-changed=../../assets/aegis.rc");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let res_path = out_dir.join("aegis_setup.res");
        let rc_file = PathBuf::from("../../assets/aegis.rc");
        let assets_dir = PathBuf::from("../../assets");

        if rc_file.exists() {
            if let Some(rc_exe) = find_rc_exe() {
                let status = Command::new(rc_exe)
                    .current_dir(&assets_dir)
                    .args([
                        "/nologo",
                        "/fo",
                        res_path.to_str().unwrap(),
                        "aegis.rc",
                    ])
                    .status();
                if let Ok(st) = status {
                    if st.success() {
                        println!("cargo:rustc-link-arg-bins={}", res_path.display());
                    }
                }
            }
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for v in versions {
            let candidate = v.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    Some(PathBuf::from("rc.exe"))
}
