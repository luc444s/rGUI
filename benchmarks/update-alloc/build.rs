use std::{env, fs, path::PathBuf};
fn main() {
    let path = "../../examples/font-demo/assets/Quicksand-Regular.ttf";
    println!("cargo:rerun-if-changed={path}");
    let options = rgui_fontc::Options {
        sizes: vec![16],
        chars: rgui_fontc::charset("latin").unwrap(),
        alpha: 4,
        replacement: '?',
        kerning: false,
    };
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bench.rfont"),
        rgui_fontc::compile(&fs::read(path).unwrap(), &options).unwrap(),
    )
    .unwrap();
}
