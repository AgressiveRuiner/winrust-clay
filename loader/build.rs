//! Список файлов выпуска с суммами вшивается в программу: чужой файл она не поставит.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-env-changed=CLAY_FILES");
    // Без CLAY_FILES (обычная сборка у себя) список пуст, и ставить нечего.
    let list = env::var("CLAY_FILES").map(|p| {
        println!("cargo:rerun-if-changed={p}");
        fs::read_to_string(&p).expect("список файлов")
    });
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("files.txt");
    fs::write(out, list.unwrap_or_default()).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set_manifest_file("assets/app.manifest");
        res.set("FileDescription", "Глина для WinRust");
        res.set("ProductName", "WinRust Clay Setup");
        res.compile().expect("ресурсы Windows");
    }
}
