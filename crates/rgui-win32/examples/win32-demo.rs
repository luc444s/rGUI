#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use rgui_core::{Color, Rect};
    use rgui_win32::App;

    let mut app = App::new("rGUI Win32 demo", 640, 420)?;
    app.set_background(Color::rgb(24, 28, 34));
    app.add_text(28, 36, "RGUI WIN32 NATIVO", Color::rgb(240, 240, 245));
    app.add_text(28, 62, "CPU - GDI - USER32", Color::rgb(169, 181, 193));
    app.add_rounded_rect(Rect::new(28, 94, 584, 120), 18, Color::rgb(42, 50, 64));
    app.add_circle(64, 118, 42, Color::rgb(62, 100, 240));
    app.add_text(72, 136, "R", Color::rgb(255, 255, 255));
    app.add_text(126, 140, "Interfaz nativa Win32", Color::rgb(240, 240, 245));
    let button = Rect::new(28, 250, 190, 58);
    let button_id = app.add_rounded_rect(button, 12, Color::rgb(52, 120, 190));
    app.add_text(72, 274, "PULSAR", Color::rgb(255, 255, 255));
    let counter = app.add_text(28, 348, "CLICKS: 0", Color::rgb(234, 218, 157));
    if std::env::var_os("RGUI_IDLE_RELEASE").is_some() {
        app.set_release_idle_buffers(Some(std::time::Duration::from_millis(250)));
    }
    if std::env::args().any(|a| a == "--single-buffer") {
        app.set_single_buffer(true);
    }
    if std::env::args().any(|a| a == "--benchmark") {
        let commits = app.benchmark_updates(256, |app, i| {
            app.set_text(counter, if i % 2 == 0 { "CLICKS: 1" } else { "CLICKS: 0" });
            app.set_decoration_color(
                button_id,
                if i % 2 == 0 {
                    Color::rgb(40, 165, 125)
                } else {
                    Color::rgb(52, 120, 190)
                },
            );
        })?;
        println!("commits={commits}");
    }
    if std::env::args().any(|a| a == "--diagnostics") {
        app.print_render_diagnostics();
    }
    let mut clicks = 0u64;
    app.run(move |app, x, y| {
        if button.contains(x, y) {
            clicks += 1;
            app.set_text(counter, &format!("CLICKS: {clicks}"));
            app.set_decoration_color(
                button_id,
                if clicks.is_multiple_of(2) {
                    Color::rgb(52, 120, 190)
                } else {
                    Color::rgb(40, 165, 125)
                },
            );
        }
    })
}

#[cfg(not(windows))]
fn main() {
    eprintln!("rgui-win32 only runs on Windows");
}
