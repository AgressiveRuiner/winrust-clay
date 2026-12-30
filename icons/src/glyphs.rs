//! Windows' own icons in the look of the tiles, drawn from a few simple shapes.

use crate::tile::{self, Look};

#[derive(Clone, Copy, PartialEq)]
enum Ink {
    Light,
    Accent,
    Dark, // a sign on the accent colour
    Cut, // a hole: what is under the glyph shows
}
use Ink::*;

#[derive(Clone, Copy)]
enum Shape {
    Box(f32, f32, f32, f32, f32),        // left, top, right, bottom, corner radius
    Dot(f32, f32, f32),                  // centre, radius
    Line(f32, f32, f32, f32, f32),       // from, to, half the width
    Poly(&'static [(f32, f32)]),
}
use Shape::*;

impl Shape {
    fn has(self, x: f32, y: f32) -> bool {
        match self {
            Box(l, t, r, b, k) => {
                let out = |v: f32, lo: f32, hi: f32| (lo + k - v).max(v - hi + k).max(0.0);
                x >= l && x <= r && y >= t && y <= b && out(x, l, r).powi(2) + out(y, t, b).powi(2) <= k * k + 1e-3
            }
            Dot(cx, cy, r) => (x - cx).powi(2) + (y - cy).powi(2) <= r * r,
            Line(ax, ay, bx, by, w) => {
                let (dx, dy) = (bx - ax, by - ay);
                let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                (x - ax - t * dx).powi(2) + (y - ay - t * dy).powi(2) <= w * w
            }
            Poly(p) => {
                let mut odd = false;
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                        odd = !odd;
                    }
                }
                odd
            }
        }
    }
}

/// A picture on a field of 100 x 100; the later shapes lie over the earlier ones.
pub struct Glyph(&'static [(Shape, Ink)]);

const BACK: (Shape, Ink) = (Box(4.0, 14.0, 50.0, 60.0, 8.0), Accent); // a folder's tab
const FRONT: (Shape, Ink) = (Box(4.0, 26.0, 96.0, 88.0, 9.0), Light);

pub const FOLDER: Glyph = Glyph(&[BACK, FRONT]);
pub const FOLDER_OPEN: Glyph = Glyph(&[BACK, (Box(4.0, 24.0, 86.0, 88.0, 9.0), Accent), (Poly(&[(22.0, 42.0), (100.0, 42.0), (84.0, 88.0), (6.0, 88.0)]), Light)]);
pub const DOCUMENTS: Glyph = Glyph(&[BACK, FRONT, (Line(28.0, 47.0, 72.0, 47.0, 4.5), Accent), (Line(28.0, 66.0, 58.0, 66.0, 4.5), Accent)]);
pub const DOWNLOADS: Glyph = Glyph(&[BACK, FRONT, (Line(50.0, 38.0, 50.0, 74.0, 5.0), Accent), (Line(34.0, 60.0, 50.0, 75.0, 5.0), Accent), (Line(66.0, 60.0, 50.0, 75.0, 5.0), Accent)]);
pub const PICTURES: Glyph = Glyph(&[BACK, FRONT, (Poly(&[(20.0, 78.0), (42.0, 47.0), (57.0, 67.0), (65.0, 57.0), (80.0, 78.0)]), Accent), (Dot(69.0, 43.0, 6.5), Accent)]);
pub const MUSIC: Glyph = Glyph(&[BACK, FRONT, (Dot(42.0, 70.0, 9.5), Accent), (Line(48.0, 69.0, 48.0, 41.0, 3.8), Accent), (Line(48.0, 41.0, 64.0, 46.0, 5.5), Accent)]);
pub const VIDEOS: Glyph = Glyph(&[BACK, FRONT, (Poly(&[(39.0, 38.0), (71.0, 57.0), (39.0, 76.0)]), Accent)]);
pub const DESKTOP: Glyph = Glyph(&[BACK, FRONT, (Box(26.0, 40.0, 74.0, 68.0, 4.0), Accent), (Line(40.0, 77.0, 60.0, 77.0, 3.5), Accent)]);
pub const COMPUTER: Glyph = Glyph(&[
    (Box(4.0, 12.0, 96.0, 74.0, 9.0), Light), (Box(14.0, 22.0, 86.0, 64.0, 3.0), Accent), (Box(42.0, 74.0, 58.0, 84.0, 0.0), Light), (Line(30.0, 87.0, 70.0, 87.0, 5.0), Light),
]);
pub const USER: Glyph = Glyph(&[BACK, FRONT, (Dot(50.0, 47.0, 9.5), Accent), (Box(32.0, 60.0, 68.0, 79.0, 9.0), Accent)]);
pub const NETWORK: Glyph = Glyph(&[
    (Box(26.0, 6.0, 74.0, 40.0, 6.0), Light), (Line(50.0, 40.0, 50.0, 56.0, 3.5), Accent), (Line(22.0, 56.0, 78.0, 56.0, 3.5), Accent), (Line(22.0, 56.0, 22.0, 66.0, 3.5), Accent),
    (Line(78.0, 56.0, 78.0, 66.0, 3.5), Accent), (Box(4.0, 66.0, 42.0, 94.0, 6.0), Light), (Box(58.0, 66.0, 96.0, 94.0, 6.0), Light),
]);
pub const BIN: Glyph = Glyph(&[
    (Line(40.0, 10.0, 60.0, 10.0, 5.0), Accent), (Line(14.0, 22.0, 86.0, 22.0, 5.5), Accent), (Poly(&[(20.0, 33.0), (80.0, 33.0), (74.0, 95.0), (26.0, 95.0)]), Light),
    (Line(40.0, 46.0, 41.5, 82.0, 3.5), Cut), (Line(60.0, 46.0, 58.5, 82.0, 3.5), Cut),
]);
pub const BIN_FULL: Glyph = Glyph(&[
    (Box(28.0, 4.0, 58.0, 44.0, 4.0), Accent), (Poly(&[(50.0, 16.0), (76.0, 10.0), (82.0, 40.0), (52.0, 44.0)]), Accent), (Line(14.0, 35.0, 86.0, 35.0, 5.5), Light),
    (Poly(&[(20.0, 38.0), (80.0, 38.0), (74.0, 95.0), (26.0, 95.0)]), Light), (Line(40.0, 52.0, 41.5, 83.0, 3.5), Cut), (Line(60.0, 52.0, 58.5, 83.0, 3.5), Cut),
]);
pub const DRIVE: Glyph = Glyph(&[(Box(4.0, 28.0, 96.0, 74.0, 10.0), Light), (Line(18.0, 60.0, 52.0, 60.0, 3.8), Cut), (Dot(79.0, 60.0, 6.5), Accent)]);
pub const SYSTEM_DRIVE: Glyph = Glyph(&[
    (Box(29.0, 4.0, 48.0, 23.0, 2.0), Accent), (Box(52.0, 4.0, 71.0, 23.0, 2.0), Accent), (Box(29.0, 27.0, 48.0, 46.0, 2.0), Accent), (Box(52.0, 27.0, 71.0, 46.0, 2.0), Accent),
    (Box(4.0, 54.0, 96.0, 94.0, 10.0), Light), (Line(18.0, 80.0, 52.0, 80.0, 3.8), Cut), (Dot(79.0, 80.0, 6.5), Accent),
]);
pub const REMOVABLE: Glyph = Glyph(&[(Box(32.0, 4.0, 68.0, 34.0, 3.0), Accent), (Box(41.0, 13.0, 47.0, 22.0, 0.0), Cut), (Box(53.0, 13.0, 59.0, 22.0, 0.0), Cut), (Box(24.0, 32.0, 76.0, 96.0, 10.0), Light)]);
pub const DISC: Glyph = Glyph(&[(Dot(50.0, 50.0, 46.0), Light), (Dot(50.0, 50.0, 18.0), Accent), (Dot(50.0, 50.0, 7.0), Cut)]);

const PAGE: (Shape, Ink) = (Poly(&[(16.0, 2.0), (62.0, 2.0), (84.0, 24.0), (84.0, 98.0), (16.0, 98.0)]), Light);
const FOLD: (Shape, Ink) = (Poly(&[(60.0, 2.0), (84.0, 26.0), (60.0, 26.0)]), Accent);

pub const FILE: Glyph = Glyph(&[PAGE, FOLD]);
pub const TEXT: Glyph = Glyph(&[PAGE, FOLD, (Line(31.0, 44.0, 69.0, 44.0, 4.0), Accent), (Line(31.0, 61.0, 69.0, 61.0, 4.0), Accent), (Line(31.0, 78.0, 55.0, 78.0, 4.0), Accent)]);
pub const PDF: Glyph = Glyph(&[
    PAGE, FOLD, (Box(2.0, 44.0, 98.0, 84.0, 7.0), Accent),
    (Line(17.0, 53.0, 17.0, 75.0, 3.4), Dark), (Line(17.0, 53.0, 28.0, 53.0, 3.4), Dark), (Line(28.0, 53.0, 28.0, 64.0, 3.4), Dark), (Line(17.0, 64.0, 28.0, 64.0, 3.4), Dark),
    (Line(43.0, 53.0, 43.0, 75.0, 3.4), Dark), (Line(43.0, 53.0, 51.0, 53.0, 3.4), Dark), (Line(43.0, 75.0, 51.0, 75.0, 3.4), Dark), (Line(51.0, 53.0, 57.0, 59.0, 3.4), Dark),
    (Line(57.0, 59.0, 57.0, 69.0, 3.4), Dark), (Line(57.0, 69.0, 51.0, 75.0, 3.4), Dark),
    (Line(73.0, 53.0, 73.0, 75.0, 3.4), Dark), (Line(73.0, 53.0, 84.0, 53.0, 3.4), Dark), (Line(73.0, 64.0, 82.0, 64.0, 3.4), Dark),
]);
pub const WEB: Glyph = Glyph(&[
    PAGE, FOLD, (Dot(50.0, 62.0, 25.0), Accent), (Line(27.0, 62.0, 73.0, 62.0, 2.6), Light), (Line(50.0, 39.0, 50.0, 85.0, 2.6), Light),
    (Line(50.0, 38.0, 38.0, 62.0, 2.2), Light), (Line(38.0, 62.0, 50.0, 86.0, 2.2), Light), (Line(50.0, 38.0, 62.0, 62.0, 2.2), Light), (Line(62.0, 62.0, 50.0, 86.0, 2.2), Light),
]);
pub const CODE: Glyph = Glyph(&[PAGE, FOLD, (Line(42.0, 46.0, 28.0, 62.0, 4.4), Accent), (Line(28.0, 62.0, 42.0, 78.0, 4.4), Accent), (Line(58.0, 46.0, 72.0, 62.0, 4.4), Accent), (Line(72.0, 62.0, 58.0, 78.0, 4.4), Accent)]);
pub const ARCHIVE: Glyph = Glyph(&[
    (Box(8.0, 6.0, 92.0, 30.0, 6.0), Accent), (Box(14.0, 30.0, 86.0, 94.0, 7.0), Light), (Line(38.0, 50.0, 62.0, 50.0, 5.5), Accent),
]);
pub const IMAGE: Glyph = Glyph(&[(Box(4.0, 12.0, 96.0, 88.0, 9.0), Light), (Poly(&[(14.0, 78.0), (40.0, 40.0), (57.0, 62.0), (67.0, 50.0), (86.0, 78.0)]), Accent), (Dot(72.0, 32.0, 8.0), Accent)]);
pub const SOUND: Glyph = Glyph(&[(Dot(28.0, 78.0, 16.0), Light), (Dot(74.0, 70.0, 16.0), Light), (Line(39.5, 76.0, 39.5, 20.0, 4.5), Light), (Line(85.5, 68.0, 85.5, 12.0, 4.5), Light), (Poly(&[(35.0, 14.0), (90.0, 4.0), (90.0, 26.0), (35.0, 36.0)]), Accent)]);
pub const VIDEO: Glyph = Glyph(&[(Box(4.0, 14.0, 96.0, 86.0, 10.0), Light), (Poly(&[(38.0, 30.0), (72.0, 50.0), (38.0, 70.0)]), Accent)]);
pub const TABLE: Glyph = Glyph(&[PAGE, FOLD, (Box(28.0, 40.0, 72.0, 84.0, 3.0), Accent), (Line(28.0, 55.0, 72.0, 55.0, 2.4), Light), (Line(28.0, 69.5, 72.0, 69.5, 2.4), Light), (Line(45.0, 40.0, 45.0, 84.0, 2.4), Light)]);
const M: [(Shape, Ink); 4] = [(Line(9.0, 48.0, 9.0, 12.0, 5.5), Light), (Line(9.0, 12.0, 25.0, 34.0, 5.5), Light), (Line(25.0, 34.0, 41.0, 12.0, 5.5), Light), (Line(41.0, 12.0, 41.0, 48.0, 5.5), Light)];
const A: [(Shape, Ink); 3] = [(Line(57.0, 48.0, 74.0, 12.0, 5.5), Light), (Line(74.0, 12.0, 91.0, 48.0, 5.5), Light), (Line(64.0, 38.0, 84.0, 38.0, 4.5), Light)];
/// A lighting desk: the letters over three faders.
pub const DESK: Glyph = Glyph(&[
    M[0], M[1], M[2], M[3], A[0], A[1], A[2], (Line(8.0, 66.0, 92.0, 66.0, 3.6), Accent), (Line(8.0, 86.0, 92.0, 86.0, 3.6), Accent), (Box(20.0, 58.0, 34.0, 74.0, 3.0), Accent), (Box(62.0, 78.0, 76.0, 94.0, 3.0), Accent),
]);
/// A memory stick with the plug up and an arrow onto it.
pub const STICK: Glyph = Glyph(&[
    (Box(32.0, 2.0, 68.0, 32.0, 3.0), Accent), (Box(41.0, 11.0, 47.0, 20.0, 0.0), Cut), (Box(53.0, 11.0, 59.0, 20.0, 0.0), Cut), (Box(22.0, 30.0, 78.0, 98.0, 10.0), Light),
    (Line(50.0, 44.0, 50.0, 78.0, 5.0), Accent), (Line(36.0, 66.0, 50.0, 80.0, 5.0), Accent), (Line(64.0, 66.0, 50.0, 80.0, 5.0), Accent),
]);
pub const GRAVE: Glyph = Glyph(&[
    (Dot(50.0, 36.0, 32.0), Light), (Box(18.0, 36.0, 82.0, 84.0, 0.0), Light), (Line(50.0, 26.0, 50.0, 68.0, 5.5), Accent), (Line(35.0, 40.0, 65.0, 40.0, 5.5), Accent), (Line(9.0, 90.0, 91.0, 90.0, 6.5), Accent),
]);
/// A screen made of lamps.
pub const LAMPS: Glyph = Glyph(&[
    (Box(2.0, 8.0, 98.0, 76.0, 9.0), Light), (Dot(23.0, 28.0, 8.0), Accent), (Dot(50.0, 28.0, 8.0), Accent), (Dot(77.0, 28.0, 8.0), Accent), (Dot(23.0, 55.0, 8.0), Accent),
    (Dot(50.0, 55.0, 8.0), Accent), (Dot(77.0, 55.0, 8.0), Accent), (Box(43.0, 76.0, 57.0, 88.0, 0.0), Light), (Line(28.0, 91.0, 72.0, 91.0, 5.0), Light),
]);
/// A jet with its afterburner on.
pub const JET: Glyph = Glyph(&[
    (Poly(&[(38.0, 74.0), (62.0, 74.0), (50.0, 100.0)]), Accent),
    (Poly(&[(50.0, 0.0), (59.0, 22.0), (60.0, 38.0), (96.0, 64.0), (96.0, 74.0), (62.0, 68.0), (62.0, 76.0), (38.0, 76.0), (38.0, 68.0), (4.0, 74.0), (4.0, 64.0), (40.0, 38.0), (41.0, 22.0)]), Light),
    (Line(50.0, 24.0, 50.0, 36.0, 4.0), Accent),
]);
pub const CHEVRONS: Glyph = Glyph(&[
    (Line(14.0, 14.0, 50.0, 36.0, 8.0), Light), (Line(50.0, 36.0, 86.0, 14.0, 8.0), Light), (Line(14.0, 40.0, 50.0, 62.0, 8.0), Accent), (Line(50.0, 62.0, 86.0, 40.0, 8.0), Accent),
    (Line(14.0, 66.0, 50.0, 88.0, 8.0), Light), (Line(50.0, 88.0, 86.0, 66.0, 8.0), Light),
]);

/// Programs whose own icon is too fine a picture for a small tile get a drawn one, by the start of the shortcut's name.
pub fn by_name(name: &str) -> Option<(&'static Glyph, u32)> {
    const DRAWN: [(&str, &Glyph, u32); 6] = [
        ("msi afterburner", &JET, tile::SAGE), ("grandma", &DESK, tile::SAND), ("stickmaker", &STICK, tile::SAND), ("graveyard keeper", &GRAVE, tile::SAGE), ("novalct", &LAMPS, tile::SKY), ("enthusiasm", &CHEVRONS, tile::CLAY),
    ];
    let name = name.to_lowercase();
    DRAWN.iter().find(|(n, ..)| name.starts_with(n)).map(|&(_, g, hue)| (g, hue))
}

/// Windows lays it over programs that ask for administrator rights.
pub const SHIELD: Glyph = Glyph(&[
    (Poly(&[(50.0, 2.0), (92.0, 16.0), (90.0, 54.0), (76.0, 80.0), (50.0, 98.0), (24.0, 80.0), (10.0, 54.0), (8.0, 16.0)]), Accent),
    (Line(32.0, 50.0, 45.0, 63.0, 6.0), Dark), (Line(45.0, 63.0, 69.0, 35.0, 6.0), Dark),
]);

fn mix(at: [f32; 3], c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| ((c >> s) & 255) as f32).iter().zip(at).map(|(a, b)| a + b).collect::<Vec<_>>().try_into().unwrap_or(at)
}

/// The icon `n` px wide, premultiplied ARGB: the glyph on a tile, or in the small sizes of lists the glyph alone, larger.
pub fn draw(g: &Glyph, n: usize, look: Look) -> Vec<u32> {
    render(g, n, look, n > 24)
}

/// The glyph alone in every size, for what Windows lays over other icons.
pub fn bare(g: &Glyph, n: usize, look: Look) -> Vec<u32> {
    render(g, n, look, false)
}

fn render(g: &Glyph, n: usize, look: Look, plate: bool) -> Vec<u32> {
    const S: usize = 8;
    let part = if plate { 0.62 } else { 0.96 };
    let s = n as f32;
    let (r, line) = (s * 0.24, (s / 28.0).max(1.0));
    let inside = |x: f32, y: f32, m: f32, r: f32| Box(m, m, s - m, s - m, r).has(x, y);
    let mut out = Vec::with_capacity(n * n);
    for i in 0..n * n {
        let (mut sum, mut hits) = ([0.0f32; 3], 0.0f32);
        for j in 0..S * S {
            let at = |v: usize, k: usize| v as f32 + (k as f32 + 0.5) / S as f32;
            let (x, y) = (at(i % n, j % S), at(i / n, j / S));
            let to = |v: f32| (v / s - 0.5) / part * 100.0 + 50.0;
            let ink = g.0.iter().rev().find(|(shape, _)| shape.has(to(x), to(y))).map(|p| p.1).filter(|&k| k != Cut);
            let c = match ink {
                _ if plate && !inside(x, y, 0.0, r) => continue,
                Some(Accent) => look.accent,
                Some(Dark) => 0x1F1E1D,
                Some(_) => look.light,
                None if !plate => continue,
                None if inside(x, y, line, (r - line).max(0.0)) => look.tile,
                None => look.edge,
            };
            sum = mix(sum, c);
            hits += 1.0;
        }
        let all = (S * S) as f32;
        let ch = |k: usize| (sum[k] / all).round() as u32;
        out.push(((hits * 255.0 / all).round() as u32) << 24 | ch(0) << 16 | ch(1) << 8 | ch(2));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Look = Look { tile: 0x2E2E2E, edge: 0x484848, light: 0xEFEFEF, accent: 0xD97757, square: false };

    #[test]
    fn large_ones_stand_on_a_tile_and_small_ones_do_not() {
        let (big, small) = (draw(&FOLDER, 48, LOOK), draw(&FOLDER, 16, LOOK));
        assert_eq!(big[24 * 48 + 3], 0xFF2E_2E2E);
        assert_eq!((small[0], small[8 * 16 + 8]), (0, 0xFFEF_EFEF));
    }

    #[test]
    fn a_fine_picture_is_replaced_by_the_name() {
        assert_eq!(by_name("grandMA2 onPC 3.9.63.6.lnk").map(|g| g.1), Some(tile::SAND));
        assert!(by_name("Steam.lnk").is_none());
    }

    #[test]
    fn premultiplied_colours_never_exceed_their_alpha() {
        for g in [FOLDER, FOLDER_OPEN, BIN, BIN_FULL, DISC, NETWORK] {
            for n in [16, 32] {
                assert!(draw(&g, n, LOOK).iter().all(|&p| [16, 8, 0].iter().all(|&s| (p >> s & 255) <= p >> 24)));
            }
        }
    }
}
