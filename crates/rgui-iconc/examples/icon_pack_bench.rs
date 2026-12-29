//! Reproducible microbenchmark for RPACK open/resolve/prepare/visit.
use rgui_iconc::{compile_pack_with, PackMetadata};
use rgui_icons::IconPack;
use std::{hint::black_box, time::Instant};

fn measure(label: &str, iterations: u32, mut run: impl FnMut()) {
    let start = Instant::now();
    for _ in 0..iterations {
        run();
    }
    let elapsed = start.elapsed();
    let each = elapsed / iterations;
    println!("{label}: {each:?}/iter ({iterations} iterations, total {elapsed:?})");
    black_box(each);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let count = 256;
    let sources: Vec<(String, String)> = (0..count)
        .map(|index| {
            let r = index % 256;
            let g = (index * 7) % 256;
            let b = (index * 13) % 256;
            (
                format!("icon-{index:04}"),
                format!(
                    r##"<svg viewBox="0 0 48 48"><g fill="#{r:02x}{g:02x}{b:02x}"><rect x="2" y="2" width="44" height="44"/><path d="M4 44L24 4L44 44Z"/></g></svg>"##
                ),
            )
        })
        .collect();
    let refs: Vec<(&str, &str)> = sources
        .iter()
        .map(|(name, svg)| (name.as_str(), svg.as_str()))
        .collect();
    let start = Instant::now();
    let bytes = compile_pack_with(
        &refs,
        &[],
        &PackMetadata::new("Benchmark", "CC0-1.0").license_text("Benchmark fixture"),
    )?;
    println!(
        "compile {count} icons: {:?}, pack {} bytes",
        start.elapsed(),
        bytes.len()
    );
    let path = std::path::PathBuf::from("/tmp/opencode")
        .join(format!("rgui-icon-bench-{}.rpack", std::process::id()));
    std::fs::write(&path, &bytes)?;
    measure("open+validate", 200, || {
        black_box(IconPack::open(&path).unwrap());
    });
    let pack = IconPack::open(&path)?;
    measure("resolve binary search", 200_000, || {
        black_box(pack.resolve("icon-0123").is_some());
    });
    let icon = pack.resolve("icon-0123").unwrap();
    measure("prepare (owned, once)", 20_000, || {
        let prepared = icon.prepare_owned();
        black_box(prepared);
    });
    let prepared = icon.prepare_owned();
    measure("visit prepared geometry", 1_000_000, || {
        let mut ops = 0usize;
        prepared.visit(|op| {
            black_box(op);
            ops += 1;
        });
        black_box(ops);
    });
    std::fs::remove_file(path)?;
    Ok(())
}
