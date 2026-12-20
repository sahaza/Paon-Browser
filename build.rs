use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    let cef_dir = if target_os == "windows" {
        env::var("CEF_DIST_DIR")
            .unwrap_or_else(|_| format!("{}/cef/dist-windows/Release", manifest.display()))
    } else {
        env::var("CEF_DIST_DIR").unwrap_or_else(|_| format!("{}/cef/dist", manifest.display()))
    };
    let cef_path = PathBuf::from(&cef_dir);

    println!("cargo:rerun-if-env-changed=CEF_DIST_DIR");
    println!("cargo:rerun-if-changed={}", cef_path.display());

    if target_os == "windows" {
        // libcef.lib import library lives in the CEF windows dist Release dir
        assert!(
            cef_path.join("libcef.lib").exists(),
            "CEF 86 Windows distribution not found at {}. Run scripts/fetch_cef_windows.sh first.",
            cef_path.display()
        );
        println!("cargo:rustc-link-search=native={}", cef_path.canonicalize().unwrap().display());
    } else {
        let release_abs = cef_path.canonicalize().unwrap();
        assert!(
            cef_path.join("Chromium Embedded Framework.framework").exists(),
            "CEF 86 binary distribution not found at {}. Run scripts/fetch_cef.sh first.",
            cef_path.display()
        );
        // -F so the linker finds "Chromium Embedded Framework.framework"
        println!("cargo:rustc-link-arg=-F{}", release_abs.display());
        // dev convenience: allow `cargo run` outside the .app bundle
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", release_abs.display());
        println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks");
    }
}
