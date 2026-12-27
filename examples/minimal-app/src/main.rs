use rgui_core::{Color, Rect};
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new("rGUI minimal app", 800, 600)?;
    app.set_background(Color::rgb(24, 28, 34));
    app.add_text(48, 70, "APLICACIÓN MÍNIMA", Color::rgb(240, 240, 245));
    app.add_text(
        48,
        110,
        "INTERFAZ NATIVA WAYLAND",
        Color::rgb(169, 181, 193),
    );
    app.add_text(48, 145, "PULSA EL BOTON", Color::rgb(169, 181, 193));
    let button = Rect::new(48, 210, 210, 64);
    let shape = app.add_independent_rect(button, Color::rgb(52, 120, 190));
    app.add_text(76, 234, "PULSAR", Color::rgb(255, 255, 255));
    let counter = app.add_text(48, 310, "CLICKS: 0", Color::rgb(234, 218, 157));
    if std::env::var_os("RGUI_DISABLE_HYBRID").is_none() {
        app.enable_hybrid();
    }
    let mut clicks = 0u64;
    app.run(move |app, x, y| {
        if button.contains(x, y) {
            clicks += 1;
            app.set_color(
                shape,
                if clicks.is_multiple_of(2) {
                    Color::rgb(52, 120, 190)
                } else {
                    Color::rgb(40, 165, 125)
                },
            );
            app.set_text(counter, &format!("CLICKS: {clicks}"));
        }
    })
}
