//! App icons in one look: every icon becomes a glyph in the style's own colours on the same rounded tile
//! (Opt::IconTiles). The programs and their files stay as they are, only what the bar draws changes. Pure pixel work.

/// The colours of a tile, 0xRRGGBB.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub(crate) tile: u32,
    pub(crate) edge: u32,
    pub(crate) light: u32, // the glyph
    pub(crate) accent: u32, // its darker parts
    pub(crate) square: bool,
}

impl Look {
    /// The same look in the colour `hue`: the tile and its edge take a little of it, the glyph's parts all of it.
    pub(crate) fn with(self, hue: u32) -> Self {
        let mix = |c: u32, t: f32| blend(rgb(c), rgb(hue), t).iter().fold(0, |all, v| all << 8 | v.round() as u32);
        Self { tile: mix(self.tile, 0.17), edge: mix(self.tile, 0.55), accent: hue, ..self }
    }
}

pub(crate) const CLAY: u32 = 0xE08668;
pub(crate) const SAND: u32 = 0xE0B36A;
pub(crate) const SAGE: u32 = 0x9CC48A;
pub(crate) const TEAL: u32 = 0x74C2B4;
pub(crate) const SKY: u32 = 0x8AB4D8;
pub(crate) const PLUM: u32 = 0xC3A0DC;
pub(crate) const ROSE: u32 = 0xE39AAE;

/// The colour of the set that is nearest to the icon's own: a green icon stays green, only calmer. Clay for grey ones.
pub(crate) fn hue(src: &[u32]) -> u32 {
    let (mut wheel, mut all) = ([0.0f32; 36], 0.0f32);
    for &p in src.iter().filter(|&&p| p >> 24 > 127) {
        let a = (p >> 24) as f32;
        let c = rgb(p).map(|v| v / a);
        let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        let d = hi - lo;
        all += 1.0;
        if d < 0.12 {
            continue;
        }
        let h = if hi == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if hi == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
        wheel[(h * 6.0) as usize % 36] += d;
    }
    let near = |i: usize| wheel[(i + 35) % 36] + wheel[i] + wheel[(i + 1) % 36];
    let best = (0..36).max_by(|&a, &b| near(a).total_cmp(&near(b))).unwrap_or(0);
    if near(best) < all * 0.03 {
        return CLAY;
    }
    match best * 10 {
        0..30 => CLAY,
        30..70 => SAND,
        70..150 => SAGE,
        150..190 => TEAL,
        190..250 => SKY,
        250..310 => PLUM,
        310..345 => ROSE,
        _ => CLAY,
    }
}

/// How much of the tile the glyph takes.
const GLYPH: f32 = 0.66;

type Rgb = [f32; 3];

fn rgb(c: u32) -> Rgb {
    [16, 8, 0].map(|s| ((c >> s) & 255) as f32)
}

fn dist(a: Rgb, b: Rgb) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn median(px: impl Iterator<Item = Rgb>) -> Option<Rgb> {
    let px: Vec<Rgb> = px.collect();
    if px.is_empty() {
        return None;
    }
    Some([0, 1, 2].map(|i| {
        let mut v: Vec<f32> = px.iter().map(|p| p[i]).collect();
        let mid = v.len() / 2;
        *v.select_nth_unstable_by(mid, f32::total_cmp).1
    }))
}

/// left, top, right, bottom of the pixels `on` holds for.
fn bounds(n: usize, on: impl Fn(usize) -> bool) -> Option<[usize; 4]> {
    let mut b = [n, n, 0, 0];
    for i in (0..n * n).filter(|&i| on(i)) {
        let (x, y) = (i % n, i / n);
        b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
    }
    (b[2] > b[0]).then_some(b)
}

/// The icon's glyph: its colour and coverage per pixel. An icon that is a plate of one colour with a sign on it (a
/// messenger's circle, a letter on a square) gives only the sign: the tile takes the plate's place. Any other keeps
/// its shape, its dark parts in the accent colour and its light ones in the text's.
fn glyph(src: &[u32], n: usize, look: Look) -> Option<Vec<(Rgb, f32)>> {
    let px: Vec<(Rgb, f32)> = src.iter().map(|&p| {
        let a = p >> 24;
        (if a == 0 { [0.0; 3] } else { rgb(p).map(|c| (c * 255.0 / a as f32).min(255.0)) }, a as f32 / 255.0)
    }).collect();
    let solid = |i: usize| px[i].1 > 0.5;
    let area = (0..n * n).filter(|&i| solid(i)).count();
    let b = bounds(n, |i| px[i].1 > 0.12)?;
    if area == 0 {
        return None;
    }
    // the shape's rim, a few pixels wide
    let k = (n / 24).max(1);
    let rim = |i: usize| {
        let (x, y) = (i % n, i / n);
        solid(i) && (x < k || y < k || x + k >= n || y + k >= n || !solid(i - k) || !solid(i + k) || !solid(i - k * n) || !solid(i + k * n))
    };
    let (light, accent) = (rgb(look.light), rgb(look.accent));
    let plate = median((0..n * n).filter(|&i| rim(i)).map(|i| px[i].0))?;
    let near = |i: usize| dist(px[i].0, plate) < 90.0;
    let share = |of: usize, all: usize| of as f32 / all.max(1) as f32;
    let filled = share(area, (b[2] - b[0]) * (b[3] - b[1]));
    let same = share((0..n * n).filter(|&i| solid(i) && near(i)).count(), area);
    let rims = (0..n * n).filter(|&i| rim(i)).count();
    let same_rim = share((0..n * n).filter(|&i| rim(i) && near(i)).count(), rims);
    let sign = |i: &usize| solid(*i) && dist(px[*i].0, plate) >= 110.0;
    let signs = share((0..n * n).filter(sign).count(), area);
    if filled > 0.6 && same_rim > 0.8 && (0.35..0.97).contains(&same) && signs > 0.03 {
        let to = median((0..n * n).filter(sign).map(|i| px[i].0))?;
        // a sign of several colours would come apart: such an icon is drawn whole, below
        let one = share((0..n * n).filter(sign).filter(|&i| dist(px[i].0, to) < 120.0).count(), (0..n * n).filter(sign).count());
        // a highlight along the plate's edge is not a part of the sign
        let m = (n / 20).max(1);
        let by_edge = |i: usize, m: usize| {
            let (x, y) = (i % n, i / n);
            x <= m || y <= m || x + m + 1 >= n || y + m + 1 >= n || !solid(i - m) || !solid(i + m) || !solid(i - m * n) || !solid(i + m * n)
        };
        let edge = |i: usize| by_edge(i, m);
        // what grows out of the plate's edge (a gear on a folder) is a part of the picture, not a sign on a plate
        let apart = share((0..n * n).filter(sign).filter(|&i| !edge(i) && by_edge(i, m + (m / 2).max(1))).count(), (0..n * n).filter(sign).count()) < 0.03;
        let v = [0, 1, 2].map(|i| to[i] - plate[i]);
        let len: f32 = v.iter().map(|c| c * c).sum();
        if one > 0.7 && apart {
            return Some(px.iter().enumerate().map(|(i, (c, a))| {
                let t = if edge(i) { 0.0 } else { (0..3).map(|i| (c[i] - plate[i]) * v[i]).sum::<f32>() / len };
                (light, (((t.clamp(0.0, 1.0) * a) - 0.25) / 0.6).clamp(0.0, 1.0))
            }).collect());
        }
    }
    let lum = |c: Rgb| c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
    let mut l: Vec<f32> = (0..n * n).filter(|&i| solid(i)).map(|i| lum(px[i].0)).collect();
    l.sort_unstable_by(f32::total_cmp);
    let (lo, hi) = (l[l.len() * 4 / 100], l[(l.len() * 96 / 100).min(l.len() - 1)]);
    let mid = split(&l);
    let half = ((hi - lo) * 0.12).max(1.0);
    // a white sign on a plate of many shades: the tile takes the plate's place here too
    let grey = |c: Rgb| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) < 60.0;
    let bright = (0..n * n).filter(|&i| solid(i) && lum(px[i].0) > mid).count();
    let white = share((0..n * n).filter(|&i| solid(i) && lum(px[i].0) > mid && grey(px[i].0)).count(), bright) > 0.5;
    let bare = white && hi - lo >= 30.0 && filled > 0.7 && (0.05..0.7).contains(&share(bright, area));
    // the gleam along the plate's edge is no part of the sign: only what lies by something thick stays
    let r = (n / 85).max(1);
    let block = |i: usize, r: usize, all: bool, on: &dyn Fn(usize) -> bool| {
        let (x, y) = (i % n, i / n);
        let mut cells = (y.saturating_sub(r)..(y + r + 1).min(n)).flat_map(|y| (x.saturating_sub(r)..(x + r + 1).min(n)).map(move |x| y * n + x));
        if all { cells.all(on) } else { cells.any(on) }
    };
    let thick: Vec<bool> = (0..n * n).map(|i| bare && block(i, r, true, &|j| lum(px[j].0) * px[j].1 > mid)).collect();
    Some(px.iter().enumerate().map(|(i, &(c, a))| {
        // two clear tones: shades in between would run together at the size of a desktop icon
        let t = if hi - lo < 30.0 { 1.0 } else { ((lum(c) - mid) / half / 2.0 + 0.5).clamp(0.0, 1.0) };
        if bare { (light, if block(i, r * 3, false, &|j| thick[j]) { a * t } else { 0.0 }) } else { (blend(accent, light, t), a) }
    }).collect())
}

/// The brightness that parts the dark pixels from the light ones best (Otsu's method); `l` is sorted.
fn split(l: &[f32]) -> f32 {
    let sum: f32 = l.iter().sum();
    let (mut under, mut best) = (0.0, (0.0, l[0]));
    for i in 1..l.len() {
        under += l[i - 1];
        let (a, b) = (i as f32, (l.len() - i) as f32);
        let gap = a * b * (under / a - (sum - under) / b).powi(2);
        if gap > best.0 {
            best = (gap, (l[i - 1] + l[i]) / 2.0);
        }
    }
    best.1
}

/// Inside a rounded square from `m` to `s - m` with corners of radius `r`.
fn inside(x: f32, y: f32, s: f32, m: f32, r: f32) -> bool {
    let d = |v: f32| ((m + r) - v).max(v - (s - m - r)).max(0.0);
    let edge = |v: f32| v >= m && v <= s - m;
    edge(x) && edge(y) && d(x).powi(2) + d(y).powi(2) <= r * r
}

/// The icon `src` (`n` x `n`, premultiplied ARGB) as a tile `size` px wide, premultiplied ARGB. None: nothing to show.
pub(crate) fn tile(src: &[u32], n: usize, size: usize, look: Look) -> Option<Vec<u32>> {
    let g = glyph(src, n, look)?;
    let b = bounds(n, |i| g[i].1 > 0.25)?;
    let s = size as f32;
    let (w, h) = ((b[2] - b[0]) as f32, (b[3] - b[1]) as f32);
    let k = w.max(h) / (s * GLYPH); // source pixels per tile pixel
    let (cx, cy) = (b[0] as f32 + w / 2.0, b[1] as f32 + h / 2.0);
    let r = if look.square { 0.0 } else { s * 0.24 };
    let line = (s / 28.0).max(1.0);
    let (tile, edge) = (rgb(look.tile), rgb(look.edge));
    let steps = (k.ceil() as usize).clamp(4, 8);
    let mut out = Vec::with_capacity(size * size);
    for i in 0..size * size {
        let (mut sum, mut cover) = ([0.0; 3], 0.0);
        for j in 0..steps * steps {
            let at = |v: usize, c: usize| v as f32 + (c as f32 + 0.5) / steps as f32;
            let (x, y) = (at(i % size, j % steps), at(i / size, j / steps));
            if !inside(x, y, s, 0.0, r) {
                continue;
            }
            let mut c = if inside(x, y, s, line, (r - line).max(0.0)) { tile } else { edge };
            let (sx, sy) = ((x - s / 2.0) * k + cx, (y - s / 2.0) * k + cy);
            if sx >= 0.0 && sy >= 0.0 && (sx as usize) < n && (sy as usize) < n {
                let (gc, ga) = g[sy as usize * n + sx as usize];
                c = blend(c, gc, ga);
            }
            (0..3).for_each(|i| sum[i] += c[i]);
            cover += 1.0;
        }
        let all = (steps * steps) as f32;
        let ch = |i: usize| (sum[i] / all).round() as u32;
        out.push(((cover * 255.0 / all).round() as u32) << 24 | ch(0) << 16 | ch(1) << 8 | ch(2));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: Look = Look { tile: 0x2F2C2A, edge: 0x4A4441, light: 0xEFEFEF, accent: 0xD97757, square: false };
    const N: usize = 48;

    fn icon(f: impl Fn(i32, i32) -> u32) -> Vec<u32> {
        (0..N * N).map(|i| f((i % N) as i32 - 24, (i / N) as i32 - 24)).collect()
    }

    fn at(t: &[u32], x: usize, y: usize) -> u32 {
        t[y * 32 + x]
    }

    #[test]
    fn a_sign_on_a_plate_leaves_the_plate_behind() {
        // a white square on a blue circle, as a messenger has it
        let src = icon(|x, y| if x.abs() < 9 && y.abs() < 9 { 0xFFFF_FFFF } else if x * x + y * y < 23 * 23 { 0xFF2A_ABEE } else { 0 });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!(at(&t, 16, 16), 0xFFEF_EFEF);
        assert_eq!(at(&t, 16, 3), 0xFF2F_2C2A, "no blue is left around the sign");
        assert_eq!(at(&t, 0, 0) >> 24, 0, "the corner is cut");
    }

    #[test]
    fn a_highlight_along_the_plate_is_not_a_part_of_the_sign() {
        let src = |line: bool| icon(|x, y| if x.abs() < 9 && y.abs() < 9 || line && y == -22 { 0xFFFF_FFFF } else { 0xFF10_1010 });
        assert!(tile(&src(true), N, 32, LOOK) == tile(&src(false), N, 32, LOOK));
    }

    #[test]
    fn a_part_that_grows_out_of_the_edge_is_not_a_sign() {
        let src = icon(|x, y| if x.abs() < 9 && y > 8 { 0xFFB0_4010 } else { 0xFFFF_D040 });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!(at(&t, 8, 8), 0xFFEF_EFEF, "the folder itself stays");
    }

    #[test]
    fn a_sign_of_several_colours_is_drawn_whole() {
        let src = icon(|x, y| if y.abs() >= 12 || x.abs() >= 12 { 0xFF10_1010 } else if x < 0 { 0xFFFF_3030 } else { 0xFF30_C0FF });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!(at(&t, 8, 8), 0xFFD9_7757, "the plate stays, in the accent colour");
    }

    #[test]
    fn an_icon_keeps_its_own_colour_in_a_calmer_tone() {
        let of = |c: u32| hue(&icon(|x, y| if x * x + y * y < 400 { 0xFF00_0000 | c } else { 0 }));
        assert_eq!([0x2AABEE, 0x76B900, 0xE02020, 0xFFD040, 0x808080].map(of), [SKY, SAGE, CLAY, SAND, CLAY]);
    }

    #[test]
    fn a_white_sign_on_a_shaded_plate_stands_on_the_tile() {
        // the plate goes from black to blue
        let src = icon(|x, y| if x.abs() < 9 && y.abs() < 9 { 0xFFFF_FFFF } else { 0xFF00_0000 | ((24 + y) as u32 * 4) });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!((at(&t, 16, 16), at(&t, 16, 3)), (0xFFEF_EFEF, 0xFF2F_2C2A));
    }

    #[test]
    fn a_glyph_has_two_clear_tones() {
        // a soft slope of greys, as on a shaded picture
        let src = icon(|x, _| 0xFF00_0000 | (0x010100 * (128 + 4 * x) as u32));
        let t = tile(&src, N, 64, LOOK).unwrap();
        let row: Vec<u32> = (12..52).map(|x| t[32 * 64 + x]).collect();
        let clear = row.iter().filter(|&&p| p == 0xFFEF_EFEF || p == 0xFFD9_7757).count();
        assert!(clear * 10 >= row.len() * 7, "{clear} of {}", row.len());
    }

    #[test]
    fn a_plain_shape_is_drawn_in_the_text_colour() {
        let src = icon(|x, y| if x.abs() + y.abs() < 20 { 0xFF58_65F2 } else { 0 });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!(at(&t, 16, 16), 0xFFEF_EFEF);
    }

    #[test]
    fn a_colourful_icon_keeps_its_parts_apart() {
        // half dark green, half yellow
        let src = icon(|x, y| if x * x + y * y >= 23 * 23 { 0 } else if x < 0 { 0xFF0B_6B3A } else { 0xFFFF_D54A });
        let t = tile(&src, N, 32, LOOK).unwrap();
        assert_eq!((at(&t, 10, 16), at(&t, 22, 16)), (0xFFD9_7757, 0xFFEF_EFEF));
    }

    #[test]
    fn every_icon_takes_the_same_room() {
        let extent = |half: i32| {
            let src = icon(|x, y| if x.abs() < half && y.abs() < half { 0xFF58_65F2 } else { 0 });
            let t = tile(&src, N, 32, LOOK).unwrap();
            (0..32).filter(|&x| at(&t, x, 16) == 0xFFEF_EFEF).count()
        };
        assert!(extent(6).abs_diff(extent(24)) <= 1);
    }

    #[test]
    fn an_empty_icon_gives_nothing() {
        assert!(tile(&[0; N * N], N, 32, LOOK).is_none());
    }
}
