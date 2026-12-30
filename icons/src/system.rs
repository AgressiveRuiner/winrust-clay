//! Windows' own icons (folders, drives, the Recycle Bin, This PC): only settings that point to an icon change, no file
//! of Windows does. What was there first is written down before anything is changed, and `restore` puts it back.

use crate::desktop::{LOOK, Res, SIZES, folder};
use crate::glyphs::{self, Glyph};
use crate::{ico, ini, tile};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_ProgramData, FOLDERID_Videos, SHCNE_ASSOCCHANGED,
    SHCNF_FLUSH, SHCNF_IDLIST, SHChangeNotify, SHQUERYRBINFO, SHQueryRecycleBinW,
};
use windows::core::{GUID, HSTRING};

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const BIN: &str = "{645FF040-5081-101B-9F08-00AA002F954E}";

const ICONS: [(&str, &Glyph, u32); 17] = [
    ("folder", &glyphs::FOLDER, tile::CLAY), ("folder-open", &glyphs::FOLDER_OPEN, tile::CLAY), ("documents", &glyphs::DOCUMENTS, tile::SKY), ("downloads", &glyphs::DOWNLOADS, tile::SAGE),
    ("pictures", &glyphs::PICTURES, tile::TEAL), ("music", &glyphs::MUSIC, tile::ROSE), ("videos", &glyphs::VIDEOS, tile::PLUM), ("desktop", &glyphs::DESKTOP, tile::SAND), ("user", &glyphs::USER, tile::PLUM),
    ("computer", &glyphs::COMPUTER, tile::SKY), ("network", &glyphs::NETWORK, tile::TEAL), ("bin", &glyphs::BIN, tile::CLAY), ("bin-full", &glyphs::BIN_FULL, tile::CLAY), ("drive", &glyphs::DRIVE, tile::SAND),
    ("system-drive", &glyphs::SYSTEM_DRIVE, tile::SKY), ("removable", &glyphs::REMOVABLE, tile::SAGE), ("disc", &glyphs::DISC, tile::ROSE)];

/// The settings for all users, by the shell's numbers.
const NUMBERS: [(&str, &str); 10] = [
    ("3", "folder"), ("4", "folder-open"), ("7", "removable"), ("8", "drive"), ("9", "drive"), ("11", "disc"), ("15", "computer"), ("31", "bin"), ("32", "bin-full"), ("77", "shield"),
];

/// The icons of the desktop, for this user.
const DESKTOP: [(&str, &str); 3] = [
    ("{20D04FE0-3AEA-1069-A2D8-08002B30309D}", "computer"), ("{59031a47-3f72-44a7-89c5-5595fe6b30ee}", "user"), ("{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", "network"),
];

const FOLDERS: [(&GUID, &str); 6] = [
    (&FOLDERID_Documents, "documents"), (&FOLDERID_Downloads, "downloads"), (&FOLDERID_Pictures, "pictures"), (&FOLDERID_Music, "music"),
    (&FOLDERID_Videos, "videos"), (&FOLDERID_Desktop, "desktop"),
];

/// The same folders in the side pane of Explorer: it asks their classes, not desktop.ini. Each has two.
const PANE: [(&str, &str); 11] = [
    ("{B4BFCC3A-DB2C-424C-B029-7FE99A87C641}", "desktop"),
    ("{088e3905-0323-4b02-9826-5d99428e115f}", "downloads"), ("{374DE290-123F-4565-9164-39C4925E467B}", "downloads"),
    ("{d3162b92-9365-467a-956b-92703aca08af}", "documents"), ("{A8CDFF1C-4878-43be-B5FD-F8091C1C60D0}", "documents"),
    ("{24ad3ad4-a569-4530-98e1-ab02f9417aa8}", "pictures"), ("{3ADD1653-EB32-4cb0-BBD7-DFA0ABB5ACCA}", "pictures"),
    ("{3dfdf296-dbec-4fb4-81d1-6a3438bcf4de}", "music"), ("{1CF1260C-4DD0-4ebb-811F-33C572699FDE}", "music"),
    ("{f86fa3ab-70d2-4fc7-9c99-fcbf05467f3a}", "videos"), ("{A0953C92-50DC-43bf-BE83-3742FED03C9C}", "videos"),
];

/// A registry value that names an icon.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    machine: bool,
    key: String,
    name: String,
}

pub type Old = Option<(REG_VALUE_TYPE, String)>;

impl Spot {
    pub fn new(machine: bool, key: String, name: &str) -> Self {
        Self { machine, key, name: name.into() }
    }

    fn root(&self) -> HKEY {
        if self.machine { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }
    }

    pub fn read(&self) -> Res<Old> {
        let (mut buf, mut len, mut kind) = ([0u16; 2048], 4096u32, REG_VALUE_TYPE(0));
        let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
        let e = unsafe {
            RegGetValueW(self.root(), &HSTRING::from(&self.key), &HSTRING::from(&self.name), flags, Some(&mut kind), Some(buf.as_mut_ptr() as _), Some(&mut len))
        };
        if e == ERROR_FILE_NOT_FOUND || e == ERROR_PATH_NOT_FOUND {
            return Ok(None);
        }
        e.ok()?;
        Ok(Some((kind, String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]))))
    }

    pub fn write(&self, value: &Old) -> Res<()> {
        let (key, name) = (HSTRING::from(&self.key), HSTRING::from(&self.name));
        match value {
            Some((kind, v)) => {
                let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
                unsafe { RegSetKeyValueW(self.root(), &key, &name, kind.0, Some(v.as_ptr() as _), v.len() as u32 * 2) }.ok()?;
            }
            None => {
                let e = unsafe { RegDeleteKeyValueW(self.root(), &key, &name) };
                if e != ERROR_FILE_NOT_FOUND && e != ERROR_PATH_NOT_FOUND {
                    e.ok()?;
                }
            }
        }
        Ok(())
    }

    /// One line of the list of old values.
    pub fn line(&self, old: &Old) -> String {
        let (kind, v) = old.as_ref().map_or((0, ""), |(k, v)| (k.0, v.as_str()));
        format!("{}\t{}\t{}\t{kind}\t{v}\n", if self.machine { "machine" } else { "user" }, self.key, self.name)
    }

    fn parse(line: &str) -> Option<(Self, Old)> {
        let mut p = line.splitn(5, '\t');
        let spot = Self { machine: p.next()? == "machine", key: p.next()?.into(), name: p.next()?.into() };
        let (kind, v) = (p.next()?.parse().ok()?, p.next()?.to_string());
        let kind = REG_VALUE_TYPE(kind);
        Some((spot, (kind == REG_SZ || kind == REG_EXPAND_SZ).then_some((kind, v))))
    }
}

fn spots() -> Vec<(Spot, &'static str)> {
    let system = std::env::var("SystemDrive").ok().and_then(|d| d.chars().next()).unwrap_or('C');
    let mut v: Vec<_> = NUMBERS.iter().map(|&(n, icon)| (Spot::new(true, format!(r"{EXPLORER}\Shell Icons"), n), icon)).collect();
    v.push((Spot::new(true, format!(r"{EXPLORER}\DriveIcons\{system}\DefaultIcon"), ""), "system-drive"));
    v.extend(DESKTOP.iter().map(|&(id, icon)| (Spot::new(false, format!(r"{EXPLORER}\CLSID\{id}\DefaultIcon"), ""), icon)));
    v.extend(PANE.iter().map(|&(id, icon)| (Spot::new(false, format!(r"Software\Classes\CLSID\{id}\DefaultIcon"), ""), icon)));
    let bin = format!(r"{EXPLORER}\CLSID\{BIN}\DefaultIcon");
    v.push((Spot::new(false, bin.clone(), "empty"), "bin"));
    v.push((Spot::new(false, bin.clone(), "full"), "bin-full"));
    // the one shown now; the shell copies one of the other two here whenever the bin fills or empties
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    let full = unsafe { SHQueryRecycleBinW(None, &mut info) }.is_ok() && info.i64NumItems > 0;
    v.push((Spot::new(false, bin, ""), if full { "bin-full" } else { "bin" }));
    v
}

fn home() -> Res<PathBuf> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    Ok(folder(&FOLDERID_ProgramData)?.join("winrust-clay").join("icons").join("system"))
}

/// Writes the icons as files into `to`.
pub fn icons(to: &Path) -> Res<()> {
    std::fs::create_dir_all(to)?;
    for (name, g, hue) in ICONS {
        std::fs::write(ico::path(to, name), ico::encode(&SIZES.map(|n| (n, glyphs::draw(g, n, LOOK.with(hue))))))?;
    }
    std::fs::write(ico::path(to, "shield"), ico::encode(&SIZES.map(|n| (n, glyphs::bare(&glyphs::SHIELD, n, LOOK.with(tile::SAND))))))?;
    Ok(())
}

pub fn old_values(home: &Path) -> BTreeMap<Spot, Old> {
    std::fs::read_to_string(home.join("before.tsv")).unwrap_or_default().lines().filter_map(Spot::parse).collect()
}

pub fn mine(value: &str, home: &Path) -> bool {
    value.to_lowercase().starts_with(&home.to_string_lossy().to_lowercase())
}

/// The registry value that names the icon `icon` of the folder `home`.
pub fn value(home: &Path, icon: &str) -> Old {
    Some((REG_SZ, format!("{},0", ico::path(home, icon).display())))
}

/// Hidden system files cannot be made anew, only written over.
fn write_over(path: &Path, bytes: &[u8]) -> Res<()> {
    Ok(std::fs::OpenOptions::new().write(true).truncate(true).open(path)?.write_all(bytes)?)
}

pub fn refresh() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, None, None) };
}

pub struct Tally(pub usize);

impl Tally {
    pub fn note(&mut self, what: &str, done: Res<&str>) {
        match done {
            Ok(how) => println!("{how}: {what}"),
            Err(e) => {
                self.0 += 1;
                println!("failed: {what}: {e}");
            }
        }
    }
}

fn set_folder(id: &GUID, icon: &str, home: &Path) -> Res<&'static str> {
    let file = folder(id)?.join("desktop.ini");
    let Ok(bytes) = std::fs::read(&file) else { return Ok("skipped, has no desktop.ini") };
    let value = format!("{},0", ico::path(home, icon).display());
    let (text, wide) = ini::decode(&bytes).ok_or("its desktop.ini could not be read")?;
    if text.to_lowercase().contains(&value.to_lowercase()) {
        return Ok("already");
    }
    let new = ini::with_icon(&text, &value).ok_or("its desktop.ini has no folder section")?;
    if !wide && !new.is_ascii() {
        return Err("the icon's path cannot be written there".into());
    }
    let kept = home.join(format!("{icon}.desktop.ini"));
    if !kept.exists() {
        std::fs::write(&kept, &bytes)?;
    }
    write_over(&file, &ini::encode(&new, wide))?;
    Ok("changed")
}

fn restore_folder(id: &GUID, icon: &str, home: &Path) -> Res<&'static str> {
    let kept = home.join(format!("{icon}.desktop.ini"));
    let Ok(old) = std::fs::read(&kept) else { return Ok("nothing to restore") };
    let file = folder(id)?.join("desktop.ini");
    let ours = std::fs::read(&file).ok().and_then(|b| ini::decode(&b)).is_some_and(|(t, _)| t.to_lowercase().contains(&home.to_string_lossy().to_lowercase()));
    if ours {
        write_over(&file, &old)?;
    }
    std::fs::remove_file(kept)?;
    Ok(if ours { "restored" } else { "skipped" })
}

pub fn apply() -> Res<usize> {
    let home = home()?;
    icons(&home)?;
    let spots = spots();
    // every old value first: if they cannot be kept, nothing is changed
    let mut old = old_values(&home);
    for (spot, _) in &spots {
        let now = spot.read()?;
        if !now.as_ref().is_some_and(|(_, v)| mine(v, &home)) {
            old.insert(spot.clone(), now);
        }
    }
    std::fs::write(home.join("before.tsv"), old.iter().map(|(s, o)| s.line(o)).collect::<String>())?;
    let mut tally = Tally(0);
    for (spot, icon) in &spots {
        tally.note(&format!("{icon} ({})", if spot.machine { "all users" } else { "this user" }), spot.write(&value(&home, icon)).map(|()| "changed"));
    }
    for (id, icon) in FOLDERS {
        tally.note(&format!("folder {icon}"), set_folder(id, icon, &home));
    }
    refresh();
    Ok(tally.0)
}

/// The values written down in `home` go back where they were.
pub fn put_back(home: &Path) -> Res<Tally> {
    let mut tally = Tally(0);
    let mut left = String::new();
    for (spot, old) in old_values(home) {
        let done = (|| {
            // an icon chosen by the user since then stays
            if !spot.read()?.is_some_and(|(_, v)| mine(&v, home)) {
                return Ok("skipped");
            }
            spot.write(&old).map(|()| "restored")
        })();
        if done.is_err() {
            left += &spot.line(&old);
        }
        tally.note(&format!("{} {}", spot.key.rsplit('\\').nth(1).unwrap_or_default(), spot.name), done);
    }
    if left.is_empty() {
        let _ = std::fs::remove_file(home.join("before.tsv"));
    } else {
        std::fs::write(home.join("before.tsv"), left)?;
    }
    Ok(tally)
}

pub fn restore() -> Res<usize> {
    let home = home()?;
    let mut tally = put_back(&home)?;
    for (id, icon) in FOLDERS {
        tally.note(&format!("folder {icon}"), restore_folder(id, icon, &home));
    }
    refresh();
    Ok(tally.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_value_survives_being_written_down() {
        let s = Spot::new(false, r"A\B".into(), "");
        for old in [None, Some((REG_EXPAND_SZ, r"%SystemRoot%\x.dll,-55".to_string())), Some((REG_SZ, String::new()))] {
            let (spot, back) = Spot::parse(s.line(&old).trim_end_matches('\n')).unwrap();
            assert!(spot == s && back == old);
        }
    }
}
