//! Lucide icons for the on-screen toolbar (https://lucide.dev, ISC licence, see `assets/fonts/LICENSE-lucide.txt`),
//! `lucide-static` 1.88.0. The toolbar is not drawn by egui (Direct2D on Windows, the painter on Linux), so the
//! font cannot be used: the original SVG elements are kept as they are and converted here to polylines.
//!
//! Shared by `overlay.rs` (Windows) and `overlay_linux.rs`. The module knows nothing about either renderer:
//! a renderer scales the 24-unit grid by its own factor, strokes each polyline with a line width of
//! [`STROKE`] grid units and round caps and joins, as in the originals, and closes the ones flagged closed.

/// Side of the Lucide grid.
pub const GRID: f32 = 24.0;
/// Line width on the grid (the originals use `stroke-width="2"`).
pub const STROKE: f32 = 2.0;

/// A toolbar glyph, named as in Lucide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Move,
    Pen,
    ArrowUpRight,
    Square,
    /// `square` with the inside painted in the stroke colour (the "filled rectangle" tool).
    SquareFilled,
    Type,
    Undo2,
    Copy,
    Download,
    X,
    Play,
    ArrowDownFromLine,
    ScanText,
    ScanQrCode,
    /// `pin`, tilted 45 degrees with the head to the upper right, as in the NIMVORO launcher.
    Pin,
}

impl Glyph {
    pub const ALL: [Glyph; 15] = [
        Glyph::Move,
        Glyph::Pen,
        Glyph::ArrowUpRight,
        Glyph::Square,
        Glyph::SquareFilled,
        Glyph::Type,
        Glyph::Undo2,
        Glyph::Copy,
        Glyph::Download,
        Glyph::X,
        Glyph::Play,
        Glyph::ArrowDownFromLine,
        Glyph::ScanText,
        Glyph::ScanQrCode,
        Glyph::Pin,
    ];

    /// Whether the closed figures are painted inside as well as stroked.
    pub fn filled(self) -> bool {
        self == Glyph::SquareFilled
    }

    /// The elements of `package/icons/<name>.svg`, in file order.
    fn nodes(self) -> &'static [Node] {
        use Node::{Path, Rect};
        match self {
            // move.svg
            Glyph::Move => &[
                Path("M12 2v20"),
                Path("m15 19-3 3-3-3"),
                Path("m19 9 3 3-3 3"),
                Path("M2 12h20"),
                Path("m5 9-3 3 3 3"),
                Path("m9 5 3-3 3 3"),
            ],
            // pen.svg
            Glyph::Pen => &[Path(
                "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z",
            )],
            // arrow-up-right.svg
            Glyph::ArrowUpRight => &[Path("M7 7h10v10"), Path("M7 17 17 7")],
            // square.svg: <rect width="18" height="18" x="3" y="3" rx="2" />
            Glyph::Square | Glyph::SquareFilled => &[Rect { x: 3.0, y: 3.0, w: 18.0, h: 18.0, rx: 2.0, ry: 2.0 }],
            // type.svg
            Glyph::Type => &[
                Path("M12 4v16"),
                Path("M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2"),
                Path("M9 20h6"),
            ],
            // undo-2.svg
            Glyph::Undo2 => &[Path("M9 14 4 9l5-5"), Path("M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11")],
            // copy.svg: <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
            Glyph::Copy => &[
                Rect { x: 8.0, y: 8.0, w: 14.0, h: 14.0, rx: 2.0, ry: 2.0 },
                Path("M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"),
            ],
            // download.svg
            Glyph::Download => &[
                Path("M12 15V3"),
                Path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
                Path("m7 10 5 5 5-5"),
            ],
            // x.svg
            Glyph::X => &[Path("M18 6 6 18"), Path("m6 6 12 12")],
            // play.svg
            Glyph::Play => &[Path(
                "M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z",
            )],
            // arrow-down-from-line.svg
            Glyph::ArrowDownFromLine => &[Path("M19 3H5"), Path("M12 21V7"), Path("m6 15 6 6 6-6")],
            // scan-text.svg
            Glyph::ScanText => &[
                Path("M3 7V5a2 2 0 0 1 2-2h2"),
                Path("M17 3h2a2 2 0 0 1 2 2v2"),
                Path("M21 17v2a2 2 0 0 1-2 2h-2"),
                Path("M7 21H5a2 2 0 0 1-2-2v-2"),
                Path("M7 8h8"),
                Path("M7 12h10"),
                Path("M7 16h6"),
            ],
            // scan-qr-code.svg: <rect width="5" height="5" x="7" y="7" rx="1" />
            Glyph::ScanQrCode => &[
                Path("M17 12v4a1 1 0 0 1-1 1h-4"),
                Path("M17 3h2a2 2 0 0 1 2 2v2"),
                Path("M17 8V7"),
                Path("M21 17v2a2 2 0 0 1-2 2h-2"),
                Path("M3 7V5a2 2 0 0 1 2-2h2"),
                Path("M7 17h.01"),
                Path("M7 21H5a2 2 0 0 1-2-2v-2"),
                Rect { x: 7.0, y: 7.0, w: 5.0, h: 5.0, rx: 1.0, ry: 1.0 },
            ],
            // pin.svg
            Glyph::Pin => &[
                Path("M12 17v5"),
                Path("M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"),
            ],
        }
    }
}

enum Node {
    Path(&'static str),
    Rect { x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32 },
}

/// One subpath of an icon: points on the 24 grid and whether the figure is closed.
pub type Poly = (Vec<(f32, f32)>, bool);

/// The polylines of a glyph (converted once).
pub fn polylines(g: Glyph) -> &'static [Poly] {
    use std::sync::OnceLock;
    static CACHE: OnceLock<Vec<Vec<Poly>>> = OnceLock::new();
    let all = CACHE.get_or_init(|| Glyph::ALL.iter().map(|g| build(*g)).collect());
    let i = Glyph::ALL.iter().position(|x| *x == g).unwrap_or(0);
    &all[i]
}

fn build(g: Glyph) -> Vec<Poly> {
    let mut out = Vec::new();
    for n in g.nodes() {
        match n {
            Node::Path(d) => out.extend(flatten(d)),
            Node::Rect { x, y, w, h, rx, ry } => out.extend(flatten(&rect_path(*x, *y, *w, *h, *rx, *ry))),
        }
    }
    if g == Glyph::Pin {
        // The launcher's `rotate(45) scale(0.88)` around the centre, so the tilted pin stays inside the box.
        let (c, k) = (std::f32::consts::FRAC_1_SQRT_2, 0.88);
        for (pts, _) in out.iter_mut() {
            for p in pts.iter_mut() {
                let (x, y) = (p.0 - 12.0, p.1 - 12.0);
                *p = (12.0 + k * (x * c - y * c), 12.0 + k * (x * c + y * c));
            }
        }
    }
    out
}

/// `<rect>` as path data, the way SVG defines it (rounded corners are elliptical arcs).
fn rect_path(x: f32, y: f32, w: f32, h: f32, rx: f32, ry: f32) -> String {
    let (rx, ry) = (rx.min(w / 2.0), ry.min(h / 2.0));
    if rx <= 0.0 || ry <= 0.0 {
        return format!("M{x} {y}h{w}v{h}h{}z", -w);
    }
    format!(
        "M{} {y}h{}a{rx} {ry} 0 0 1 {rx} {ry}v{}a{rx} {ry} 0 0 1 {} {ry}h{}a{rx} {ry} 0 0 1 {} {}v{}a{rx} {ry} 0 0 1 {rx} {}z",
        x + rx,
        w - 2.0 * rx,
        h - 2.0 * ry,
        -rx,
        -(w - 2.0 * rx),
        -rx,
        -ry,
        -(h - 2.0 * ry),
        -ry,
    )
}

struct Lexer<'a> {
    b: &'a [u8],
    i: usize,
}

impl Lexer<'_> {
    fn skip(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b',' | b'\n' | b'\t' | b'\r') {
            self.i += 1;
        }
    }
    fn more(&mut self) -> bool {
        self.skip();
        self.i < self.b.len() && !self.b[self.i].is_ascii_alphabetic()
    }
    /// A number; `.5.5` is two numbers and `1-2` is two numbers, as in SVG path data.
    fn num(&mut self) -> f32 {
        self.skip();
        let st = self.i;
        if self.i < self.b.len() && (self.b[self.i] == b'-' || self.b[self.i] == b'+') {
            self.i += 1;
        }
        let mut dot = false;
        while self.i < self.b.len() {
            let ch = self.b[self.i];
            if ch.is_ascii_digit() {
                self.i += 1;
            } else if ch == b'.' && !dot {
                dot = true;
                self.i += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.b[st..self.i]).ok().and_then(|s| s.parse().ok()).unwrap_or(0.0)
    }
    /// Arc flags are single characters and may touch the next number (`0 013.008`).
    fn flag(&mut self) -> bool {
        self.skip();
        let v = self.b.get(self.i) == Some(&b'1');
        self.i += 1;
        v
    }
}

/// SVG path data to polylines (curves are flattened), with a flag for closed subpaths.
pub fn flatten(d: &str) -> Vec<Poly> {
    let mut lx = Lexer { b: d.as_bytes(), i: 0 };
    let mut out: Vec<Poly> = Vec::new();
    let mut cur: Vec<(f32, f32)> = Vec::new();
    let (mut p, mut start) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
    let mut last_ctrl: Option<(f32, f32)> = None;
    let mut cmd = b'M';
    loop {
        lx.skip();
        if lx.i >= lx.b.len() {
            break;
        }
        if lx.b[lx.i].is_ascii_alphabetic() {
            cmd = lx.b[lx.i];
            lx.i += 1;
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { p } else { (0.0, 0.0) };
        let mut new_ctrl = None;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                if cur.len() > 1 {
                    out.push((std::mem::take(&mut cur), false));
                }
                cur.clear();
                let (x, y) = (lx.num(), lx.num());
                p = (base.0 + x, base.1 + y);
                start = p;
                cur.push(p);
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let (x, y) = (lx.num(), lx.num());
                p = (base.0 + x, base.1 + y);
                cur.push(p);
            }
            b'H' => {
                let x = lx.num();
                p = (base.0 + x, p.1);
                cur.push(p);
            }
            b'V' => {
                let y = lx.num();
                p = (p.0, base.1 + y);
                cur.push(p);
            }
            b'C' | b'S' => {
                let c1 = if cmd.to_ascii_uppercase() == b'C' {
                    let (x, y) = (lx.num(), lx.num());
                    (base.0 + x, base.1 + y)
                } else {
                    last_ctrl.map_or(p, |c| (2.0 * p.0 - c.0, 2.0 * p.1 - c.1))
                };
                let (x2, y2, x, y) = (lx.num(), lx.num(), lx.num(), lx.num());
                let c2 = (base.0 + x2, base.1 + y2);
                let e = (base.0 + x, base.1 + y);
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let u = 1.0 - t;
                    let q = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                    cur.push((q(p.0, c1.0, c2.0, e.0), q(p.1, c1.1, c2.1, e.1)));
                }
                new_ctrl = Some(c2);
                p = e;
            }
            b'A' => {
                let (rx, ry, rot) = (lx.num(), lx.num(), lx.num());
                let (large, sweep) = (lx.flag(), lx.flag());
                let (x, y) = (lx.num(), lx.num());
                let e = (base.0 + x, base.1 + y);
                arc(&mut cur, p, rx, ry, rot, large, sweep, e);
                p = e;
            }
            b'Z' => {
                if cur.len() > 1 {
                    // A closed path that ends where it started: drop the duplicate point.
                    let (f, l) = (cur[0], cur[cur.len() - 1]);
                    if ((l.0 - f.0).powi(2) + (l.1 - f.1).powi(2)).sqrt() < 1e-3 {
                        cur.pop();
                    }
                    out.push((std::mem::take(&mut cur), true));
                }
                p = start;
                cur.clear();
                cur.push(p);
            }
            _ => break,
        }
        last_ctrl = new_ctrl;
        // Arguments repeat until the next command letter.
        if cmd.to_ascii_uppercase() == b'Z' {
            continue;
        }
        let _ = lx.more();
    }
    if cur.len() > 1 {
        out.push((cur, false));
    }
    out
}

/// SVG endpoint arc to points (appended to `out`; the start point is already there).
#[allow(clippy::too_many_arguments)]
fn arc(out: &mut Vec<(f32, f32)>, p0: (f32, f32), rx: f32, ry: f32, rot_deg: f32, large: bool, sweep: bool, p1: (f32, f32)) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || p0 == p1 {
        out.push(p1);
        return;
    }
    let phi = rot_deg.to_radians();
    let (cp, sp) = (phi.cos(), phi.sin());
    let dx = (p0.0 - p1.0) / 2.0;
    let dy = (p0.1 - p1.1) / 2.0;
    let x1 = cp * dx + sp * dy;
    let y1 = -sp * dx + cp * dy;
    let lam = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut co = (num / den).max(0.0).sqrt();
    if large == sweep {
        co = -co;
    }
    let cxp = co * rx * y1 / ry;
    let cyp = -co * ry * x1 / rx;
    let cx = cp * cxp - sp * cyp + (p0.0 + p1.0) / 2.0;
    let cy = sp * cxp + cp * cyp + (p0.1 + p1.1) / 2.0;
    let ang = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let th1 = ang(1.0, 0.0, (x1 - cxp) / rx, (y1 - cyp) / ry);
    let mut dth = ang((x1 - cxp) / rx, (y1 - cyp) / ry, (-x1 - cxp) / rx, (-y1 - cyp) / ry);
    if !sweep && dth > 0.0 {
        dth -= std::f32::consts::TAU;
    } else if sweep && dth < 0.0 {
        dth += std::f32::consts::TAU;
    }
    // 16 steps per half turn (11.25 degrees each): smooth at any toolbar scale.
    let n = ((dth.abs() / std::f32::consts::FRAC_PI_2 * 8.0).ceil() as usize).max(2);
    for i in 1..=n {
        let t = th1 + dth * i as f32 / n as f32;
        let (ct, st) = (t.cos(), t.sin());
        out.push((cp * rx * ct - sp * ry * st + cx, sp * rx * ct + cp * ry * st + cy));
    }
    if let Some(l) = out.last_mut() {
        *l = p1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(polys: &[Poly]) -> (f32, f32, f32, f32) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (pts, _) in polys {
            for p in pts {
                x0 = x0.min(p.0);
                y0 = y0.min(p.1);
                x1 = x1.max(p.0);
                y1 = y1.max(p.1);
            }
        }
        (x0, y0, x1, y1)
    }

    #[test]
    fn every_glyph_is_converted_inside_the_grid() {
        for g in Glyph::ALL {
            let polys = polylines(g);
            assert!(!polys.is_empty(), "{g:?}");
            for (pts, _) in polys {
                assert!(pts.len() >= 2, "{g:?}");
            }
            // Everything stays in the 24 box, and the stroke (half of STROKE on each side) is not clipped.
            let (x0, y0, x1, y1) = bounds(polys);
            assert!(x0 >= STROKE / 2.0 - 0.05 && y0 >= STROKE / 2.0 - 0.05, "{g:?}: stroke would be clipped at the top left");
            assert!(x1 <= GRID - STROKE / 2.0 + 0.05 && y1 <= GRID - STROKE / 2.0 + 0.05, "{g:?}: stroke would be clipped at the bottom right");
        }
    }

    #[test]
    fn element_counts_match_the_svg_files() {
        let counts = [
            (Glyph::Move, 6),
            (Glyph::Pen, 1),
            (Glyph::ArrowUpRight, 2),
            (Glyph::Square, 1),
            (Glyph::SquareFilled, 1),
            (Glyph::Type, 3),
            (Glyph::Undo2, 2),
            (Glyph::Copy, 2),
            (Glyph::Download, 3),
            (Glyph::X, 2),
            (Glyph::Play, 1),
            (Glyph::ArrowDownFromLine, 3),
            (Glyph::ScanText, 7),
            (Glyph::ScanQrCode, 8),
            (Glyph::Pin, 2),
        ];
        assert_eq!(counts.len(), Glyph::ALL.len());
        for (g, n) in counts {
            assert_eq!(polylines(g).len(), n, "{g:?}");
        }
    }

    #[test]
    fn parses_relative_and_absolute_commands() {
        let s = flatten("M12 2v20");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].0, vec![(12.0, 2.0), (12.0, 22.0)]);
        assert!(!s[0].1);
        // implicit lineto after m, a number glued to a sign, and a closing z
        let s = flatten("m5 9-3 3 3 3");
        assert_eq!(s[0].0, vec![(5.0, 9.0), (2.0, 12.0), (5.0, 15.0)]);
        let s = flatten("M3 3h4v4H3z");
        assert!(s[0].1);
        assert_eq!(s[0].0, vec![(3.0, 3.0), (7.0, 3.0), (7.0, 7.0), (3.0, 7.0)]);
    }

    #[test]
    fn numbers_may_touch_and_flags_are_single_characters() {
        // ".5.5" is 0.5 and 0.5; "0 013.008-1.728" is flags 0 and 1 followed by 3.008 and -1.728
        let s = flatten("M0 0a.5.5 0 0 0 .623.622");
        let e = *s[0].0.last().unwrap();
        assert!((e.0 - 0.623).abs() < 1e-4 && (e.1 - 0.622).abs() < 1e-4, "{e:?}");
        let s = flatten("M5 5a2 2 0 013.008-1.728");
        let e = *s[0].0.last().unwrap();
        assert!((e.0 - 8.008).abs() < 1e-4 && (e.1 - 3.272).abs() < 1e-4, "{e:?}");
    }

    #[test]
    fn arcs_follow_the_circle_and_end_exactly() {
        // Half circle of radius 5 from (0,0) to (10,0), sweep flag 1 passes through (5,-5) in SVG's y-down space.
        let s = flatten("M0 0a5 5 0 0 1 10 0");
        let pts = &s[0].0;
        assert_eq!(*pts.last().unwrap(), (10.0, 0.0));
        for p in pts {
            let r = ((p.0 - 5.0).powi(2) + p.1.powi(2)).sqrt();
            assert!((r - 5.0).abs() < 1e-3, "{p:?} r={r}");
        }
        let top = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        assert!((top + 5.0).abs() < 0.05, "top {top}");
        // Sweep 0 goes the other way round.
        let s = flatten("M0 0a5 5 0 0 0 10 0");
        let bottom = s[0].0.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        assert!((bottom - 5.0).abs() < 0.05, "bottom {bottom}");
        // Large arc of a full-ish circle: two arcs with the large flag make the whole circle.
        let s = flatten("M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0Z");
        let (x0, y0, x1, y1) = bounds(&s);
        assert!((x0 - 3.0).abs() < 0.05 && (x1 - 21.0).abs() < 0.05 && (y0 - 3.0).abs() < 0.05 && (y1 - 21.0).abs() < 0.05, "{x0} {y0} {x1} {y1}");
    }

    #[test]
    fn undersized_radius_is_scaled_up_like_in_svg() {
        let s = flatten("M0 0a1 1 0 0 1 10 0");
        let top = s[0].0.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        assert!((top + 5.0).abs() < 0.05, "{top}");
    }

    #[test]
    fn rect_with_rounded_corners_covers_its_box() {
        assert_eq!(build(Glyph::SquareFilled), build(Glyph::Square), "same outline, only painted");
        assert!(Glyph::SquareFilled.filled() && !Glyph::Square.filled());
        let polys = build(Glyph::Square);
        assert_eq!(polys.len(), 1);
        assert!(polys[0].1, "a rect is a closed figure");
        let (x0, y0, x1, y1) = bounds(&polys);
        assert!((x0 - 3.0).abs() < 1e-3 && (y0 - 3.0).abs() < 1e-3 && (x1 - 21.0).abs() < 1e-3 && (y1 - 21.0).abs() < 1e-3);
        // The corner is rounded: the point (3, 3) itself is not on the outline.
        assert!(!polys[0].0.iter().any(|p| (p.0 - 3.0).abs() < 0.2 && (p.1 - 3.0).abs() < 0.2));
    }

    #[test]
    fn curves_are_flattened_to_their_end_point() {
        let s = flatten("M0 0C0 10 10 10 10 0");
        assert_eq!(*s[0].0.last().unwrap(), (10.0, 0.0));
        // symmetric curve peaks at 7.5 in the middle
        let low = s[0].0.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        assert!((low - 7.5).abs() < 0.05, "{low}");
    }
}
