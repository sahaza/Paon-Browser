use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let cef_dist = env::var("CEF_DIST_DIR").unwrap_or_else(|_| {
        format!(
            "{}/cef/cef_binary_86.0.24+g4183a59+chromium-86.0.4240.198_macosx64",
            manifest.display()
        )
    });
    let release = PathBuf::from(&cef_dist).join("Release");

    println!("cargo:rerun-if-env-changed=CEF_DIST_DIR");
    println!("cargo:rerun-if-changed={}", release.display());

    assert!(
        release.join("Chromium Embedded Framework.framework").exists(),
        "CEF 86 binary distribution not found at {}. Run scripts/fetch_cef.sh first.",
        release.display()
    );

    let release_abs = release.canonicalize().unwrap();
    // -F so the linker finds "Chromium Embedded Framework.framework"
    println!("cargo:rustc-link-arg=-F{}", release_abs.display());
    // dev convenience: allow `cargo run` outside the .app bundle
    println!(
        "cargo:rustc-link-arg=-Wl,-rpath,{}",
        release_abs.display()
    );
}
