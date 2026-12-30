//! The .ico file format: 32-bit pictures of several sizes.

/// Where the icon `name` is kept. Explorer remembers a picture by the path of its file, so a new look needs new names.
pub fn path(home: &std::path::Path, name: &str) -> std::path::PathBuf {
    home.join(format!("{name}.v2.ico"))
}

/// An .ico of `images` (width, premultiplied ARGB rows from the top).
pub fn encode(images: &[(usize, Vec<u32>)]) -> Vec<u8> {
    let mut head = vec![0, 0, 1, 0];
    head.extend((images.len() as u16).to_le_bytes());
    let mut body = Vec::new();
    for (n, px) in images {
        let start = 6 + 16 * images.len() + body.len();
        let from = body.len();
        // BITMAPINFOHEADER; the height counts the mask too
        for v in [40, *n as u32, 2 * *n as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            body.extend(v.to_le_bytes());
        }
        for row in px.chunks(*n).rev() {
            row.iter().for_each(|&p| body.extend(straight(p).to_le_bytes()));
        }
        body.resize(body.len() + n.div_ceil(32) * 4 * n, 0); // the mask: alpha says it all
        head.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]); // 256 is written as 0
        head.extend(((body.len() - from) as u32).to_le_bytes());
        head.extend((start as u32).to_le_bytes());
    }
    head.extend(body);
    head
}

/// Icon files hold colours that are not multiplied by alpha.
fn straight(p: u32) -> u32 {
    let a = p >> 24;
    if a == 0 {
        return 0;
    }
    let ch = |s: u32| (((p >> s) & 255) * 255 / a).min(255) << s;
    a << 24 | ch(16) | ch(8) | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_offsets_add_up() {
        let f = encode(&[(16, vec![0xFF11_2233; 256]), (256, vec![0; 65536])]);
        let at = |i: usize| u32::from_le_bytes(f[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((f[6], f[22]), (16, 0));
        assert_eq!(at(18), 38); // the first picture, after two entries
        assert_eq!(at(14), 40 + 1024 + 64);
        assert_eq!(at(34), at(18) + at(14));
        assert_eq!(at(34) + at(30), f.len());
        assert_eq!(at(38 + 40), 0xFF11_2233);
    }

    #[test]
    fn half_transparent_colours_are_restored() {
        assert_eq!(straight(0x8040_2010), 0x807F_3F1F);
    }
}
