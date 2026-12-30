//! Icons of files by their type (.txt, .pdf and so on), for this user: every type names an icon in the registry, and
//! only that name changes. Types that belong to a Store app cannot be given another icon and are left alone.

use crate::desktop::{LOOK, Res, SIZES, folder};
use crate::glyphs::{self, Glyph};
use crate::system::{Spot, Tally, mine, old_values, put_back, refresh, value};
use crate::{ico, tile};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::{ASSOCF_NONE, ASSOCSTR_PROGID, AssocQueryStringW, FOLDERID_LocalAppData};
use windows::core::{HSTRING, PWSTR};

const ICONS: [(&str, &Glyph, u32); 11] = [
    ("file", &glyphs::FILE, tile::CLAY), ("text", &glyphs::TEXT, tile::SKY), ("pdf", &glyphs::PDF, tile::CLAY), ("web", &glyphs::WEB, tile::TEAL),
    ("code", &glyphs::CODE, tile::PLUM), ("archive", &glyphs::ARCHIVE, tile::SAND), ("image", &glyphs::IMAGE, tile::SAGE), ("sound", &glyphs::SOUND, tile::ROSE),
    ("video", &glyphs::VIDEO, tile::PLUM), ("table", &glyphs::TABLE, tile::SAGE), ("letter", &glyphs::TEXT, tile::SAND),
];

/// The first extension that knows a type decides its icon: some programs give one type to many extensions.
const TYPES: [(&str, &[&str]); 10] = [
    ("text", &["txt", "log", "md", "ini", "cfg", "nfo"]),
    ("pdf", &["pdf"]),
    ("web", &["html", "htm", "xhtml", "svg"]),
    ("code", &["json", "xml", "css", "js", "ts", "py", "rs", "toml", "yml", "yaml", "ps1", "c", "cpp", "h", "cs", "bat", "cmd"]),
    ("archive", &["zip", "rar", "7z", "tar", "gz", "iso"]),
    ("image", &["png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "heic"]),
    ("sound", &["mp3", "wav", "flac", "ogg", "m4a", "aac"]),
    ("video", &["mp4", "mkv", "avi", "mov", "webm", "wmv"]),
    ("table", &["xls", "xlsx", "csv", "ods"]),
    ("letter", &["doc", "docx", "rtf", "odt"]),
];

fn home() -> Res<PathBuf> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    Ok(folder(&FOLDERID_LocalAppData)?.join("winrust-clay").join("icons").join("files"))
}

/// The type Windows opens files `.ext` with now.
fn type_of(ext: &str) -> Option<String> {
    let (mut buf, mut len) = ([0u16; 512], 512u32);
    let done = unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_PROGID, &HSTRING::from(format!(".{ext}")), None, Some(PWSTR(buf.as_mut_ptr())), &mut len) };
    done.ok().ok()?;
    let name = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0)?]);
    (!name.is_empty() && !name.contains('\\')).then_some(name)
}

fn spot(kind: &str) -> Spot {
    Spot::new(false, format!(r"Software\Classes\{kind}\DefaultIcon"), "")
}

pub fn icons(to: &Path) -> Res<()> {
    std::fs::create_dir_all(to)?;
    for (name, g, hue) in ICONS {
        std::fs::write(ico::path(to, name), ico::encode(&SIZES.map(|n| (n, glyphs::draw(g, n, LOOK.with(hue))))))?;
    }
    Ok(())
}

pub fn apply() -> Res<usize> {
    let home = home()?;
    icons(&home)?;
    let (mut spots, mut seen, mut tally) = (vec![(spot("Unknown"), "file", "no type".to_string())], BTreeSet::new(), Tally(0));
    for (icon, exts) in TYPES {
        for ext in exts {
            match type_of(ext) {
                Some(t) if t.starts_with("AppX") => println!("skipped, a Store app's own: .{ext}"),
                Some(t) if t.eq_ignore_ascii_case("Unknown") => {}
                Some(t) if seen.insert(t.to_lowercase()) => spots.push((spot(&t), icon, format!(".{ext} ({t})"))),
                _ => {}
            }
        }
    }
    // every old value first: if they cannot be kept, nothing is changed
    let mut old = old_values(&home);
    for (spot, ..) in &spots {
        let now = spot.read()?;
        if !now.as_ref().is_some_and(|(_, v)| mine(v, &home)) {
            old.insert(spot.clone(), now);
        }
    }
    std::fs::write(home.join("before.tsv"), old.iter().map(|(s, o)| s.line(o)).collect::<String>())?;
    for (spot, icon, what) in &spots {
        tally.note(what, spot.write(&value(&home, icon)).map(|()| "changed"));
    }
    refresh();
    Ok(tally.0)
}

pub fn restore() -> Res<usize> {
    let home = home()?;
    let tally = put_back(&home)?;
    refresh();
    Ok(tally.0)
}
