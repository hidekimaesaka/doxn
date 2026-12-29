fn main() {
    println!("cargo:rerun-if-env-changed=KATCH_UPDATER_PUBLIC_KEY");
    println!(
        "cargo:rustc-env=KATCH_TARGET={}",
        std::env::var("TARGET").unwrap()
    );
    tauri_build::build()
}
