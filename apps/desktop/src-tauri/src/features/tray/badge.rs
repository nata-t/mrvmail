//! The unread badge drawn into the tray icon (10.5.3), as Thunderbird's
//! `mergeTrayIconBadge` does: `StatusNotifierItem` overlay icons are
//! unreliable on KDE and `AppIndicator`, so the count is part of the pixels.
use super::digits::{GLYPH_HEIGHT, GLYPH_WIDTH, glyph, lit};

/// `--red-450` (`primitives.css`), the darker of the two danger reds, so the
/// badge reads on light and dark panels alike.
const BADGE: [u8; 4] = [0xCE, 0x5C, 0x5D, 0xFF];
const FIGURES: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];

/// RGBA8 pixels, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    fn put(&mut self, x: u32, y: u32, color: [u8; 4]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let at = usize::try_from((y * self.width + x) * 4).unwrap_or(usize::MAX);
        if let Some(pixel) = self.pixels.get_mut(at..at.saturating_add(4)) {
            pixel.copy_from_slice(&color);
        }
    }
}

/// "7", "42", or "99+" past 99.
#[must_use]
pub fn badge_text(count: u32) -> String {
    if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    }
}

// ANCHOR: render_badge
/// `base` with a filled circle 60% of its size at the bottom right and
/// `count` in it; `base` unchanged for 0.
#[must_use]
pub fn render_badge(base: &RgbaImage, count: u32) -> RgbaImage {
    let mut icon = base.clone();
    if count == 0 {
        return icon;
    }
    let size = (base.width.min(base.height) * 3).div_ceil(5);
    let (left, top) = (base.width - size, base.height - size);
    fill_circle(&mut icon, left, top, size);
    draw_text(&mut icon, &badge_text(count), (left, top), size);
    icon
}
// ANCHOR_END: render_badge

fn fill_circle(icon: &mut RgbaImage, left: u32, top: u32, size: u32) {
    // Twice the coordinates, so the centre of an even-sized circle is exact.
    let (centre, radius) = (i64::from(size), i64::from(size));
    for dy in 0..size {
        for dx in 0..size {
            let (x, y) = (
                i64::from(dx) * 2 + 1 - centre,
                i64::from(dy) * 2 + 1 - centre,
            );
            if x * x + y * y <= radius * radius {
                icon.put(left + dx, top + dy, BADGE);
            }
        }
    }
}

/// Glyphs one column apart, scaled by the largest whole factor that fits
/// 80% of the circle's width and half its height, and centred in it.
fn draw_text(icon: &mut RgbaImage, text: &str, (left, top): (u32, u32), size: u32) {
    let glyphs: Vec<[u8; 7]> = text.chars().filter_map(glyph).copied().collect();
    let count = u32::try_from(glyphs.len()).unwrap_or(0);
    let columns = count * (GLYPH_WIDTH + 1) - 1;
    let scale = (size * 4 / 5 / columns).min(size / 2 / GLYPH_HEIGHT).max(1);
    let x0 = left + size.saturating_sub(columns * scale) / 2;
    let y0 = top + size.saturating_sub(GLYPH_HEIGHT * scale) / 2;
    for (index, rows) in (0u32..).zip(glyphs) {
        let gx = x0 + index * (GLYPH_WIDTH + 1) * scale;
        for (row, col) in (0..GLYPH_HEIGHT).flat_map(|r| (0..GLYPH_WIDTH).map(move |c| (r, c))) {
            if lit(rows, col, row) {
                fill_square(icon, (gx + col * scale, y0 + row * scale), scale);
            }
        }
    }
}

fn fill_square(icon: &mut RgbaImage, (x, y): (u32, u32), side: u32) {
    for dy in 0..side {
        for dx in 0..side {
            icon.put(x + dx, y + dy, FIGURES);
        }
    }
}

#[cfg(test)]
#[path = "badge_tests.rs"]
mod tests;
