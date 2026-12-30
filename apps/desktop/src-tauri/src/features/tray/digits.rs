//! A 5×7 bitmap font for the badge: the ten digits and "+". Each row is
//! five bits, the leftmost column in bit 4.

/// Columns and rows of one glyph.
pub const GLYPH_WIDTH: u32 = 5;
pub const GLYPH_HEIGHT: u32 = 7;

const DIGITS: [[u8; 7]; 10] = [
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
    [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
    [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
    [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
    [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
];

const PLUS: [u8; 7] = [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00];

/// The rows of `c`, or `None` for a character the font lacks.
#[must_use]
pub fn glyph(c: char) -> Option<&'static [u8; 7]> {
    match c {
        '+' => Some(&PLUS),
        _ => c
            .to_digit(10)
            .and_then(|d| DIGITS.get(usize::try_from(d).ok()?)),
    }
}

/// Whether the pixel at `col`, `row` of `rows` is set.
#[must_use]
pub fn lit(rows: [u8; 7], col: u32, row: u32) -> bool {
    let Some(bits) = usize::try_from(row).ok().and_then(|r| rows.get(r)) else {
        return false;
    };
    col < GLYPH_WIDTH && bits & (1 << (GLYPH_WIDTH - 1 - col)) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_badge_character_has_a_glyph() {
        for c in "0123456789+".chars() {
            assert!(glyph(c).is_some(), "{c}");
        }
        assert!(glyph('x').is_none());
    }

    #[test]
    fn one_is_a_centred_stem() {
        let one = *glyph('1').unwrap();
        assert!((0..7).all(|row| lit(one, 2, row)));
        assert!(!lit(one, 0, 3) && !lit(one, 5, 0));
    }
}
