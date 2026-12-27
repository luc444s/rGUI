use rgui_core::Color;
use rgui_draw::font::Font;
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;
use std::time::Instant;

static FONT_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/demo.rfont"));
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let font = Font::from_bytes(FONT_BYTES).map_err(|_| "invalid embedded font")?;
    let args: Vec<String> = std::env::args().collect();
    let labels = args
        .iter()
        .position(|s| s == "--labels")
        .map(|i| {
            args.get(i + 1)
                .ok_or("missing count")?
                .parse::<usize>()
                .map_err(|_| "invalid count")
        })
        .transpose()?
        .unwrap_or(4);
    if labels > 30 {
        return Err("at most 30 labels".into());
    }
    let mut app = App::new("Compiled font demo", 650, 430)?;
    app.set_background(Color::rgb(24, 28, 34));
    let scale = if app.enable_hybrid() {
        app.output_scale().min(2)
    } else {
        1
    };
    app.set_compiled_text_scale(scale);
    let normal = font
        .strike((16 * scale) as u16)
        .ok_or("missing native strike")?;
    let small = font
        .strike((14 * scale) as u16)
        .ok_or("missing native strike")?;
    println!("font-demo: physical_scale={scale} (native antialiased text plane)");
    let lines = [
        "Información  Configuración  Imágenes",
        "Español  Año  ¿Eliminar archivo?",
        "¡Operación completada!  € $ £ ¥",
    ];
    for i in 0..labels {
        let (x, y) = if labels > 5 {
            (24, 56 + i as i32 * 12)
        } else {
            (36, 90 + i as i32 * 42)
        };
        app.add_compiled_text(
            if labels > 5 { small } else { normal },
            x,
            y,
            lines[i % lines.len()],
            Color::rgb(240, 240, 245),
        );
    }
    if args.iter().any(|s| s == "--measure") {
        let start = Instant::now();
        let mut width = 0u64;
        for _ in 0..100_000 {
            width += u64::from(normal.measure("Configuración AV €").0);
        }
        println!(
            "measure_calls=100000 elapsed_us={} checksum={width}",
            start.elapsed().as_micros()
        );
    }
    if args.iter().any(|s| s == "--updates") && labels > 0 {
        let commits = app.benchmark_updates(32, |app, i| {
            app.set_text(
                0,
                if i % 2 == 0 {
                    "Información"
                } else {
                    "Configuración"
                },
            );
        })?;
        let start = Instant::now();
        let commits = app.benchmark_updates(256, |app, i| {
            app.set_text(
                0,
                if i % 2 == 0 {
                    "Información"
                } else {
                    "Configuración"
                },
            );
        })? + commits;
        println!(
            "updates=288 commits={commits} elapsed_us={} (includes Wayland roundtrips)",
            start.elapsed().as_micros()
        );
    }
    if args.iter().any(|s| s == "--switch-sizes") && labels > 0 {
        let strikes = [12, 14, 16, 20].map(|size| font.strike((size * scale) as u16).unwrap());
        app.benchmark_updates(32, |app, i| app.set_text_strike(0, strikes[i % 4]))?;
        let start = Instant::now();
        let commits =
            app.benchmark_updates(256, |app, i| app.set_text_strike(0, strikes[i % 4]))?;
        println!(
            "size_switches=256 commits={commits} elapsed_us={} (includes Wayland roundtrips)",
            start.elapsed().as_micros()
        );
    }
    app.run(|_, _, _| {})
}
