use rgui_core::Rect;

/// Compact, explicit layout: no retained widget tree or hidden traversal.
pub fn inset(bounds: Rect, horizontal: u32, vertical: u32) -> Rect {
    Rect::new(
        bounds.x.saturating_add(horizontal as i32),
        bounds.y.saturating_add(vertical as i32),
        bounds.w.saturating_sub(horizontal.saturating_mul(2)),
        bounds.h.saturating_sub(vertical.saturating_mul(2)),
    )
}
