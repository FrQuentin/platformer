//! Met l'icone et le nom du jeu dans le .exe de Windows. Sous Linux, dit au jeu
//! ou trouver Steam.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/kitsu.ico");
    let system = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if system == "linux" && std::env::var_os("CARGO_FEATURE_STEAM").is_some() {
        // A cote de lui, comme sur Mac et Windows.
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
    if system != "windows" {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("icon/kitsu.ico")
        .set("ProductName", "Kitsu")
        .set("FileDescription", "Kitsu")
        .compile()
        .expect("l'icone du .exe n'a pas pu etre ajoutee");
}
