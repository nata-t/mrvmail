use super::*;

/// A 32×32 icon of one grey, so the hashes depend only on the badge.
fn base() -> RgbaImage {
    RgbaImage {
        width: 32,
        height: 32,
        pixels: [0x80, 0x80, 0x80, 0xFF].repeat(32 * 32),
    }
}

fn hash(image: &RgbaImage) -> String {
    blake3::hash(&image.pixels).to_hex().to_string()
}

fn pixel(image: &RgbaImage, x: u32, y: u32) -> [u8; 4] {
    let at = usize::try_from((y * image.width + x) * 4).unwrap();
    image.pixels[at..at + 4].try_into().unwrap()
}

#[test]
fn badge_text_caps_at_99_plus() {
    assert_eq!(badge_text(7), "7");
    assert_eq!(badge_text(99), "99");
    assert_eq!(badge_text(150), "99+");
}

#[test]
fn zero_leaves_the_icon_alone() {
    assert_eq!(render_badge(&base(), 0), base());
}

#[test]
fn the_badge_fills_the_bottom_right_sixty_percent() {
    let icon = render_badge(&base(), 7);
    // 60% of 32 is 19.2, rounded up: the circle spans x and y 12..32.
    assert_eq!(pixel(&icon, 0, 0), [0x80, 0x80, 0x80, 0xFF]);
    assert_eq!(pixel(&icon, 13, 22), BADGE);
    assert_eq!(pixel(&icon, 12, 12), [0x80, 0x80, 0x80, 0xFF]);
    assert!(icon.pixels.chunks(4).any(|p| p == FIGURES));
}

#[test]
fn badge_pixels_match_their_hashes() {
    let hashes: Vec<String> = [0, 7, 42, 150]
        .into_iter()
        .map(|count| hash(&render_badge(&base(), count)))
        .collect();
    let expected = [
        "f38b7d13cca6505eb2c89f6065b48afb443fe5817571a945d22d86e3aebc0dec",
        "c86888334cf4af1c93abc3934b5296494d24888be42d1a3e1fa9b0a6f0645ce9",
        "8fd2c67a3130525e196fed435b9b328577a326d50c46d09df66bff826378b02a",
        "c699ef7790c07812199cd12fb78079efbce655408bf92fef5c6b7e0ed6c2ae7f",
    ];
    assert_eq!(hashes, expected);
}
