//! The folders on the desktop. Windows draws a folder that has something in it with its own yellow picture, whatever
//! icon is set for folders; only a folder with an icon of its own shows that one.

use crate::desktop::{LOOK, Res, SIZES, changed, places};
use crate::{glyphs, ico, ini, tile};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_READONLY, FILE_FLAGS_AND_ATTRIBUTES, SetFileAttributesW};
use windows::Win32::UI::Shell::{FCS_FORCEWRITE, FCSM_ICONFILE, SHFOLDERCUSTOMSETTINGS, SHGetSetFolderCustomSettings};
use windows::core::{HSTRING, PWSTR};

const HIDDEN: u32 = 2;
const SYSTEM: u32 = 4;

fn attributes(p: &Path) -> Res<u32> {
    Ok(std::fs::metadata(p)?.file_attributes())
}

fn set_icon(dir: &Path, icon: &Path) -> Res<()> {
    let mut file: Vec<u16> = icon.to_str().ok_or("the icon's path")?.encode_utf16().chain([0]).collect();
    let mut set = SHFOLDERCUSTOMSETTINGS { dwSize: size_of::<SHFOLDERCUSTOMSETTINGS>() as u32, dwMask: FCSM_ICONFILE, pszIconFile: PWSTR(file.as_mut_ptr()), ..Default::default() };
    unsafe { SHGetSetFolderCustomSettings(&mut set, &HSTRING::from(dir), FCS_FORCEWRITE)? };
    Ok(())
}

pub fn apply() -> Res<usize> {
    let (desk, home) = places(false)?;
    std::fs::create_dir_all(&home)?;
    let icon = ico::path(&home, "folder");
    std::fs::write(&icon, ico::encode(&SIZES.map(|n| (n, glyphs::draw(&glyphs::FOLDER, n, LOOK.with(tile::CLAY))))))?;
    let list = home.join("folders.tsv");
    let mut kept = std::fs::read_to_string(&list).unwrap_or_default();
    let mut failed = 0;
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&desk)?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for dir in dirs {
        let name = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let at = attributes(&dir)?;
        if painted(&dir, &home) {
            // its old state is written down already
            match set_icon(&dir, &icon) {
                Ok(()) => println!("drawn again: {name}"),
                Err(e) => {
                    failed += 1;
                    println!("failed: {name}: {e}");
                }
            }
            changed(&dir);
            continue;
        }
        if at & (HIDDEN | SYSTEM) != 0 || dir.join("desktop.ini").exists() {
            println!("skipped, hidden or with settings of its own: {name}");
            continue;
        }
        // written down before the folder is touched: its old attributes, and its path
        kept += &format!("{at}\t{}\n", dir.display());
        std::fs::write(&list, &kept)?;
        match set_icon(&dir, &icon) {
            Ok(()) => println!("changed: {name}"),
            Err(e) => {
                failed += 1;
                println!("failed: {name}: {e}");
            }
        }
        changed(&dir);
    }
    Ok(failed)
}

/// The folder shows an icon of ours.
fn painted(dir: &Path, home: &Path) -> bool {
    let home = home.to_string_lossy().to_lowercase();
    std::fs::read(dir.join("desktop.ini")).ok().and_then(|b| ini::decode(&b)).is_some_and(|(t, _)| t.to_lowercase().contains(&home))
}

fn undo(dir: &Path, old: u32, home: &Path) -> Res<&'static str> {
    let file = dir.join("desktop.ini");
    if !painted(dir, home) {
        return Ok("skipped");
    }
    std::fs::remove_file(&file)?;
    if old & FILE_ATTRIBUTE_READONLY.0 == 0 {
        let now = attributes(dir)? & !FILE_ATTRIBUTE_READONLY.0;
        unsafe { SetFileAttributesW(&HSTRING::from(dir), FILE_FLAGS_AND_ATTRIBUTES(now))? };
    }
    changed(dir);
    Ok("restored")
}

pub fn restore() -> Res<usize> {
    let (_, home) = places(false)?;
    let list = home.join("folders.tsv");
    let (mut failed, mut left) = (0, String::new());
    for line in std::fs::read_to_string(&list).unwrap_or_default().lines() {
        let Some((old, path)) = line.split_once('\t') else { continue };
        match undo(Path::new(path), old.parse().unwrap_or(0), &home) {
            Ok(how) => println!("{how}: {path}"),
            Err(e) => {
                failed += 1;
                left += &format!("{line}\n");
                println!("failed: {path}: {e}");
            }
        }
    }
    if left.is_empty() {
        let _ = std::fs::remove_file(&list);
    } else {
        std::fs::write(&list, left)?;
    }
    Ok(failed)
}
