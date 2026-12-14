//! Pinned captures (Windows): the selection stays on screen in a small borderless always-on-top window
//! at the place it was taken from. Nothing is written to disk until Save is pressed. The window never
//! takes the keyboard focus, so typing goes on in the window underneath; it is dragged with the mouse,
//! and two buttons appear on hover: Save and Unpin.

use crate::capture;
use crate::files::Image;
use crate::geom::*;
use crate::i18n::Lang;
use crate::render::*;
use crate::strings;
use crate::toolicons::{self, Glyph};
use std::cell::RefCell;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{InvalidateRect, ValidateRect};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("SnapperPin");
/// Lives in `Win32_UI_Controls`, which the crate does not otherwise need.
const WM_MOUSELEAVE: u32 = 0x02A3;
const ACCENT: u32 = 0x35a7ff;
const BAR_BG: u32 = 0x19191b;
const BAR_LINE: u32 = 0x3a3a3d;
const BTN_HOVER: u32 = 0x303033;
const ICON: u32 = 0xededed;
const DEEP: u32 = 0x0f0f10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PinBtn {
    Save,
    Close,
}

struct Pin {
    hwnd: HWND,
    img: Image,
    /// Window size (the image plus the border; at least big enough for the buttons).
    w: i32,
    h: i32,
    scale: f32,
    lang: Lang,
    hover: bool,
    hot: Option<PinBtn>,
    rt: Option<ID2D1HwndRenderTarget>,
    bmp: Option<ID2D1Bitmap>,
    pen: Option<Pen>,
}

thread_local! {
    static PINS: RefCell<Vec<Pin>> = const { RefCell::new(Vec::new()) };
    static GFX: RefCell<Option<Gfx>> = const { RefCell::new(None) };
}

/// Border around the image, in physical pixels; the image itself stays exactly where it was captured.
const BORDER: i32 = 1;

struct Metrics {
    btn: i32,
    gap: i32,
}

fn metrics(s: f32) -> Metrics {
    Metrics { btn: (26.0 * s).round() as i32, gap: (6.0 * s).round() as i32 }
}

/// The two hover buttons, right to left from the top-right corner: Close, then Save.
fn buttons(w: i32, s: f32) -> [(PinBtn, Rect); 2] {
    let m = metrics(s);
    let close = rect(w - m.gap - m.btn, m.gap, w - m.gap, m.gap + m.btn);
    let save = close.offset(-(m.btn + m.gap / 2), 0);
    [(PinBtn::Save, save), (PinBtn::Close, close)]
}

/// Window size for an image of `iw`×`ih` at scale `s`: the image plus the border, never smaller than the buttons.
fn window_size(iw: i32, ih: i32, s: f32) -> (i32, i32) {
    let m = metrics(s);
    let min_w = 2 * m.btn + 3 * m.gap;
    let min_h = m.btn + 2 * m.gap;
    ((iw + 2 * BORDER).max(min_w), (ih + 2 * BORDER).max(min_h))
}

fn register_class() {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DROPSHADOW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    }
}

/// Pins `img`, which was captured at `at` (virtual-desktop pixels), to the screen at the same place.
pub fn open(img: Image, at: Rect, lang: Lang) {
    if img.w == 0 || img.h == 0 {
        return;
    }
    register_class();
    let monitors = capture::monitors();
    let c = at.center();
    let scale = monitors.iter().find(|m| m.rect.contains(c)).or(monitors.first()).map(|m| m.scale()).unwrap_or(1.0);
    let (w, h) = window_size(img.w as i32, img.h as i32, scale);
    let hwnd = unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS,
            w!("Snapper"),
            WS_POPUP,
            at.l - BORDER,
            at.t - BORDER,
            w,
            h,
            None,
            None,
            Some(hinst.into()),
            None,
        )
    };
    let Ok(hwnd) = hwnd else {
        crate::sys::log("pin: CreateWindowEx failed");
        return;
    };
    PINS.with(|p| p.borrow_mut().push(Pin { hwnd, img, w, h, scale, lang, hover: false, hot: None, rt: None, bmp: None, pen: None }));
    unsafe {
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

fn with_gfx<R>(f: impl FnOnce(&Gfx) -> R) -> Option<R> {
    GFX.with(|g| {
        let mut g = g.borrow_mut();
        if g.is_none() {
            *g = Gfx::new().ok();
        }
        g.as_ref().map(f)
    })
}

fn paint(p: &mut Pin) {
    with_gfx(|gfx| unsafe {
        if p.rt.is_none() {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let hp = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd: p.hwnd,
                pixelSize: D2D_SIZE_U { width: p.w as u32, height: p.h as u32 },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let Ok(rt) = gfx.d2d.CreateHwndRenderTarget(&props, &hp) else { return };
            let base: ID2D1RenderTarget = rt.clone().into();
            let bmp = base.CreateBitmap(
                D2D_SIZE_U { width: p.img.w, height: p.img.h },
                Some(p.img.bgra.as_ptr() as *const _),
                p.img.w * 4,
                &bitmap_props(),
            );
            let (Ok(bmp), Ok(pen)) = (bmp, Pen::new(gfx, &base)) else { return };
            p.rt = Some(rt);
            p.bmp = Some(bmp);
            p.pen = Some(pen);
        }
        let (Some(hrt), Some(bmp), Some(pen)) = (&p.rt, &p.bmp, &p.pen) else { return };
        let rt: &ID2D1RenderTarget = hrt;
        let b = &pen.brush;
        let s = p.scale;
        rt.BeginDraw();
        rt.Clear(Some(&colorf(DEEP, 1.0)));
        let img = rect(BORDER, BORDER, BORDER + p.img.w as i32, BORDER + p.img.h as i32);
        rt.DrawBitmap(bmp, Some(&rect_f(&img)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
        b.SetColor(&colorf(ACCENT, if p.hover { 1.0 } else { 0.8 }));
        rt.DrawRectangle(&rf(0.5, 0.5, p.w as f32 - 0.5, p.h as f32 - 0.5), b, 1.0, None);
        if p.hover {
            for (btn, r) in buttons(p.w, s) {
                let rr = D2D1_ROUNDED_RECT { rect: rect_f(&r), radiusX: 7.0 * s, radiusY: 7.0 * s };
                b.SetColor(&colorf(if p.hot == Some(btn) { BTN_HOVER } else { BAR_BG }, 0.94));
                rt.FillRoundedRectangle(&rr, b);
                b.SetColor(&colorf(BAR_LINE, 1.0));
                rt.DrawRoundedRectangle(&rr, b, 1.0, None);
                draw_glyph(gfx, rt, pen, if btn == PinBtn::Save { Glyph::Download } else { Glyph::X }, &r, s);
            }
            if let Some(hot) = p.hot {
                draw_tip(gfx, rt, pen, p, hot);
            }
        }
        if rt.EndDraw(None, None).is_err() {
            // device lost: build the target again on the next paint
            p.rt = None;
            p.bmp = None;
            p.pen = None;
        }
    });
}

/// A Lucide glyph, 16 px at 100 %, centred in `r`.
unsafe fn draw_glyph(gfx: &Gfx, rt: &ID2D1RenderTarget, pen: &Pen, glyph: Glyph, r: &Rect, s: f32) {
    let b = &pen.brush;
    let size = 16.0 * s;
    let k = size / toolicons::GRID;
    let (ox, oy) = (r.center().x as f32 - size / 2.0, r.center().y as f32 - size / 2.0);
    b.SetColor(&colorf(ICON, 1.0));
    for (pts, closed) in toolicons::polylines(glyph) {
        let Some(first) = pts.first() else { continue };
        let Ok(g) = gfx.d2d.CreatePathGeometry() else { continue };
        let Ok(sink) = g.Open() else { continue };
        sink.BeginFigure(v2(ox + first.0 * k, oy + first.1 * k), D2D1_FIGURE_BEGIN_HOLLOW);
        for q in &pts[1..] {
            sink.AddLine(v2(ox + q.0 * k, oy + q.1 * k));
        }
        sink.EndFigure(if *closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        let _ = sink.Close();
        rt.DrawGeometry(&g, b, toolicons::STROKE * k, &pen.round);
    }
}

/// The hovered button's name, under the buttons, kept inside the window.
unsafe fn draw_tip(gfx: &Gfx, rt: &ID2D1RenderTarget, pen: &Pen, p: &Pin, hot: PinBtn) {
    let t = strings::tr(p.lang);
    let text = if hot == PinBtn::Save { t.pin_save } else { t.pin_close };
    let s = p.scale;
    let fs = 12.0 * s;
    let (tw, th) = gfx.measure(text, fs, false);
    let (px, py) = (8.0 * s, 4.0 * s);
    let br = buttons(p.w, s)[1].1;
    let (w, h) = (tw + 2.0 * px, th + 2.0 * py);
    let r = br.r as f32;
    let top = br.b as f32 + 4.0 * s;
    if top + h > p.h as f32 || w > p.w as f32 {
        return;
    }
    let box_ = rf(r - w, top, r, top + h);
    let b = &pen.brush;
    b.SetColor(&colorf(DEEP, 0.94));
    rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: box_, radiusX: 6.0 * s, radiusY: 6.0 * s }, b);
    if let Some(layout) = gfx.layout(text, fs, false) {
        b.SetColor(&colorf(ICON, 1.0));
        rt.DrawTextLayout(v2(box_.left + px, box_.top + py), &layout, b, D2D1_DRAW_TEXT_OPTIONS_NONE);
    }
}

fn hit(p: &Pin, x: i32, y: i32) -> Option<PinBtn> {
    if !p.hover {
        return None;
    }
    buttons(p.w, p.scale).into_iter().find(|(_, r)| r.contains(pt(x, y))).map(|(b, _)| b)
}

fn xy(lp: LPARAM) -> (i32, i32) {
    ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => {
            PINS.with(|ps| {
                if let Ok(mut ps) = ps.try_borrow_mut() {
                    if let Some(p) = ps.iter_mut().find(|p| p.hwnd == hwnd) {
                        paint(p);
                    }
                }
            });
            let _ = ValidateRect(Some(hwnd), None);
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let (x, y) = xy(lp);
            let changed = PINS.with(|ps| {
                let mut ps = ps.borrow_mut();
                let p = ps.iter_mut().find(|p| p.hwnd == hwnd)?;
                let was = (p.hover, p.hot);
                if !p.hover {
                    p.hover = true;
                    let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                    let _ = TrackMouseEvent(&mut tme);
                }
                p.hot = hit(p, x, y);
                Some(was != (p.hover, p.hot))
            });
            if changed == Some(true) {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            PINS.with(|ps| {
                if let Some(p) = ps.borrow_mut().iter_mut().find(|p| p.hwnd == hwnd) {
                    p.hover = false;
                    p.hot = None;
                }
            });
            let _ = InvalidateRect(Some(hwnd), None, false);
            return LRESULT(0);
        }
        WM_SETCURSOR => {
            let on_btn = PINS.with(|ps| ps.borrow().iter().find(|p| p.hwnd == hwnd).and_then(|p| p.hot).is_some());
            if let Ok(c) = LoadCursorW(None, if on_btn { IDC_HAND } else { IDC_SIZEALL }) {
                SetCursor(Some(c));
            }
            return LRESULT(1);
        }
        WM_LBUTTONDOWN => {
            let (x, y) = xy(lp);
            let btn = PINS.with(|ps| ps.borrow().iter().find(|p| p.hwnd == hwnd).and_then(|p| hit(p, x, y)));
            if btn.is_none() {
                // drag the window like a title bar
                let _ = ReleaseCapture();
                SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            let (x, y) = xy(lp);
            let btn = PINS.with(|ps| ps.borrow().iter().find(|p| p.hwnd == hwnd).and_then(|p| hit(p, x, y)));
            match btn {
                Some(PinBtn::Close) => {
                    let _ = DestroyWindow(hwnd);
                }
                Some(PinBtn::Save) => {
                    PINS.with(|ps| {
                        if let Some(p) = ps.borrow().iter().find(|p| p.hwnd == hwnd) {
                            crate::resident::save_image(&p.img);
                        }
                    });
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            PINS.with(|ps| ps.borrow_mut().retain(|p| p.hwnd != hwnd));
            if PINS.with(|ps| ps.borrow().is_empty()) {
                GFX.with(|g| *g.borrow_mut() = None);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_sit_inside_the_window_top_right() {
        for s in [1.0f32, 1.25, 2.0] {
            let (w, h) = window_size(10, 10, s);
            for (_, r) in buttons(w, s) {
                assert!(r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h, "{s}: {r:?} in {w}x{h}");
            }
            let [(_, save), (_, close)] = buttons(w, s);
            assert!(save.r < close.l);
        }
    }

    #[test]
    fn big_image_keeps_its_size_plus_border() {
        assert_eq!(window_size(400, 300, 1.5), (402, 302));
    }
}
