use rgui_core::{Color, Rect};
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new("rGUI rectangles", 800, 600)?;
    app.set_background(Color::rgb(22, 24, 29));
    app.add_rect(Rect::new(30, 40, 210, 110), Color::rgb(210, 80, 80));
    let id = app.add_rect(Rect::new(150, 90, 250, 130), Color::rgba(80, 160, 240, 200));
    app.set_clip(id, Rect::new(180, 100, 170, 100));
    app.add_text(32, 270, "rGUI TEXT 0123456789", Color::rgb(240, 240, 245));
    app.run(|_, _, _| {})
}
