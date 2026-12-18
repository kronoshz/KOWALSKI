//! Maintainer-requested visible identity. Upstream notices stay unchanged.

pub const WINDOW_TITLE: &str = "KOWALSKI";

/// The product name shown to the player (overlay headers, message boxes).
pub const PRODUCT_NAME: &str = "KOWALSKI";

pub fn window_title_wide() -> &'static [u16] {
    static WORDS: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| WINDOW_TITLE.encode_utf16().chain([0]).collect())
}

pub const ICON_SIZE: usize = 32;

/// The KOWALSKI monogram: a navy K, drawn from geometric pixel blocks, on the
/// beak-orange gradient of the overlay's own mark. No title/company artwork
/// or external bitmap is embedded.
pub const fn icon_bgra() -> [u8; ICON_SIZE * ICON_SIZE * 4] {
    let mut pixels = [0; ICON_SIZE * ICON_SIZE * 4];
    // The K, five columns by seven rows, each cell 3x3 pixels.
    let k = [
        0b10001u8, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
    ];
    let mut y = 0;
    while y < ICON_SIZE {
        let mut x = 0;
        while x < ICON_SIZE {
            let at = (y * ICON_SIZE + x) * 4;
            // Blue, green, red, alpha: orange, a little deeper towards the bottom.
            pixels[at] = (56 - y) as u8;
            pixels[at + 1] = (176 - y * 2) as u8;
            pixels[at + 2] = 255;
            pixels[at + 3] = 255;
            let in_k = y >= 5
                && y < 26
                && x >= 8
                && x < 23
                && k[(y - 5) / 3] & (1 << (4 - (x - 8) / 3)) != 0;
            if in_k {
                pixels[at] = 24;
                pixels[at + 1] = 14;
                pixels[at + 2] = 8;
            }
            x += 1;
        }
        y += 1;
    }
    pixels
}

/// A single 32-bit ICO image. Rows in its DIB run from bottom to top.
pub fn icon_file() -> Vec<u8> {
    let pixels = icon_bgra();
    let image_bytes = 40 + pixels.len() + ICON_SIZE * ICON_SIZE / 8;
    let mut out = vec![0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
    out.extend_from_slice(&(image_bytes as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(ICON_SIZE as i32).to_le_bytes());
    out.extend_from_slice(&(ICON_SIZE as i32 * 2).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for row in pixels.chunks_exact(ICON_SIZE * 4).rev() {
        out.extend_from_slice(row);
    }
    out.resize(22 + image_bytes, 0);
    out
}
