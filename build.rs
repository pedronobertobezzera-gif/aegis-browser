use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=ui/styles.css");
    println!("cargo:rerun-if-changed=ui/app.js");
    println!("cargo:rerun-if-changed=ui/logo_data_uri.txt");
    println!("cargo:rerun-if-changed=assets/aegis.ico");
    println!("cargo:rerun-if-changed=assets/aegis.rc");

    // Compila e embute o ícone próprio do Aegis no .exe Windows via rc.exe do Windows SDK
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let res_path = out_dir.join("aegis.res");
        let rc_file = PathBuf::from("assets").join("aegis.rc");

        if rc_file.exists() {
            if let Some(rc_exe) = find_rc_exe() {
                let status = Command::new(rc_exe)
                    .args([
                        "/nologo",
                        "/fo",
                        res_path.to_str().unwrap(),
                        rc_file.to_str().unwrap(),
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
