//! Файлы выпуска: список с суммами, скачивание и проверка.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::i18n::tr;
use crate::{Res, sys};

const LIST: &str = include_str!(concat!(env!("OUT_DIR"), "/files.txt"));
const RELEASES: &str = "https://github.com/AgressiveRuiner/winrust-clay/releases/download";

/// Настоящий WinRust 0.9.0 со страницы его авторов.
pub const WINRUST: File<'static> = File {
    name: "WinRust.exe",
    size: 49_447_424,
    sha: "4fe374a3b960cc1a7d1cdcf80cecb418960c457b2ee693be333e57c7cb8ec55d",
};
const WINRUST_URL: &str = "https://github.com/HuhDept/WinRust/releases/download/v0.9.0/WinRust.exe";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct File<'a> {
    pub name: &'a str,
    pub size: u64,
    pub sha: &'a str,
}

/// Строка списка: сумма, размер и имя через пробел.
fn parse(text: &str) -> impl Iterator<Item = File<'_>> {
    text.lines().filter_map(|line| {
        let mut parts = line.splitn(3, ' ');
        let sha = parts
            .next()
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))?;
        let size = parts.next()?.parse().ok()?;
        let name = parts.next()?.trim();
        // Имя попадает в путь и в адрес
        let plain = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
        plain.then_some(File { name, size, sha })
    })
}

pub fn find(name: &str) -> Res<File<'static>> {
    parse(LIST).find(|f| f.name == name).ok_or_else(|| {
        let text = tr((
            "в этой сборке загрузчика нет файла",
            "this build of the installer has no file",
            "această versiune nu conține fișierul",
        ));
        format!("{text} {name}")
    })
}

pub fn sum(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Сумма файла на диске; None, если файла нет.
pub fn sum_of(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| sum(&b))
}

/// Читает файл и отдаёт его, только если сумма та самая.
pub fn verified(path: &Path, file: File) -> Res<Vec<u8>> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if sum(&bytes) == file.sha {
        return Ok(bytes);
    }
    let text = tr((
        "файл не совпал с контрольной суммой, не ставлю",
        "the file does not match its checksum, not installed",
        "fișierul nu corespunde sumei de control, nu se instalează",
    ));
    Err(format!("{}: {text}", file.name))
}

/// Кладёт файл в папку загрузок. `from` вместо интернета: папка с готовыми файлами.
pub fn fetch(file: File, dir: &Path, from: Option<&Path>, progress: &dyn Fn(f32)) -> Res<PathBuf> {
    let to = dir.join(file.name);
    if verified(&to, file).is_ok() {
        return Ok(to);
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if let Some(from) = from.filter(|_| file != WINRUST) {
        std::fs::copy(from.join(file.name), &to).map_err(|e| format!("{}: {e}", file.name))?;
    } else {
        let url = if file == WINRUST {
            WINRUST_URL.to_string()
        } else {
            format!("{RELEASES}/v{}/{}", env!("CARGO_PKG_VERSION"), file.name)
        };
        let part = dir.join(format!("{}.part", file.name));
        let _ = std::fs::remove_file(&part);
        download(&url, &part, file.size, progress).map_err(|e| format!("{}: {e}", file.name))?;
        std::fs::rename(&part, &to).map_err(|e| e.to_string())?;
    }
    verified(&to, file).inspect_err(|_| drop(std::fs::remove_file(&to)))?;
    Ok(to)
}

fn download(url: &str, to: &Path, size: u64, progress: &dyn Fn(f32)) -> Res<()> {
    let mut command = Command::new(sys::system32().join("curl.exe"));
    // -q: чужой .curlrc не должен менять, откуда и как качаем
    command.args([
        "-q",
        "-fsSL",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--retry",
        "3",
        "--connect-timeout",
        "20",
    ]);
    command
        .args(["--speed-limit", "1000", "--speed-time", "60", "-o"])
        .arg(to)
        .arg(url);
    let mut child = sys::quiet(&mut command)
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        let have = std::fs::metadata(to).map_or(0, |m| m.len());
        progress((have as f32 / size.max(1) as f32).min(1.0));
        std::thread::sleep(std::time::Duration::from_millis(150));
    };
    if status.success() {
        return Ok(());
    }
    let mut text = String::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = std::io::Read::read_to_string(&mut e, &mut text);
    }
    let failed = tr(("не скачалось", "download failed", "descărcarea a eșuat"));
    Err(format!("{failed}. {}", text.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_with_a_whole_sum_are_taken() {
        let sha = "a".repeat(64);
        let text = format!("{sha} 5 topbar.exe\n{sha} 5 ..\\x.exe\nabc 5 y.exe\n{sha} z.exe\n");
        assert_eq!(
            parse(&text).collect::<Vec<_>>(),
            [File {
                name: "topbar.exe",
                size: 5,
                sha: &sha
            }]
        );
    }

    #[test]
    fn a_changed_file_is_refused() {
        let path = std::env::temp_dir().join(format!("clay-sum-{}", std::process::id()));
        std::fs::write(&path, "abc").unwrap();
        let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let good = File {
            name: "x",
            size: 3,
            sha,
        };
        assert_eq!(verified(&path, good).unwrap(), b"abc");
        std::fs::write(&path, "abd").unwrap();
        assert!(verified(&path, good).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
