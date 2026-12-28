mod adblock;
#[cfg(target_os = "linux")]
mod browser_linux;
mod downloader;
mod importer;
mod protocol;
mod security;
mod storage;
mod updater;
mod url_utils;

#[cfg(target_os = "linux")]
fn main() {
    browser_linux::run();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!(
        "Aegis Browser — Linux Edition (GTK3 + WebKitGTK 4.1)\n\
         Compile and run this project on Linux (Ubuntu, Debian, Fedora, Arch, Mint, Pop!_OS),\n\
         or let GitHub Actions build the Linux release package automatically.\n\
         On Windows/macOS, you can still run `cargo test` to validate all core modules."
    );
}
