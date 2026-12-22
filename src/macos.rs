//! Native Mac capture uses a private temporary directory and the display under the pointer.
use crate::capture::{load_png_shot, Shot};
use core_graphics::{
    display::CGDisplay,
    event::CGEvent,
    event_source::{CGEventSource, CGEventSourceStateID},
};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn grab() -> Result<Shot, String> {
    // Ask only on an explicit capture request, never on launch.
    if !unsafe { CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() } {
        return Err("Screen recording permission required".into());
    }
    let pointer = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
        .ok()
        .and_then(|src| CGEvent::new(src).ok())
        .map(|e| e.location());
    let mut bounds = CGDisplay::main().bounds();
    if let Some(p) = pointer {
        for id in CGDisplay::active_displays().unwrap_or_default() {
            let r = CGDisplay::new(id).bounds();
            if p.x >= r.origin.x
                && p.x < r.origin.x + r.size.width
                && p.y >= r.origin.y
                && p.y < r.origin.y + r.size.height
            {
                bounds = r;
                break;
            }
        }
    }
    let r = bounds;
    let region = format!(
        "-R{},{},{},{}",
        r.origin.x as i32, r.origin.y as i32, r.size.width as i32, r.size.height as i32
    );
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let png = temp.path().join("screen.png");
    let status = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-t", "png", &region])
        .arg(&png)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("screencapture failed".into());
    }
    let shot = load_png_shot(&png)?;
    let frame = [r.origin.x, r.origin.y, r.size.width, r.size.height];
    FRAME.set(Some(frame));
    Ok(shot)
}
thread_local! {static FRAME:std::cell::Cell<Option<[f64;4]>>=const{std::cell::Cell::new(None)};}
pub fn overlay_frame() -> Option<[f64; 4]> {
    FRAME.take()
}

pub fn has_access() -> bool {
    unsafe { CGPreflightScreenCaptureAccess() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_key_label_and_mapping() {
        let key = crate::hotkey::Hotkey::default();
        assert_eq!(crate::hotkey::label(&key.format()), "Control+Option+X");
        assert!(crate::resident::to_global(&key).is_some());
    }

    #[test]
    fn retina_handoff_and_png_crop() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("example.png");
        image::RgbaImage::from_pixel(800, 600, image::Rgba([1, 2, 3, 255]))
            .save(&path)
            .unwrap();
        let shot = load_png_shot(&path).unwrap();
        let raw = crate::capture::encode_shot(&shot);
        let shot = crate::capture::decode_shot(&raw).unwrap();
        let view = crate::overlay::View::fit(400., 300., 800., 600., 2.);
        let from = view.to_image(eframe::egui::pos2(10., 20.));
        let to = view.to_image(eframe::egui::pos2(110., 70.));
        let area = crate::geom::rect(from.x, from.y, to.x, to.y);
        let image = crate::raster::render_output(&shot.bgra, shot.w(), &area, &[], None).unwrap();
        let bytes = crate::files::encode_png(&image, true).unwrap();
        let out = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(out.dimensions(), (200, 100));
        assert_eq!(out.get_pixel(0, 0).0, [1, 2, 3, 255]);
    }
}

pub fn request_access() {
    if !unsafe { CGRequestScreenCaptureAccess() } {
        crate::sys::open_url(
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture",
        );
    }
}

use crate::{
    files::{encode_png, Image},
    i18n::Lang,
    strings,
};
use std::ffi::{c_char, CStr, CString};
extern "C" {
    fn snap_read(data: *const u8, len: usize, language: *const c_char) -> *mut c_char;
    fn snap_pin(
        data: *const u8,
        len: usize,
        frame: *const f64,
        save: *const c_char,
        close: *const c_char,
    );
    fn snap_pending(len: *mut usize) -> *const u8;
    fn snap_pop();
}

pub fn recognize(img: &Image, lang: Lang) -> Result<String, String> {
    let bytes = encode_png(img, true)?;
    let locale = match lang {
        Lang::Ru => b"ru-RU\0",
        Lang::Uk => b"uk-UA\0",
        Lang::En => b"en-US\0",
    };
    unsafe {
        let ptr = snap_read(bytes.as_ptr(), bytes.len(), locale.as_ptr().cast());
        if ptr.is_null() {
            return Err("Vision".into());
        }
        let result = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        libc::free(ptr.cast());
        Ok(result)
    }
}

pub fn pin(img: &Image, frame: [f64; 4], t: &strings::S) -> Result<(), String> {
    let bytes = encode_png(img, true)?;
    let save = CString::new(t.pin_save).unwrap();
    let close = CString::new(t.pin_close).unwrap();
    unsafe {
        snap_pin(
            bytes.as_ptr(),
            bytes.len(),
            frame.as_ptr(),
            save.as_ptr(),
            close.as_ptr(),
        )
    }
    Ok(())
}

// Called only from the main AppKit event loop.
pub fn pending_save() -> Option<Image> {
    let mut len = 0;
    let decoded = unsafe {
        let ptr = snap_pending(&mut len);
        if ptr.is_null() {
            return None;
        }
        let result = image::load_from_memory(std::slice::from_raw_parts(ptr, len));
        snap_pop();
        result.ok()?
    };
    let mut pixels = decoded.into_rgba8();
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2)
    }
    Some(Image {
        w: pixels.width(),
        h: pixels.height(),
        bgra: pixels.into_raw(),
    })
}
