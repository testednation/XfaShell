fn main() {
    println!("cargo:rustc-link-lib=gdi32");
    println!("cargo:rustc-link-lib=advapi32");
    println!("cargo:rustc-link-lib=shell32");
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=ole32");

    if std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default() == "x86" {
        println!("cargo:rustc-cdylib-link-arg=-Wl,--kill-at");
        println!("cargo:rustc-cdylib-link-arg=-Wl,--enable-stdcall-fixup");
    }
}
