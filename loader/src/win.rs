//! Всё, что спрашивает и меняет Windows.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, IPersistFile,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    GetExitCodeProcess, INFINITE, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_ProgramData, FOLDERID_ProgramFiles, FOLDERID_Programs,
    FOLDERID_RoamingAppData, IShellLinkW, IsUserAnAdmin, KF_FLAG_DEFAULT, SEE_MASK_NOCLOSEPROCESS,
    SHELLEXECUTEINFOW, SHGetKnownFolderPath, ShellExecuteExW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, PostMessageW, RegisterWindowMessageW, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SW_SHOWNORMAL, SystemParametersInfoW,
};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, w};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

use crate::Res;
use crate::i18n::tr;

fn folder(id: &GUID) -> PathBuf {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).expect("папка Windows");
        let path = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        path.into()
    }
}

pub fn local() -> PathBuf {
    folder(&FOLDERID_LocalAppData)
}

pub fn roaming() -> PathBuf {
    folder(&FOLDERID_RoamingAppData)
}

pub fn program_data() -> PathBuf {
    folder(&FOLDERID_ProgramData)
}

pub fn program_files() -> PathBuf {
    folder(&FOLDERID_ProgramFiles)
}

pub fn system32() -> PathBuf {
    let mut buf = [0u16; 260];
    let n = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
    String::from_utf16_lossy(&buf[..n.min(buf.len())]).into()
}

pub fn language() -> &'static str {
    match unsafe { GetUserDefaultUILanguage() } & 0x3FF {
        0x19 => "ru",
        0x18 => "ro",
        _ => "en",
    }
}

/// Без окна консоли.
pub fn quiet(command: &mut Command) -> &mut Command {
    command.creation_flags(0x0800_0000)
}

pub fn elevated() -> bool {
    unsafe { IsUserAnAdmin() }.as_bool()
}

pub fn user() -> String {
    std::env::var("USERNAME").unwrap_or_default()
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Запускает файл через оболочку: `verb` "runas" просит права администратора. Отдаёт код завершения.
fn shell(verb: PCWSTR, file: &Path, args: &str, wait: bool) -> Res<u32> {
    let (file, args) = (HSTRING::from(file.as_os_str()), HSTRING::from(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verb,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return Err(if e.code() == ERROR_CANCELLED.to_hresult() {
                tr((
                    "права администратора не даны",
                    "administrator rights were refused",
                    "drepturile de administrator au fost refuzate",
                ))
                .into()
            } else {
                err(e)
            });
        }
        let mut code = 0;
        if !info.hProcess.is_invalid() {
            if wait {
                WaitForSingleObject(info.hProcess, INFINITE);
                let _ = GetExitCodeProcess(info.hProcess, &mut code);
            }
            let _ = CloseHandle(info.hProcess);
        }
        Ok(code)
    }
}

/// Этот же загрузчик с правами администратора; ждёт, пока он закончит.
pub fn run_elevated(args: &str) -> Res<u32> {
    shell(
        w!("runas"),
        &std::env::current_exe().map_err(err)?,
        args,
        true,
    )
}

/// Открывает установщик WinRust. Права он просит сам.
pub fn open(file: &Path) -> Res<()> {
    shell(PCWSTR::null(), file, "", false).map(|_| ())
}

/// Запускает программу и ждёт. Код завершения и всё, что она написала.
fn output(command: &mut Command) -> Res<(i32, String)> {
    let out = quiet(command)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(err)?;
    let text = [&out.stdout, &out.stderr]
        .map(|b| String::from_utf8_lossy(b).trim().to_string())
        .join("\n");
    Ok((out.status.code().unwrap_or(-1), text.trim().to_string()))
}

pub fn powershell(file: &Path, text: &str, restore: bool) -> Res<()> {
    std::fs::create_dir_all(file.parent().unwrap()).map_err(err)?;
    std::fs::write(file, text).map_err(err)?;
    let mut command = Command::new(system32().join(r"WindowsPowerShell\v1.0\powershell.exe"));
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(file);
    // Путь модулей от PowerShell 7 ломает старый PowerShell
    command.env_remove("PSModulePath");
    if restore {
        command.arg("-Restore");
    }
    let (code, said) = output(&mut command)?;
    if code == 0 {
        Ok(())
    } else {
        Err(said.lines().next().unwrap_or("PowerShell").to_string())
    }
}

/// clay-icons: true, если поменялось всё; false, если что-то не вышло.
pub fn icons(exe: &Path, args: &[&str]) -> Res<bool> {
    match output(Command::new(exe).args(args))? {
        (0, _) => Ok(true),
        (1, _) => Ok(false),
        (code, said) => Err(format!("clay-icons {}: {code} {said}", args.join(" "))),
    }
}

// ---- Реестр: прежние значения лежат в файле строками «куст, раздел, имя, что было»

#[derive(Clone, PartialEq, Debug)]
enum Value {
    None,
    Dword(u32),
    Text(String),
}

struct Spot {
    machine: bool,
    key: String,
    name: String,
}

impl Spot {
    fn root(&self) -> RegKey {
        RegKey::predef(if self.machine {
            HKEY_LOCAL_MACHINE
        } else {
            HKEY_CURRENT_USER
        })
    }

    fn read(&self) -> Value {
        let Ok(key) = self.root().open_subkey(&self.key) else {
            return Value::None;
        };
        if let Ok(v) = key.get_value::<u32, _>(&self.name) {
            return Value::Dword(v);
        }
        key.get_value::<String, _>(&self.name)
            .map_or(Value::None, Value::Text)
    }

    fn write(&self, value: &Value) -> Res<()> {
        let (key, _) = self
            .root()
            .create_subkey(&self.key)
            .map_err(|e| format!("{}: {e}", self.key))?;
        match value {
            Value::Dword(v) => key.set_value(&self.name, v),
            Value::Text(v) => key.set_value(&self.name, v),
            Value::None => match key.delete_value(&self.name) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                r => r,
            },
        }
        .map_err(|e| format!("{}: {e}", self.key))
    }
}

fn line(s: &Spot, v: &Value) -> String {
    let (kind, value) = match v {
        Value::None => ("none", String::new()),
        Value::Dword(v) => ("dword", v.to_string()),
        Value::Text(v) => ("text", v.clone()),
    };
    format!(
        "{}\t{}\t{}\t{kind}\t{value}\n",
        if s.machine { "HKLM" } else { "HKCU" },
        s.key,
        s.name
    )
}

fn parse(line: &str) -> Option<(Spot, Value)> {
    let mut p = line.splitn(5, '\t');
    let spot = Spot {
        machine: p.next()? == "HKLM",
        key: p.next()?.into(),
        name: p.next()?.into(),
    };
    let value = match (p.next()?, p.next()?) {
        ("dword", v) => Value::Dword(v.parse().ok()?),
        ("text", v) => Value::Text(v.into()),
        _ => Value::None,
    };
    Some((spot, value))
}

/// Записывает значения; прежние один раз остаются в файле.
fn set_all(file: &Path, all: &[(Spot, Value)]) -> Res<()> {
    if !file.is_file() {
        std::fs::create_dir_all(file.parent().unwrap()).map_err(err)?;
        std::fs::write(
            file,
            all.iter()
                .map(|(s, _)| line(s, &s.read()))
                .collect::<String>(),
        )
        .map_err(err)?;
    }
    all.iter().try_for_each(|(s, v)| s.write(v))
}

fn restore_all(file: &Path) -> Res<()> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Ok(());
    };
    text.lines()
        .filter_map(parse)
        .try_for_each(|(s, v)| s.write(&v))?;
    std::fs::remove_file(file).map_err(err)
}

const LAYERS: &str = r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";

fn folders_mark() -> PathBuf {
    crate::parts::home().join("loader").join("folders.txt")
}

pub fn folders_on() -> bool {
    folders_mark().is_file()
}

/// Флаг «запускать от администратора» не даёт этим программам стартовать из своих задач.
fn without_admin_flag(text: &str) -> Value {
    let rest: Vec<&str> = text
        .split_whitespace()
        .filter(|w| *w != "RUNASADMIN")
        .collect();
    if rest.iter().all(|w| *w == "~") {
        Value::None
    } else {
        Value::Text(rest.join(" "))
    }
}

/// Какие переключатели нужны, чтобы папки открывал WinRust.
/// При ReplaceExplorer=1 (так ставит сам WinRust) папки уже его, а рабочий стол рисует он же. NativeDesktop
/// отдал бы стол Проводнику, но на ходу это не работает: до следующего входа экран остался бы чёрным.
fn folder_switches(replace: bool, native: bool) -> Vec<&'static str> {
    match (replace, native) {
        (true, _) => vec![],
        (false, true) => vec!["ReplaceExplorer"],
        (false, false) => vec!["NativeDesktop", "ReplaceExplorer"],
    }
}

pub fn set_folders() -> Res<()> {
    let spot = |name: &str| Spot {
        machine: false,
        key: r"Software\rs-shell".into(),
        name: name.into(),
    };
    let is_on = |name: &str| matches!(spot(name).read(), Value::Dword(1));
    let mut all: Vec<_> = folder_switches(is_on("ReplaceExplorer"), is_on("NativeDesktop"))
        .into_iter()
        .map(|name| (spot(name), Value::Dword(1)))
        .collect();
    for exe in [
        r"rust-explorer\rs-shell.exe",
        r"rust-explorer\rust-explorer.exe",
        r"rtaskmgr\rtaskmgr-win32.exe",
    ] {
        let name = program_files().join(exe).to_string_lossy().into_owned();
        let flag = Spot {
            machine: false,
            key: LAYERS.into(),
            name,
        };
        if let Value::Text(t) = flag.read()
            && t.split_whitespace().any(|w| w == "RUNASADMIN")
        {
            let clean = without_admin_flag(&t);
            all.push((flag, clean));
        }
    }
    set_all(&folders_mark(), &all)
}

pub fn restore_folders() -> Res<()> {
    restore_all(&folders_mark())
}

/// Обновление WinRust сначала спрашивает, а не заменяет программы молча.
pub fn ask_before_updates(file: &Path) -> Res<()> {
    let key = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust".to_string();
    set_all(
        file,
        &[(
            Spot {
                machine: true,
                key,
                name: "AutoUpdateNotifyOnly".into(),
            },
            Value::Dword(1),
        )],
    )
}

pub fn restore_updates(file: &Path) -> Res<()> {
    restore_all(file)
}

/// WinRust сам перезапускает свои программы, у которых сменился файл.
pub fn restart_winrust() -> bool {
    let exe = program_files().join(r"WinRust\WinRust.exe");
    let Ok(mut child) = quiet(Command::new(exe).args(["autoupdate", "restart", "all"])).spawn()
    else {
        return false;
    };
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(200)),
            Err(_) => return false,
        }
    }
    false
}

/// Окна WinRust перечитывают вид и настройки панели.
pub fn look_changed() {
    for name in [w!("WinRustStyleChanged"), w!("WinRustReloadBarOpts")] {
        unsafe {
            let message = RegisterWindowMessageW(name);
            let _ = PostMessageW(Some(HWND(HWND_BROADCAST.0)), message, WPARAM(0), LPARAM(0));
        }
    }
}

fn show_wallpaper(path: &str) -> Res<()> {
    let path = HSTRING::from(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(path.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(err)
}

fn desktop(name: &str) -> Spot {
    Spot {
        machine: false,
        key: r"Control Panel\Desktop".into(),
        name: name.into(),
    }
}

pub fn set_wallpaper(picture: &Path, file: &Path) -> Res<()> {
    let path = picture.to_string_lossy().into_owned();
    let text = |s: &str| Value::Text(s.into());
    set_all(
        file,
        &[
            (desktop("Wallpaper"), text(&path)),
            (desktop("WallpaperStyle"), text("10")),
            (desktop("TileWallpaper"), text("0")),
        ],
    )?;
    show_wallpaper(&path)
}

pub fn restore_wallpaper(file: &Path) -> Res<()> {
    restore_all(file)?;
    match desktop("Wallpaper").read() {
        Value::Text(path) => show_wallpaper(&path),
        _ => show_wallpaper(""),
    }
}

// ---- Процессы и ярлыки

fn processes(exe: &str) -> Vec<(u32, PathBuf)> {
    let mut all = Vec::new();
    unsafe {
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return all;
        };
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(shot, &mut e).is_ok();
        while more {
            let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            if String::from_utf16_lossy(&e.szExeFile[..end]).eq_ignore_ascii_case(exe)
                && let Some(path) = path_of(e.th32ProcessID)
            {
                all.push((e.th32ProcessID, path));
            }
            more = Process32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}

fn path_of(pid: u32) -> Option<PathBuf> {
    unsafe {
        let process: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut n = buf.len() as u32;
        let done = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut n,
        );
        let _ = CloseHandle(process);
        done.ok()?;
        Some(String::from_utf16_lossy(&buf[..n as usize]).into())
    }
}

/// Откуда работает программа с таким именем файла.
pub fn running(exe: &str) -> Vec<PathBuf> {
    processes(exe).into_iter().map(|p| p.1).collect()
}

pub fn close(exe: &str, path: &Path) {
    let wanted = path.to_string_lossy().to_lowercase();
    for (pid, _) in processes(exe)
        .into_iter()
        .filter(|p| p.1.to_string_lossy().to_lowercase() == wanted)
    {
        unsafe {
            if let Ok(process) = OpenProcess(
                PROCESS_TERMINATE | windows::Win32::System::Threading::PROCESS_SYNCHRONIZE,
                false,
                pid,
            ) {
                let _ = TerminateProcess(process, 0);
                WaitForSingleObject(process, 5000);
                let _ = CloseHandle(process);
            }
        }
    }
}

fn link(name: &str) -> PathBuf {
    folder(&FOLDERID_Programs).join(format!("{name}.lnk"))
}

/// Ярлык в «Пуске». Чужой с тем же именем остаётся.
pub fn start_link(name: &str, exe: &Path) -> Res<()> {
    let to = link(name);
    if to.is_file() {
        return Ok(());
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let l: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(err)?;
        l.SetPath(&HSTRING::from(exe.as_os_str())).map_err(err)?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap().as_os_str()))
            .map_err(err)?;
        l.cast::<IPersistFile>()
            .and_then(|f| f.Save(&HSTRING::from(to.as_os_str()), true))
            .map_err(err)
    }
}

pub fn remove_start_link(name: &str) {
    let _ = std::fs::remove_file(link(name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desktop_never_changes_hands() {
        assert!(folder_switches(true, false).is_empty()); // стол рисует WinRust
        assert!(folder_switches(true, true).is_empty());
        assert_eq!(folder_switches(false, true), ["ReplaceExplorer"]);
        assert_eq!(
            folder_switches(false, false),
            ["NativeDesktop", "ReplaceExplorer"]
        );
    }

    #[test]
    fn only_the_admin_flag_goes() {
        assert_eq!(without_admin_flag("~ RUNASADMIN"), Value::None);
        assert_eq!(
            without_admin_flag("~ RUNASADMIN HIGHDPIAWARE"),
            Value::Text("~ HIGHDPIAWARE".into())
        );
    }

    #[test]
    fn registry_values_come_back() {
        let file = std::env::temp_dir().join(format!("clay-reg-{}.txt", std::process::id()));
        let key = format!(r"Software\clay-test-{}", std::process::id());
        let spot = |name: &str| Spot {
            machine: false,
            key: key.clone(),
            name: name.into(),
        };
        spot("number").write(&Value::Dword(7)).unwrap();
        spot("text").write(&Value::Text("a\tb".into())).unwrap();
        let new = || {
            [
                (spot("number"), Value::Text("x".into())),
                (spot("text"), Value::None),
                (spot("none"), Value::Dword(1)),
            ]
        };
        set_all(&file, &new()).unwrap();
        set_all(&file, &new()).unwrap();
        assert_eq!(
            (spot("number").read(), spot("text").read()),
            (Value::Text("x".into()), Value::None)
        );
        restore_all(&file).unwrap();
        assert_eq!(
            (
                spot("number").read(),
                spot("text").read(),
                spot("none").read()
            ),
            (Value::Dword(7), Value::Text("a\tb".into()), Value::None)
        );
        assert!(!file.exists());
        RegKey::predef(HKEY_CURRENT_USER)
            .delete_subkey_all(&key)
            .unwrap();
    }
}
