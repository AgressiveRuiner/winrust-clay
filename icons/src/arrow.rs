//! The arrow Windows puts on the corner of every shortcut, in the look of the tiles: a small dark plate, a terracotta arrow.

const PLATE: u32 = 0x1F1F1F;
const EDGE: u32 = 0x5A5450;
const ARROW: u32 = 0xD97757;

/// How far (x, y) is from the line between `a` and `b`.
fn off(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((x - a.0 - t * dx).powi(2) + (y - a.1 - t * dy).powi(2)).sqrt()
}

/// The colour at (x, y) of the plate, both 0..1; None outside it. `line` is the width of its edge.
fn plate(x: f32, y: f32, line: f32) -> Option<u32> {
    const R: f32 = 0.26;
    let d = |v: f32| (R - v).max(v - (1.0 - R)).max(0.0);
    let deep = R - (d(x).powi(2) + d(y).powi(2)).sqrt(); // under R only near the edge
    let deep = deep.min(x).min(y).min(1.0 - x).min(1.0 - y);
    if deep < 0.0 {
        return None;
    }
    let (tip, w) = ((0.70, 0.30), 0.065);
    let near = [((0.30, 0.70), tip), ((0.38, 0.30), tip), (tip, (0.70, 0.62))].iter().any(|&(a, b)| off(x, y, a, b) < w);
    Some(if near { ARROW } else if deep < line { EDGE } else { PLATE })
}

/// The overlay for icons `n` px wide, premultiplied ARGB: all of it is clear but the plate in the lower left corner.
pub fn draw(n: usize) -> Vec<u32> {
    const S: usize = 8;
    let side = (n as f32 * 0.34).round().max(8.0);
    let line = 1.0 / side;
    let mut out = vec![0; n * n];
    for (i, p) in out.iter_mut().enumerate() {
        let (x, y) = ((i % n) as f32, (i / n) as f32 - (n as f32 - side));
        if x >= side || y < 0.0 {
            continue;
        }
        let (mut sum, mut hits) = ([0u32; 3], 0);
        for j in 0..S * S {
            let at = |v: f32, k: usize| (v + (k as f32 + 0.5) / S as f32) / side;
            if let Some(c) = plate(at(x, j % S), at(y, j / S), line) {
                hits += 1;
                (0..3).for_each(|k| sum[k] += c >> (16 - 8 * k) & 255);
            }
        }
        let all = (S * S) as u32;
        *p = (hits * 255 / all) << 24 | (sum[0] / all) << 16 | (sum[1] / all) << 8 | (sum[2] / all);
    }
    out
}

#[test]
fn only_the_corner_is_covered() {
    for n in [16, 32, 48, 256] {
        let a = draw(n);
        let filled = |x: usize, y: usize| a[y * n + x] >> 24 > 0;
        assert!((0..n * n).filter(|&i| i % n > n / 2 || i / n < n / 2 - 1).all(|i| !filled(i % n, i / n)));
        let side = (n as f32 * 0.34).round().max(8.0) as usize;
        assert_eq!(a[(n - side / 2) * n + side / 2] >> 24, 255);
        assert!(a.contains(&(0xFF00_0000 | ARROW)), "{n}");
    }
}
