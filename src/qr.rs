//! "Scan QR code": decodes the QR codes in the raw pixels of the selection (`rqrr`, pure Rust, QR only).

use crate::files::Image;

/// Decodes the grayscale image shown at `scale` times its size (nearest neighbour, no copy), optionally with
/// inverted brightness (light code on a dark background). Returns (top, bottom, left, text) per code.
fn find(w: usize, h: usize, gray: &[u8], scale: usize, invert: bool) -> Vec<(i32, i32, i32, String)> {
    let flip = if invert { 0xff } else { 0 };
    let mut prep = rqrr::PreparedImage::prepare_from_greyscale(w * scale, h * scale, |x, y| gray[y / scale * w + x / scale] ^ flip);
    prep.detect_grids()
        .iter()
        .filter_map(|g| {
            let (ys, xs): (Vec<i32>, Vec<i32>) = g.bounds.iter().map(|p| (p.y, p.x)).unzip();
            let (top, bottom, left) = (*ys.iter().min()?, *ys.iter().max()?, *xs.iter().min()?);
            g.decode().ok().map(|(_, text)| (top, bottom, left, text))
        })
        .collect()
}

/// Codes whose heights overlap those of the first code of the row make one row; rows go top to bottom, codes left to right.
fn reading_order(mut found: Vec<(i32, i32, i32, String)>) -> Vec<String> {
    found.sort_by_key(|c| (c.0, c.2));
    let mut rows: Vec<(i32, Vec<(i32, String)>)> = Vec::new();
    for (top, bottom, left, text) in found {
        match rows.last_mut() {
            Some((row_bottom, row)) if top < *row_bottom => row.push((left, text)),
            _ => rows.push((bottom, vec![(left, text)])),
        }
    }
    rows.into_iter().flat_map(|(_, mut row)| {
        row.sort_by_key(|c| c.0);
        row.into_iter().map(|c| c.1)
    }).collect()
}

/// The texts of all QR codes in the image in reading order; empty when there are none.
/// Tries, in this order: as is, doubled in size (small codes of high-DPI screens), then both again with inverted
/// brightness (light codes on dark pages). The doubled image is only tried when it stays small, to bound the time.
pub fn scan(img: &Image) -> Vec<String> {
    let (w, h) = (img.w as usize, img.h as usize);
    let gray: Vec<u8> = img.bgra.chunks_exact(4).map(|p| ((p[2] as u32 * 77 + p[1] as u32 * 150 + p[0] as u32 * 29) >> 8) as u8).collect();
    for invert in [false, true] {
        for scale in [1, 2] {
            if scale == 2 && w * h > MAX_UPSCALED {
                continue;
            }
            let found = find(w, h, &gray, scale, invert);
            if !found.is_empty() {
                return reading_order(found.into_iter().map(|(t, b, l, s)| (t / scale as i32, b / scale as i32, l / scale as i32, s)).collect());
            }
        }
    }
    Vec::new()
}

/// Largest selection (in pixels) that is also tried at double size.
const MAX_UPSCALED: usize = 1_000_000;

/// Only plain web links are opened: `http` or `https` (any case), no spaces or control characters.
pub fn is_web_url(s: &str) -> bool {
    let rest = ["https://", "http://"].iter().find_map(|p| s.get(..p.len()).filter(|h| h.eq_ignore_ascii_case(p)).map(|_| &s[p.len()..]));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/') && !s.chars().any(|c| c.is_control() || c.is_whitespace()))
}

#[cfg(windows)]
pub fn open_url(url: &str) {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL);
    }
}

#[cfg(unix)]
pub fn open_url(url: &str) {
    let _ = std::process::Command::new(if cfg!(target_os="macos") { "/usr/bin/open" } else { "xdg-open" }).arg(url).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
}

/// The balloon text: the copied text cut to about 60 characters.
pub fn short(text: &str) -> String {
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= 60 {
        return one_line;
    }
    format!("{}\u{2026}", one_line.chars().take(59).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::{Color, QrCode};

    /// A white canvas of `w` x `h` with the codes drawn at the given top-left positions, 4 pixels per module.
    fn canvas(w: u32, h: u32, codes: &[(&str, u32, u32)], px: u32) -> Image {
        canvas_on(w, h, codes, px, 255, 0)
    }

    /// Like `canvas` with the given background and module brightness (an inverted code has a dark background).
    fn canvas_on(w: u32, h: u32, codes: &[(&str, u32, u32)], px: u32, bg: u8, fg: u8) -> Image {
        let mut bgra = vec![bg; (w * h * 4) as usize];
        for (text, ox, oy) in codes {
            let qr = QrCode::new(text.as_bytes()).unwrap();
            let n = qr.width() as u32;
            for (i, c) in qr.to_colors().iter().enumerate() {
                if *c == Color::Dark {
                    let (mx, my) = (i as u32 % n, i as u32 / n);
                    for y in 0..px {
                        for x in 0..px {
                            let o = (((oy + my * px + y) * w + ox + mx * px + x) * 4) as usize;
                            bgra[o..o + 3].fill(fg);
                        }
                    }
                }
            }
        }
        Image { w, h, bgra }
    }

    #[test]
    fn finds_one_code() {
        assert_eq!(scan(&canvas(200, 200, &[("https://example.com", 40, 40)], 4)), vec!["https://example.com"]);
    }

    #[test]
    fn nothing_found_is_empty() {
        assert!(scan(&canvas(120, 120, &[], 4)).is_empty());
    }

    #[test]
    fn several_codes_come_in_reading_order() {
        let img = canvas(520, 300, &[("right", 300, 30), ("below", 30, 170), ("left", 30, 30)], 3);
        assert_eq!(scan(&img), vec!["left", "right", "below"]);
    }

    #[test]
    fn codes_a_few_pixels_apart_are_one_row() {
        // the right code is 2 px higher than the left one, and a third one is a row below
        let img = canvas(520, 300, &[("left", 30, 32), ("right", 300, 30), ("below", 30, 170)], 3);
        assert_eq!(scan(&img), vec!["left", "right", "below"]);
    }

    #[test]
    fn light_code_on_dark_background() {
        assert_eq!(scan(&canvas_on(200, 200, &[("dark page", 40, 40)], 4, 20, 235)), vec!["dark page"]);
    }

    /// `cargo test --release timing -- --ignored --nocapture`: the worst case, a 4K screen with no code at all.
    #[test]
    #[ignore]
    fn timing_4k_without_codes() {
        let img = Image { w: 3840, h: 2160, bgra: (0..3840 * 2160 * 4).map(|i| ((i / 4 * 7 + i % 4) % 251) as u8).collect() };
        let t = std::time::Instant::now();
        assert!(scan(&img).is_empty());
        println!("4K no codes: {:?}", t.elapsed());
    }

    #[test]
    fn small_codes_are_found_after_upscaling() {
        assert_eq!(scan(&canvas(80, 80, &[("hi", 20, 20)], 1)), vec!["hi"]);
    }

    #[test]
    fn only_web_links_are_opened() {
        assert!(is_web_url("https://a.b/c") && is_web_url("http://a.b") && is_web_url("HTTPS://EXAMPLE.COM") && is_web_url("Http://a.b"));
        for bad in ["javascript:alert(1)", "file:///C:/x", "ms-settings:", "https://a.b/c d", "https://", "https:///x", "WIFI:S:x;;", "https://a.b/\u{7}"] {
            assert!(!is_web_url(bad), "{bad}");
        }
    }

    #[test]
    fn balloon_text_is_short() {
        assert_eq!(short("a\nb"), "a b");
        assert_eq!(short(&"x".repeat(100)).chars().count(), 60);
    }
}
