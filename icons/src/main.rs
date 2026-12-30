//! clay-icons: the shortcuts on the desktop get icons in one look. Only the shortcut's own icon setting changes, the
//! programs do not. The shortcuts are copied aside first and `restore` puts them back.
//!
//!   clay-icons apply [--public]      your desktop; --public: the one all users share (as administrator)
//!   clay-icons restore [--public]
//!   clay-icons arrow [--restore]         the arrow on every shortcut, for all users (as administrator)
//!   clay-icons system [--restore]        folders, drives, the Recycle Bin, This PC (as administrator)
//!   clay-icons folders [--restore]       the folders on your desktop, which Windows else draws with what is in them
//!   clay-icons files [--restore]         files by type: .txt, .pdf, .html, archives and so on, for you
//!   clay-icons preview FOLDER [--public]   the new icons as files, no shortcut is touched
//!
//! `apply --keep "Name"`, as many times as needed, leaves a shortcut as it is.

#[allow(dead_code)]
mod arrow;
#[allow(dead_code)]
mod glyphs;
#[allow(dead_code)]
mod ico;
#[allow(dead_code)]
mod ini;
mod tile;
#[allow(dead_code)]
mod url;

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod files;
#[cfg(windows)]
mod folders;
#[cfg(windows)]
mod system;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let public = args.iter().any(|a| a == "--public");
    let done = match args.first().map(String::as_str) {
        Some("apply") => {
            let keep: Vec<String> = args.windows(2).filter(|w| w[0] == "--keep").map(|w| w[1].clone()).collect();
            desktop::apply(public, &keep)
        }
        Some("preview") if args.len() > 1 => {
            let to = std::path::Path::new(&args[1]);
            desktop::preview(public, to).and_then(|n| Ok(std::fs::write(to.join("arrow.ico"), desktop::arrow_icon()).map(|()| n)?)).and_then(|n| system::icons(&to.join("system")).map(|()| n)).and_then(|n| files::icons(&to.join("files")).map(|()| n))
        }
        Some("system") if args.iter().any(|a| a == "--restore") => system::restore(),
        Some("system") => system::apply(),
        Some("folders") if args.iter().any(|a| a == "--restore") => folders::restore(),
        Some("folders") => folders::apply(),
        Some("files") if args.iter().any(|a| a == "--restore") => files::restore(),
        Some("files") => files::apply(),
        Some("arrow") => desktop::set_arrow(args.iter().any(|a| a == "--restore")),
        Some("restore") => desktop::restore(public),
        _ => Err("clay-icons apply [--public] [--keep NAME] | restore [--public] | preview FOLDER [--public] | arrow [--restore] | system [--restore] | folders [--restore] | files [--restore]".into()),
    };
    match done {
        Ok(0) => std::process::ExitCode::SUCCESS,
        Ok(_) => std::process::ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}

/// The shell puts an icon that has no large picture in the middle of an empty square with a thin frame: nothing but
/// the frame lies outside the middle.
#[allow(dead_code)]
fn framed(px: &[u32], n: usize) -> bool {
    let filled = |lo: usize, hi: usize| {
        let mut count = 0;
        for y in lo..hi {
            count += px[y * n + lo..y * n + hi].iter().filter(|&&p| p >> 24 > 30).count();
        }
        count
    };
    let middle = filled(n * 3 / 10, n * 7 / 10);
    let outside = filled(0, n) - middle;
    middle > 0 && outside < n * n * 7 / 100
}

#[cfg(test)]
mod tests {
    use super::framed;

    fn image(f: impl Fn(usize, usize) -> bool) -> Vec<u32> {
        (0..256 * 256).map(|i| if f(i % 256, i / 256) { 0xFFFF_FFFF } else { 0 }).collect()
    }

    #[test]
    fn a_small_icon_in_a_frame_is_told_from_a_large_one() {
        let small = |x: usize, y: usize| (104..152).contains(&x) && (104..152).contains(&y);
        let frame = |x: usize, y: usize| x < 4 || y < 4 || x > 251 || y > 251;
        assert!(framed(&image(|x, y| small(x, y) || frame(x, y)), 256));
        assert!(framed(&image(small), 256));
        assert!(!framed(&image(|x, y| (20..236).contains(&x) && (20..236).contains(&y)), 256));
        assert!(!framed(&image(|_, _| false), 256));
    }
}
