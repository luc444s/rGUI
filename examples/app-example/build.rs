use std::{env, fs, path::PathBuf};

fn main() {
    let path = "../font-demo/assets/Quicksand-Regular.ttf";
    println!("cargo:rerun-if-changed={path}");
    let options = rgui_fontc::Options {
        sizes: vec![14, 16, 20, 24, 28, 32, 40, 48],
        chars: rgui_fontc::charset("latin1").unwrap(),
        alpha: 4,
        replacement: '?',
        kerning: false,
    };
    let output = rgui_fontc::compile(&fs::read(path).unwrap(), &options).unwrap();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app.rfont"),
        output,
    )
    .unwrap();
}
