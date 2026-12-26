use rgui_core::{Color, Rect};
use rgui_draw::font::Font;
use rgui_wayland::App;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Instant,
};

struct Counter;
static FONT_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bench.rfont"));
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
static IN_UPDATE: AtomicBool = AtomicBool::new(false);
static UPDATE_ALLOCS: AtomicU64 = AtomicU64::new(0);
static UPDATE_BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static ALLOCATOR: Counter = Counter;

// SAFETY: all allocation operations delegate unchanged to System, including
// layout and pointer arguments; relaxed atomics are only accounting counters.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        if IN_UPDATE.load(Ordering::Relaxed) {
            UPDATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
            UPDATE_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        // SAFETY: forwarding the same layout to the system allocator.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        if IN_UPDATE.load(Ordering::Relaxed) {
            UPDATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
            UPDATE_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        // SAFETY: forwarding the same layout to the system allocator.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarding the original pointer/layout to the system allocator.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        if IN_UPDATE.load(Ordering::Relaxed) {
            UPDATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
            UPDATE_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        }
        // SAFETY: forwarding original pointer/layout and requested size.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hybrid = std::env::args().any(|arg| arg == "--hybrid");
    let independent = hybrid || std::env::args().any(|arg| arg == "--independent");
    let text = std::env::args().any(|arg| arg == "--text");
    let grow_text = std::env::args().any(|arg| arg == "--grow-text");
    let compiled = std::env::args().any(|arg| arg == "--compiled");
    let mut app = App::new("rGUI allocation benchmark", 800, 600)?;
    app.set_background(Color::rgb(22, 24, 29));
    let rect = Rect::new(80, 80, 220, 130);
    let id = if independent {
        app.add_independent_rect(rect, Color::rgb(50, 160, 220))
    } else {
        app.add_rect(rect, Color::rgb(50, 160, 220))
    };
    let strike = if compiled {
        Some(
            Font::from_bytes(FONT_BYTES)
                .map_err(|_| "invalid benchmark font")?
                .strike(16)
                .ok_or("missing benchmark strike")?,
        )
    } else {
        None
    };
    let text_id = if let Some(strike) = strike {
        Some(app.add_compiled_text(strike, 48, 310, "CLICKS: 0", Color::rgb(234, 218, 157)))
    } else {
        (text || grow_text).then(|| app.add_text(48, 310, "CLICKS: 0", Color::rgb(234, 218, 157)))
    };
    if hybrid && !app.enable_hybrid() {
        return Err("hybrid protocols unavailable".into());
    }
    let update = |app: &mut App, i: usize| {
        app.set_color(
            id,
            if i.is_multiple_of(2) {
                Color::rgb(230, 110, 70)
            } else {
                Color::rgb(50, 160, 220)
            },
        );
        if let Some(id) = text_id {
            app.set_text(
                id,
                if i.is_multiple_of(2) {
                    if grow_text {
                        "CLICKS: 1000000000"
                    } else {
                        "CLICKS: 1"
                    }
                } else {
                    "CLICKS: 0"
                },
            );
        }
    };
    let warmup = app.benchmark_updates(32, update)?;
    let before = ALLOCS.load(Ordering::Relaxed);
    let bytes_before = BYTES.load(Ordering::Relaxed);
    let start = Instant::now();
    let committed = app.benchmark_updates_with_probe(256, update, |on| {
        IN_UPDATE.store(on, Ordering::Relaxed);
    })?;
    let elapsed = start.elapsed();
    println!(
        "requested=256 committed={committed} warmup_committed={warmup} \
        independent={independent} hybrid={hybrid} text={text} compiled={compiled} alloc_calls={} allocated_bytes={} \
        update_only_alloc_calls={} update_only_allocated_bytes={} elapsed_us={}",
        ALLOCS.load(Ordering::Relaxed) - before,
        BYTES.load(Ordering::Relaxed) - bytes_before,
        UPDATE_ALLOCS.load(Ordering::Relaxed),
        UPDATE_BYTES.load(Ordering::Relaxed),
        elapsed.as_micros()
    );
    Ok(())
}
