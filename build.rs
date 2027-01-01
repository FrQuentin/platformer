//! Met l'icone et le nom du jeu dans le .exe de Windows, et donne au jeu sa version
//! pour le journal de plantage (voir src/crash.rs).

use std::{env, path::Path, process::Command};

/// Le titre du dernier commit est la version : "0.228 (e371a23)".
fn version() -> String {
    // Il change a chaque commit. Absent, cargo recompilerait a chaque fois.
    let history = ".git/logs/HEAD";
    if Path::new(history).exists() {
        println!("cargo:rerun-if-changed={history}");
    }
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let git = Command::new("git")
        .args(["log", "-1", "--format=%s (%h)"])
        .output();
    let found = git
        .ok()
        .filter(|git| git.status.success())
        .and_then(|git| String::from_utf8(git.stdout).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty() && !text.contains('\n'));
    // Sur GitHub, git refuse parfois de lire le dossier : il reste le commit.
    found
        .or_else(|| env::var("GITHUB_SHA").ok())
        .unwrap_or_else(|| "inconnue".into())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/kitsu.ico");
    println!("cargo:rustc-env=KITSU_VERSION={}", version());
    let system = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // Sous Linux, le jeu cherche le fichier de Steam a cote de lui.
    if system == "linux" && env::var_os("CARGO_FEATURE_STEAM").is_some() {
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
