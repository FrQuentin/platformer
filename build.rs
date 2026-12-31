//! Met l'icone et le nom du jeu dans le .exe de Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/kitsu.ico");
    let system = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // Sous Linux, le jeu cherche le fichier de Steam a cote de lui.
    if system == "linux" && std::env::var_os("CARGO_FEATURE_STEAM").is_some() {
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
