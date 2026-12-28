//! The desktop's shortcuts through the shell: read an icon, point the shortcut to the new one, and back.

use crate::{ico, tile, url};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, STGM_READWRITE};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_ProgramData, FOLDERID_PublicDesktop, IShellItemImageFactory, IShellLinkW, KF_FLAG_DEFAULT,
    SHCNE_UPDATEITEM, SHCNF_FLUSH, SHCNF_PATHW, SHChangeNotify, SHCreateItemFromParsingName, SHGetKnownFolderPath, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, ShellLink,
};
use windows::core::{GUID, HSTRING, Interface};

type Res<T> = Result<T, Box<dyn std::error::Error>>;

const LOOK: tile::Look = tile::Look { tile: 0x2E2E2E, edge: 0x484848, light: 0xEFEFEF, accent: 0xD97757, square: false };
const SOURCE: usize = 256;
const SMALL: usize = 48;
const SIZES: [usize; 7] = [16, 24, 32, 48, 64, 96, 256];

fn folder(id: &GUID) -> Res<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let s = p.to_string();
        CoTaskMemFree(Some(p.0 as _));
        Ok(s?.into())
    }
}

/// The desktop, and where its old shortcuts and new icons are kept. For the shared desktop that is a folder other
/// users cannot write to: what is put back there is put back by an administrator.
fn places(public: bool) -> Res<(PathBuf, PathBuf)> {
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
        file.Load(&HSTRING::from(path), STGM_READWRITE)?;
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

fn changed(path: &Path) {
    let p = HSTRING::from(path);
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, Some(p.as_ptr() as _), None) };
}

/// The new icon file of `path`.
fn new_icon(path: &Path) -> Res<Vec<u8>> {
    let (px, from) = picture(path)?;
    let images = SIZES.iter().map(|&n| Some((n, tile::tile(&px, from, n, LOOK)?))).collect::<Option<Vec<_>>>().ok_or("the icon is empty")?;
    Ok(ico::encode(&images))
}

fn paint(path: &Path, home: &Path) -> Res<()> {
    let name = path.file_name().ok_or("no name")?.to_string_lossy().into_owned();
    let new = new_icon(path)?;
    // the copy first: a shortcut that is not kept is not touched
    let kept = home.join("before");
    std::fs::create_dir_all(&kept)?;
    std::fs::copy(path, kept.join(&name))?;
    let icon = home.join(format!("{name}.ico"));
    std::fs::write(&icon, new)?;
    if is(path, "url") {
        let text = String::from_utf8(std::fs::read(path)?).map_err(|_| "not a UTF-8 file, left as it was")?;
        let icon = icon.to_str().filter(|s| s.is_ascii()).ok_or("its name has letters .url files cannot hold, left as it was")?;
        std::fs::write(path, url::with_icon(&text, icon))?;
    } else {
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
        if ours(p, &home) {
            return Ok("already");
        }
        paint(p, &home).map(|()| "changed")
    }))
}

/// The new icons into the folder `to`; no shortcut is touched.
pub fn preview(public: bool, to: &Path) -> Res<usize> {
    let (desk, _) = places(public)?;
    std::fs::create_dir_all(to)?;
    Ok(each(shortcuts(&desk)?, |p| {
        let name = p.file_name().ok_or("no name")?.to_string_lossy().into_owned();
        std::fs::write(to.join(format!("{name}.ico")), new_icon(p)?)?;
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
