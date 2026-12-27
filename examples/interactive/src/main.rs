use rgui_core::{Color, Rect};
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new("rGUI interactive", 800, 600)?;
    app.set_background(Color::rgb(22, 24, 29));
    let id = if std::env::var_os("RGUI_INDEPENDENT").is_some() {
        app.add_independent_rect(Rect::new(80, 80, 220, 130), Color::rgb(50, 160, 220))
    } else {
        app.add_rect(Rect::new(80, 80, 220, 130), Color::rgb(50, 160, 220))
    };
    let mut active = false;
    app.run(move |app, x, y| {
        if app.shape(id).is_some_and(|shape| shape.rect.contains(x, y)) {
            active = !active;
            app.set_color(
                id,
                if active {
                    Color::rgb(230, 110, 70)
                } else {
                    Color::rgb(50, 160, 220)
                },
            );
        }
    })
}
