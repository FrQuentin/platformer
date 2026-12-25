//! Met l'icone et le nom du jeu dans le .exe de Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/kitsu.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("icon/kitsu.ico")
        .set("ProductName", "Kitsu")
        .set("FileDescription", "Kitsu")
        .compile()
        .expect("l'icone du .exe n'a pas pu etre ajoutee");
}
