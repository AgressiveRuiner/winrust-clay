//! The desktop's shortcuts through the shell: read an icon, point the shortcut to the new one, and back.

use crate::{arrow, glyphs, ico, tile, url};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, STGM_READ, STGM_READWRITE};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_ProgramData, FOLDERID_PublicDesktop, IShellItemImageFactory, IShellLinkW, KF_FLAG_DEFAULT,
    SHCNE_ASSOCCHANGED, SHCNE_UPDATEITEM, SHCNF_IDLIST, SHCNF_FLUSH, SHCNF_PATHW, SHChangeNotify, SHCreateItemFromParsingName, SHGetKnownFolderPath, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, ShellLink,
};
use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::core::{GUID, HSTRING, Interface, w};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub const LOOK: tile::Look = tile::Look { tile: 0x2D2D2C, edge: 0x5A5A56, light: 0xF4F3EF, accent: tile::CLAY, square: false };
const SOURCE: usize = 256;
const SMALL: usize = 48;
pub const SIZES: [usize; 7] = [16, 24, 32, 48, 64, 96, 256];

pub fn folder(id: &GUID) -> Res<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0 as _));
        Ok(s?.into())
    }
}

/// The desktop, and where its old shortcuts and new icons are kept. For the shared desktop that is a folder other
/// users cannot write to: what is put back there is put back by an administrator.
pub fn places(public: bool) -> Res<(PathBuf, PathBuf)> {
    let (desk, data) = if public { (&FOLDERID_PublicDesktop, &FOLDERID_ProgramData) } else { (&FOLDERID_Desktop, &FOLDERID_LocalAppData) };
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    Ok((folder(desk)?, folder(data)?.join("winrust-clay").join("icons")))
}

fn is(path: &Path, ext: &str) -> bool {
    path.extension().and_then(OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

fn shortcuts(dir: &Path) -> Res<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).filter(|p| p.is_file() && (is(p, "lnk") || is(p, "url"))).collect();
    v.sort();
    Ok(v)
}

/// The icon the shell shows for `path` and its width, without the shortcut arrow, premultiplied ARGB.
fn picture(path: &Path) -> Res<(Vec<u32>, usize)> {
    let px = image(path, SOURCE)?;
    Ok(if crate::framed(&px, SOURCE) { (image(path, SMALL)?, SMALL) } else { (px, SOURCE) })
}

fn image(path: &Path, size: usize) -> Res<Vec<u32>> {
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let n = size as i32;
        let bmp = item.GetImage(SIZE { cx: n, cy: n }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)?;
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u32; size * size];
        let dc = GetDC(None);
        let rows = GetDIBits(dc, bmp, 0, size as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp.into());
        if rows != n {
            return Err("the icon could not be read".into());
        }
        Ok(px)
    }
}

fn link_icon(path: &Path, set: Option<&Path>) -> Res<String> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let file: IPersistFile = link.cast()?;
        // only to look at it: the shared desktop cannot be opened for writing by everyone
        file.Load(&HSTRING::from(path), if set.is_some() { STGM_READWRITE } else { STGM_READ })?;
        if let Some(icon) = set {
            link.SetIconLocation(&HSTRING::from(icon), 0)?;
            file.Save(&HSTRING::from(path), true)?;
        }
        let (mut buf, mut index) = ([0u16; 1024], 0);
        link.GetIconLocation(&mut buf, &mut index)?;
        Ok(String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]))
    }
}

/// The shortcut already shows an icon of ours.
fn ours(path: &Path, home: &Path) -> bool {
    let mark = home.to_string_lossy().to_lowercase();
    if is(path, "url") {
        return std::fs::read(path).is_ok_and(|b| String::from_utf8_lossy(&b).to_lowercase().contains(&mark));
    }
    link_icon(path, None).is_ok_and(|i| i.to_lowercase().starts_with(&mark))
}

pub fn changed(path: &Path) {
    let p = HSTRING::from(path);
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, Some(p.as_ptr() as _), None) };
}

/// The new icon file of `path`.
fn new_icon(path: &Path) -> Res<Vec<u8>> {
    if let Some((g, hue)) = glyphs::by_name(&path.file_name().unwrap_or_default().to_string_lossy()) {
        return Ok(ico::encode(&SIZES.map(|n| (n, glyphs::draw(g, n, LOOK.with(hue))))));
    }
    let (px, from) = picture(path)?;
    let look = LOOK.with(tile::hue(&px));
    let images = SIZES.iter().map(|&n| Some((n, tile::tile(&px, from, n, look)?))).collect::<Option<Vec<_>>>().ok_or("the icon is empty")?;
    Ok(ico::encode(&images))
}

/// Makes `path` show a new icon. `from`: the shortcut its picture is taken from, the same one or its old copy.
fn paint(path: &Path, from: &Path, home: &Path) -> Res<()> {
    let name = path.file_name().ok_or("no name")?.to_string_lossy().into_owned();
    let new = new_icon(from)?;
    // the copy first: a shortcut that is not kept is not touched
    let kept = home.join("before");
    std::fs::create_dir_all(&kept)?;
    if from == path {
        std::fs::copy(path, kept.join(&name))?;
    }
    let icon = ico::path(home, &name);
    if is(path, "url") {
        let text = String::from_utf8(std::fs::read(path)?).map_err(|_| "not a UTF-8 file, left as it was")?;
        let to = icon.to_str().filter(|s| s.is_ascii()).ok_or("its name has letters .url files cannot hold, left as it was")?;
        std::fs::write(&icon, new)?;
        std::fs::write(path, url::with_icon(&text, to))?;
    } else {
        std::fs::write(&icon, new)?;
        link_icon(path, Some(&icon))?;
    }
    changed(path);
    Ok(())
}

/// Runs `f` for every shortcut `list` has and says how it went; the number of those that failed.
fn each(list: Vec<PathBuf>, mut f: impl FnMut(&Path) -> Res<&'static str>) -> usize {
    let mut failed = 0;
    for p in list {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        match f(&p) {
            Ok(what) => println!("{what}: {name}"),
            Err(e) => {
                failed += 1;
                println!("failed: {name}: {e}");
            }
        }
    }
    failed
}

/// `keep`: names of shortcuts that stay as they are, without the extension.
pub fn apply(public: bool, keep: &[String]) -> Res<usize> {
    let (desk, home) = places(public)?;
    Ok(each(shortcuts(&desk)?, |p| {
        let name = p.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
        if keep.iter().any(|k| k.to_lowercase() == name) {
            return Ok("kept");
        }
        if !ours(p, &home) {
            return paint(p, p, &home).map(|()| "changed");
        }
        // one of ours is drawn again from the icon it had before
        let old = home.join("before").join(p.file_name().ok_or("no name")?);
        if !old.is_file() {
            return Ok("already, its old icon is not kept");
        }
        paint(p, &old, &home).map(|()| "drawn again")
    }))
}

/// The new icons into the folder `to`; no shortcut is touched.
pub fn preview(public: bool, to: &Path) -> Res<usize> {
    let (desk, home) = places(public)?;
    std::fs::create_dir_all(to)?;
    Ok(each(shortcuts(&desk)?, |p| {
        let name = p.file_name().ok_or("no name")?.to_string_lossy().into_owned();
        let old = home.join("before").join(&name);
        let from = if ours(p, &home) && old.is_file() { &old } else { p };
        std::fs::write(to.join(format!("{name}.ico")), new_icon(from)?)?;
        Ok("drawn")
    }))
}

pub fn restore(public: bool) -> Res<usize> {
    let (desk, home) = places(public)?;
    let kept = home.join("before");
    if !kept.is_dir() {
        println!("nothing to restore");
        return Ok(0);
    }
    Ok(each(shortcuts(&kept)?, |old| {
        let p = desk.join(old.file_name().ok_or("no name")?);
        // a shortcut deleted or replaced since then is the user's own doing
        let back = p.is_file() && ours(&p, &home);
        if back {
            std::fs::copy(old, &p)?;
            changed(&p);
        }
        std::fs::remove_file(old)?;
        Ok(if back { "restored" } else { "skipped" })
    }))
}

const SHELL_ICONS: windows::core::PCWSTR = w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Icons");
const ARROW: windows::core::PCWSTR = w!("29"); // the shell's number for the shortcut arrow

pub fn arrow_icon() -> Vec<u8> {
    ico::encode(&SIZES.map(|n| (n, arrow::draw(n))))
}

/// The arrow icon set for this computer; None: Windows' own.
fn arrow_now() -> Res<Option<String>> {
    let (mut buf, mut len) = ([0u16; 1024], 2048u32);
    let e = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, SHELL_ICONS, ARROW, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as _), Some(&mut len)) };
    if e == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    e.ok()?;
    Ok(Some(String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)])))
}

fn write_arrow(value: Option<&str>) -> Res<()> {
    unsafe {
        match value {
            Some(v) => {
                let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
                RegSetKeyValueW(HKEY_LOCAL_MACHINE, SHELL_ICONS, ARROW, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2).ok()?;
            }
            None => {
                let e = RegDeleteKeyValueW(HKEY_LOCAL_MACHINE, SHELL_ICONS, ARROW);
                if e != ERROR_FILE_NOT_FOUND {
                    e.ok()?;
                }
            }
        }
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, None, None);
    }
    Ok(())
}

/// Puts our arrow on the shortcuts of this computer, or the one that was there before. Explorer may show it only
/// after the next sign-in.
pub fn set_arrow(restore: bool) -> Res<usize> {
    let (_, home) = places(true)?;
    let (icon, before) = (home.join("arrow.ico"), home.join("arrow-before.txt"));
    let now = arrow_now()?;
    let mine = icon.to_string_lossy().into_owned() + ",0";
    if restore {
        // an arrow set by someone else since then stays
        if now.as_deref() == Some(mine.as_str()) {
            let old = std::fs::read_to_string(&before).unwrap_or_default();
            write_arrow(Some(old.as_str()).filter(|s| !s.is_empty()))?;
            println!("restored: the shortcut arrow");
        } else {
            println!("nothing to restore");
        }
        return Ok(0);
    }
    std::fs::create_dir_all(&home)?;
    if now.as_deref() != Some(mine.as_str()) {
        std::fs::write(&before, now.unwrap_or_default())?; // what was there first: not kept, not touched
    }
    std::fs::write(&icon, arrow_icon())?;
    write_arrow(Some(&mine))?;
    println!("changed: the shortcut arrow");
    Ok(0)
}
