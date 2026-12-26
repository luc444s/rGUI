use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/Quicksand-Regular.ttf");
    let font = fs::read("assets/Quicksand-Regular.ttf").unwrap();
    let options = rgui_fontc::Options {
        sizes: vec![12, 14, 16, 20, 24, 28, 32, 40],
        chars: rgui_fontc::charset("latin").unwrap(),
        alpha: 4,
        replacement: '?',
        kerning: false,
    };
    let output = rgui_fontc::compile(&font, &options).unwrap();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("demo.rfont"),
        output,
    )
    .unwrap();
}
