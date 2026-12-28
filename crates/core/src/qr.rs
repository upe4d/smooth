//! Локальный QR-код ссылки. Декодер используется только для самопроверки в тестах.
use qrcodegen::{QrCode, QrCodeEcc};

/// Beyond this many squares a side a phone has trouble with a code as small as it is shown.
const MOST: i32 = 77;
/// The part of a picture a code has to take. A page with one in the corner is a screenshot of the page.
#[cfg(test)]
const PART: f32 = 0.1;

/// Light and dark squares row by row, `true` is dark, and how many are in a row. The light edge a code needs is part of it.
pub fn code(text: &str) -> Option<(usize, Vec<bool>)> {
    let q = QrCode::encode_text(text, QrCodeEcc::Low).ok().filter(|q| q.size() <= MOST)?;
    let side = -4..q.size() + 4;
    Some((side.len(), side.clone().flat_map(|y| side.clone().map(move |x| (x, y))).map(|(x, y)| q.get_module(x, y)).collect()))
}

/// The text of the code in a picture, if the picture is about the code. `light` tells how bright a pixel is.
#[cfg(test)]
fn read(w: usize, h: usize, light: impl Fn(usize, usize) -> u8) -> Option<String> {
    // The picture can be anything, and whoever asks goes on with other things.
    let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut p = rqrr::PreparedImage::prepare_from_greyscale(w, h, light);
        p.detect_grids().into_iter().find_map(|g| {
            let b = g.bounds;
            // Twice the area of a four-sided shape is the product of its diagonals.
            let area = ((b[2].x - b[0].x) as f32 * (b[3].y - b[1].y) as f32 - (b[2].y - b[0].y) as f32 * (b[3].x - b[1].x) as f32).abs() / 2.0;
            if area < PART * (w * h) as f32 {
                return None;
            }
            g.decode().ok().map(|d| d.1)
        })
    }));
    // The key of a second factor is nothing to be shown and kept.
    found.ok().flatten().filter(|t| !t.trim().is_empty() && !t.to_lowercase().starts_with("otpauth"))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A code in the middle of a white picture, `k` pixels for each square.
    fn picture(text: &str, k: usize, edge: usize) -> (usize, Vec<u8>) {
        let (n, dark) = code(text).unwrap();
        let w = n * k + 2 * edge;
        let at = |v: usize| v.checked_sub(edge).map(|v| v / k).filter(|v| *v < n);
        let light = |x, y| at(x).zip(at(y)).is_none_or(|(x, y)| !dark[y * n + x]);
        (w, (0..w * w).map(|i| if light(i % w, i / w) { 250 } else { 20 }).collect())
    }
    fn back(p: (usize, Vec<u8>)) -> Option<String> {
        read(p.0, p.0, |x, y| p.1[y * p.0 + x])
    }
    #[test]
    fn there_and_back() {
        for t in ["https://github.com/fursonek/smooth", "https://example.com/поиск?q=ż", &format!("https://example.com/{}", "x".repeat(250))] {
            assert_eq!(back(picture(t, 4, 0)).as_deref(), Some(t));
        }
    }
    #[test]
    fn only_when_the_picture_is_about_it() {
        assert_eq!(back(picture("https://example.com", 4, 40)).as_deref(), Some("https://example.com"));
        assert_eq!(back(picture("https://example.com", 4, 400)), None);
        assert_eq!(back(picture("otpauth://totp/a?secret=b", 4, 0)), None);
        assert_eq!(read(64, 64, |x, y| (x * y) as u8), None);
        assert_eq!(read(0, 0, |_, _| 0), None);
    }
    #[test]
    fn too_long_for_a_small_code() {
        assert!(code(&"x".repeat(1000)).is_none() && code(&"x".repeat(5000)).is_none());
    }
}
