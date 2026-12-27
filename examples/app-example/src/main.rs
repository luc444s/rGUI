//! An interactive component gallery; no timers, animations or runtime font engine.
use rgui_core::{Color, Rect};
use rgui_draw::font::{Font, Strike};
#[cfg(all(not(feature = "x11"), not(feature = "win32")))]
use rgui_wayland::App;
#[cfg(feature = "x11")]
use rgui_x11::App;
#[cfg(feature = "win32")]
use rgui_win32::App;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::Instant,
};

struct Count;
static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Count = Count;
// SAFETY: forwards the original pointers and layouts unchanged to System.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(new_size, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

static FONT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/app.rfont"));

const ROOT: Color = Color::rgb(246, 248, 252);
const INK: Color = Color::rgb(32, 42, 65);
const MUTED: Color = Color::rgb(103, 116, 138);
const WHITE: Color = Color::rgb(255, 255, 255);
const BLUE: Color = Color::rgb(62, 100, 240);
const BLUE_LIGHT: Color = Color::rgb(226, 233, 255);
const GREEN: Color = Color::rgb(60, 183, 137);
const SOFT: Color = Color::rgb(235, 239, 246);
const SIDEBAR: Color = Color::rgb(25, 34, 57);
const SIDEBAR_MUTED: Color = Color::rgb(156, 169, 195);

fn rect(x: i32, y: i32, w: u32, h: u32) -> Rect {
    Rect::new(x, y, w, h)
}
fn label(app: &mut App, font: Strike<'static>, x: i32, y: i32, text: &str, color: Color) -> usize {
    app.add_compiled_text(font, x, y, text, color)
}
fn hit(x: f64, y: f64, rect: Rect) -> bool {
    rect.contains(x, y)
}
/// Center the glyphs' actual ink, not the font line box or character advance,
/// inside a circular badge.
fn centered_label(
    app: &mut App,
    font: Strike<'static>,
    scale: u32,
    circle: Rect,
    text: &str,
    color: Color,
) -> usize {
    let (left, top, right, bottom) = font.ink_bounds(text).unwrap_or((0, 0, 0, 0));
    let center_x = f64::from(circle.x) + f64::from(circle.w) / 2.0;
    let center_y = f64::from(circle.y) + f64::from(circle.h) / 2.0;
    let factor = 2.0 * f64::from(scale);
    let x = (center_x - f64::from(left + right) / factor).round() as i32;
    let baseline = (center_y - f64::from(top + bottom) / factor).round() as i32;
    label(app, font, x, baseline, text, color)
}
fn card(app: &mut App, bounds: Rect, radius: u32, color: Color) -> usize {
    app.add_solid_card(bounds, radius, color, ROOT)
        .unwrap_or_else(|| app.add_rounded_rect(bounds, radius, color))
}
fn solid_over(app: &mut App, bounds: Rect, radius: u32, color: Color, backdrop: Color) -> usize {
    app.add_solid_card(bounds, radius, color, backdrop)
        .unwrap_or_else(|| app.add_rounded_rect(bounds, radius, color))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let font = Font::from_bytes(FONT)?;
    let mut app = App::new_borderless(1020, 700)?;
    app.set_background(ROOT);
    let hybrid = app.enable_hybrid();
    if hybrid
        && !app.set_hybrid_regions(&[
            rect(0, 0, 206, 116),
            rect(0, 116, 206, 174),
            rect(0, 590, 206, 110),
            rect(206, 0, 620, 110),
            rect(900, 0, 120, 110),
            rect(206, 110, 616, 116),
            rect(822, 110, 198, 116),
            rect(206, 226, 397, 94),
            rect(206, 320, 397, 60),
            rect(206, 380, 397, 58),
            rect(603, 226, 417, 94),
            rect(603, 320, 290, 118),
            rect(893, 320, 127, 118),
            rect(206, 438, 522, 87),
            rect(206, 525, 522, 67),
            rect(206, 592, 522, 108),
            rect(728, 438, 292, 117),
            rect(728, 555, 292, 145),
        ])
    {
        return Err("could not configure content planes".into());
    }
    let scale = if hybrid { app.output_scale().min(2) } else { 1 };
    app.set_compiled_text_scale(scale);
    let body = font
        .strike((16 * scale) as u16)
        .ok_or("missing body strike")?;
    let caption = font
        .strike((14 * scale) as u16)
        .ok_or("missing caption strike")?;
    let heading = font
        .strike((20 * scale) as u16)
        .ok_or("missing heading strike")?;
    let hero = font
        .strike((24 * scale) as u16)
        .ok_or("missing hero strike")?;

    // One uniform sidebar uses the existing single-pixel subsurface when
    // available; all other shapes and text share one localized SHM plane.
    app.add_independent_rect(rect(0, 0, 206, 700), SIDEBAR);
    app.add_circle(26, 25, 28, BLUE);
    centered_label(&mut app, body, scale, rect(26, 25, 28, 28), "r", WHITE);
    label(&mut app, heading, 65, 47, "rGUI", WHITE);
    label(&mut app, caption, 26, 94, "COMPONENTES", SIDEBAR_MUTED);

    let nav = [
        (rect(16, 124, 174, 43), "Vista general"),
        (rect(16, 176, 174, 43), "Biblioteca"),
        (rect(16, 228, 174, 43), "Preferencias"),
    ];
    let nav_ids = nav.map(|(bounds, _)| app.add_rounded_rect(bounds, 12, SIDEBAR));
    let nav_dots = [
        app.add_circle(29, 141, 10, GREEN),
        app.add_circle(29, 193, 10, Color::rgba(0, 0, 0, 0)),
        app.add_circle(29, 245, 10, Color::rgba(0, 0, 0, 0)),
    ];
    let mut nav_text = [0usize; 3];
    for (i, (_, text)) in nav.iter().enumerate() {
        nav_text[i] = label(
            &mut app,
            body,
            49,
            151 + 52 * i as i32,
            text,
            if i == 0 { WHITE } else { SIDEBAR_MUTED },
        );
    }
    app.set_decoration_color(nav_ids[0], Color::rgb(44, 58, 91));
    app.add_rounded_rect(rect(22, 607, 162, 65), 15, Color::rgb(39, 51, 79));
    label(&mut app, caption, 35, 635, "SIN ANIMACIONES", SIDEBAR_MUTED);
    label(&mut app, caption, 35, 657, "CPU · Wayland", WHITE);

    // Header and hero card.
    label(&mut app, hero, 240, 55, "Componentes", INK);
    label(
        &mut app,
        caption,
        241,
        81,
        "Una muestra interactiva de rGUI",
        MUTED,
    );
    app.add_circle(952, 23, 40, SOFT);
    centered_label(&mut app, heading, scale, rect(952, 23, 40, 40), "×", INK);
    card(&mut app, rect(240, 110, 742, 113), 23, BLUE);
    app.add_circle(875, 127, 74, Color::rgba(255, 255, 255, 32));
    label(&mut app, hero, 266, 159, "Todo en su lugar.", WHITE);
    label(
        &mut app,
        body,
        267,
        190,
        "Tipografía nítida, formas suaves e interacción real.",
        WHITE,
    );
    app.add_rounded_rect(rect(822, 176, 136, 27), 13, Color::rgb(82, 117, 244));
    label(&mut app, caption, 838, 195, "EDICIÓN 0.1", WHITE);

    // Buttons, actions and a live counter.
    card(&mut app, rect(240, 242, 355, 190), 19, WHITE);
    label(&mut app, heading, 261, 277, "Acciones", INK);
    label(
        &mut app,
        caption,
        261,
        302,
        "Botones con estados y eventos.",
        MUTED,
    );
    let primary = rect(260, 327, 156, 45);
    let secondary = rect(425, 327, 150, 45);
    let primary_id = app.add_rounded_rect(primary, 13, BLUE);
    app.add_rounded_rect(secondary, 13, SOFT);
    label(&mut app, body, 279, 355, "Crear archivo", WHITE);
    label(&mut app, body, 442, 355, "Restablecer", INK);
    let counter = label(&mut app, caption, 261, 406, "Acciones realizadas: 0", MUTED);

    // Two functional switches: separate track and knob decorations.
    card(&mut app, rect(611, 242, 371, 190), 19, WHITE);
    label(&mut app, heading, 632, 277, "Preferencias", INK);
    label(
        &mut app,
        caption,
        632,
        302,
        "Pulsa para activar o desactivar.",
        MUTED,
    );
    label(&mut app, body, 632, 348, "Notificaciones", INK);
    label(&mut app, body, 632, 398, "Modo compacto", INK);
    let tracks = [
        app.add_rounded_rect(rect(905, 323, 54, 30), 15, SOFT),
        app.add_rounded_rect(rect(905, 373, 54, 30), 15, SOFT),
    ];
    let knobs = [
        [
            app.add_circle(909, 327, 22, WHITE),
            app.add_circle(933, 327, 22, Color::rgba(0, 0, 0, 0)),
        ],
        [
            app.add_circle(909, 377, 22, WHITE),
            app.add_circle(933, 377, 22, Color::rgba(0, 0, 0, 0)),
        ],
    ];

    // Selectable list and circular action button.
    card(&mut app, rect(240, 449, 480, 221), 19, WHITE);
    label(&mut app, heading, 261, 484, "Vista previa", INK);
    label(
        &mut app,
        caption,
        261,
        507,
        "Selecciona una tarjeta para explorar.",
        MUTED,
    );
    let rows = [rect(258, 527, 444, 60), rect(258, 597, 444, 60)];
    let row_ids = [
        solid_over(&mut app, rows[0], 12, BLUE_LIGHT, WHITE),
        solid_over(&mut app, rows[1], 12, Color::rgb(250, 251, 253), WHITE),
    ];
    app.add_circle(269, 539, 36, Color::rgb(255, 205, 159));
    app.add_circle(269, 609, 36, Color::rgb(178, 220, 252));
    centered_label(&mut app, body, scale, rect(269, 539, 36, 36), "A", INK);
    centered_label(&mut app, body, scale, rect(269, 609, 36, 36), "B", INK);
    label(&mut app, body, 319, 551, "Información", INK);
    label(&mut app, caption, 319, 573, "Última edición: hoy", MUTED);
    label(&mut app, body, 319, 621, "Configuración", INK);
    label(&mut app, caption, 319, 643, "Actualizado ayer", MUTED);

    card(&mut app, rect(736, 449, 246, 221), 19, WHITE);
    label(&mut app, heading, 757, 484, "Selección", INK);
    label(&mut app, caption, 757, 512, "Elemento activo", MUTED);
    let selected_label = label(&mut app, body, 757, 547, "Información", BLUE);
    app.add_circle(758, 579, 10, GREEN);
    label(&mut app, caption, 778, 589, "Sincronizado", MUTED);
    let circular = rect(923, 606, 45, 45);
    let circular_id = app.add_circle(circular.x, circular.y, circular.w, BLUE);
    centered_label(&mut app, heading, scale, circular, "+", WHITE);
    label(&mut app, caption, 757, 636, "Nueva acción", MUTED);

    println!("app-example: sin barra superior; escala física {scale}×; botón de cierre arriba a la derecha");
    if std::env::args().any(|arg| arg == "--benchmark") {
        let update = |app: &mut App, i: usize| {
            let on = i.is_multiple_of(2);
            app.set_text(
                counter,
                if on {
                    "Acciones realizadas: 1"
                } else {
                    "Acciones realizadas: 0"
                },
            );
            app.set_decoration_color(primary_id, if on { BLUE } else { GREEN });
            app.set_decoration_color(tracks[0], if on { GREEN } else { SOFT });
            app.set_decoration_color(
                knobs[0][0],
                if on { Color::rgba(0, 0, 0, 0) } else { WHITE },
            );
            app.set_decoration_color(
                knobs[0][1],
                if on { WHITE } else { Color::rgba(0, 0, 0, 0) },
            );
            let selected = usize::from(on);
            app.set_decoration_color(row_ids[0], if selected == 0 { BLUE_LIGHT } else { WHITE });
            app.set_decoration_color(row_ids[1], if selected == 1 { BLUE_LIGHT } else { WHITE });
            app.set_text(
                selected_label,
                if selected == 0 {
                    "Información"
                } else {
                    "Configuración"
                },
            );
        };
        app.benchmark_updates(32, update)?;
        let start = Instant::now();
        let commits = app.benchmark_updates_with_probe(256, update, |active| {
            COUNTING.store(active, Ordering::Relaxed)
        })?;
        println!("updates=256 commits={commits} elapsed_us={} update_alloc_calls={} update_alloc_bytes={}",
            start.elapsed().as_micros(), ALLOCS.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    }
    if std::env::args().any(|arg| arg == "--diagnostics") {
        app.benchmark_updates(1, |_, _| {})?;
        app.print_render_diagnostics();
    }
    let mut actions = 0u32;
    let mut switches = [false; 2];
    let mut selected = 0usize;
    let mut active_nav = 0usize;
    app.run(move |app, x, y| {
        if hit(x, y, rect(952, 23, 40, 40)) {
            app.close();
        } else if let Some(i) = nav.iter().position(|(bounds, _)| hit(x, y, *bounds)) {
            if i != active_nav {
                app.set_decoration_color(nav_ids[active_nav], SIDEBAR);
                app.set_decoration_color(nav_ids[i], Color::rgb(44, 58, 91));
                app.set_decoration_color(nav_dots[active_nav], Color::rgba(0, 0, 0, 0));
                app.set_decoration_color(nav_dots[i], GREEN);
                app.set_text_color(nav_text[active_nav], SIDEBAR_MUTED);
                app.set_text_color(nav_text[i], WHITE);
                active_nav = i;
            }
        } else if hit(x, y, primary) || hit(x, y, circular) {
            actions = actions.saturating_add(1);
            app.set_text(counter, &format!("Acciones realizadas: {actions}"));
            app.set_decoration_color(
                primary_id,
                if actions.is_multiple_of(2) {
                    BLUE
                } else {
                    Color::rgb(48, 83, 211)
                },
            );
            app.set_decoration_color(
                circular_id,
                if actions.is_multiple_of(2) {
                    BLUE
                } else {
                    GREEN
                },
            );
        } else if hit(x, y, secondary) {
            actions = 0;
            app.set_text(counter, "Acciones realizadas: 0");
            app.set_decoration_color(primary_id, BLUE);
            app.set_decoration_color(circular_id, BLUE);
        } else if let Some(i) = [rect(905, 323, 54, 30), rect(905, 373, 54, 30)]
            .iter()
            .position(|bounds| hit(x, y, *bounds))
        {
            switches[i] = !switches[i];
            app.set_decoration_color(tracks[i], if switches[i] { GREEN } else { SOFT });
            app.set_decoration_color(
                knobs[i][0],
                if switches[i] {
                    Color::rgba(0, 0, 0, 0)
                } else {
                    WHITE
                },
            );
            app.set_decoration_color(
                knobs[i][1],
                if switches[i] {
                    WHITE
                } else {
                    Color::rgba(0, 0, 0, 0)
                },
            );
        } else if let Some(i) = rows.iter().position(|bounds| hit(x, y, *bounds)) {
            if selected != i {
                app.set_decoration_color(row_ids[selected], Color::rgb(250, 251, 253));
                app.set_decoration_color(row_ids[i], BLUE_LIGHT);
                app.set_text(
                    selected_label,
                    if i == 0 {
                        "Información"
                    } else {
                        "Configuración"
                    },
                );
                selected = i;
            }
        }
    })
}
