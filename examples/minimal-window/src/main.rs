use rgui_core::Color;
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new("rGUI minimal", 800, 600)?;
    app.set_background(Color::rgb(30, 40, 50));
    if std::env::var_os("RGUI_TEXT_SAMPLE").is_some() {
        app.add_text(32, 64, "rGUI TEXT 0123456789", Color::rgb(240, 240, 245));
    }
    app.run(|_, _, _| {})
}
