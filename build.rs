fn main() {
    println!("cargo:rerun-if-changed=assets/cucut.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !std::path::Path::new("assets/cucut.ico").exists() {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("assets/cucut.ico").set("ProductName", "Cucut").set("FileDescription", "Cucut - editor video").set_language(0x0421);
    // Tanpa Windows SDK program tetap jadi, hanya tanpa ikon di file exe.
    if let Err(e) = r.compile() {
        println!("cargo:warning=ikon exe dilewati: {e}");
    }
}
