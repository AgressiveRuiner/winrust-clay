//! Ход установки или возврата: скачать, поставить по порядку, собрать итог по каждой части.

use std::path::{Path, PathBuf};

use crate::files::{self, find};
use crate::i18n::{self, Text, tr};
use crate::parts::{self, ALL, Part};
use crate::{Res, sys};

#[derive(Clone, Debug)]
pub enum Outcome {
    Done(Option<String>),
    Failed(String),
}

/// Что показать во время работы.
pub enum Event {
    /// Надпись и доля скачанного, если идёт скачивание.
    Now(String, Option<f32>),
    Part(Part, Outcome),
}

const DOWNLOAD: Text = ("Скачиваю", "Downloading", "Se descarcă");
const INSTALL: Text = ("Ставлю", "Installing", "Se instalează");
const RESTORE: Text = ("Возвращаю", "Restoring", "Se restaurează");

fn outcome(done: Res<Option<Text>>) -> Outcome {
    match done {
        Ok(note) => Outcome::Done(note.map(|t| tr(t).to_string())),
        Err(e) => Outcome::Failed(e),
    }
}

fn downloads() -> PathBuf {
    parts::home()
        .join("loader")
        .join("files")
        .join(env!("CARGO_PKG_VERSION"))
}

pub fn run(install: bool, chosen: &[Part], from: Option<&Path>, tell: &dyn Fn(Event)) {
    // Возврат идёт с конца
    let mut order: Vec<Part> = ALL.into_iter().filter(|p| chosen.contains(p)).collect();
    if !install {
        order.reverse();
    }
    let dir = downloads();
    let ready: Vec<Part> = order
        .into_iter()
        .filter(|p| !install || download(*p, &dir, from, tell))
        .collect();
    let mut admin_done = false;
    for part in &ready {
        let verb = tr(if install { INSTALL } else { RESTORE });
        tell(Event::Now(format!("{verb}: {}", tr(part.text().0)), None));
        if !part.admin() || sys::elevated() {
            tell(Event::Part(*part, one(install, *part, &dir)));
        } else if !admin_done {
            // Все части с правами администратора за один запрос
            admin_done = true;
            let group: Vec<Part> = ready.iter().copied().filter(|p| p.admin()).collect();
            for (part, outcome) in elevated(install, &group, &dir) {
                tell(Event::Part(part, outcome));
            }
        }
    }
}

fn one(install: bool, part: Part, dir: &Path) -> Outcome {
    outcome(if install {
        part.install(dir)
    } else {
        part.restore()
    })
}

fn download(part: Part, dir: &Path, from: Option<&Path>, tell: &dyn Fn(Event)) -> bool {
    for name in part.needs() {
        let say = |p| tell(Event::Now(format!("{}: {name}", tr(DOWNLOAD)), Some(p)));
        say(0.0);
        if let Err(e) = find(name).and_then(|f| files::fetch(f, dir, from, &say)) {
            tell(Event::Part(part, Outcome::Failed(e)));
            return false;
        }
    }
    true
}

/// Официальный WinRust 0.9.0: скачать, сверить сумму, открыть его установщик.
pub fn winrust(tell: &dyn Fn(Event)) -> Res<()> {
    let say = |p| {
        tell(Event::Now(
            format!("{}: WinRust 0.9.0", tr(DOWNLOAD)),
            Some(p),
        ))
    };
    let exe = files::fetch(files::WINRUST, &downloads(), None, &say)?;
    sys::open(&exe)
}

// ---- Часть с правами администратора: этот же файл, запущенный через запрос Windows

/// Итоги лежат в папке администратора: обычная программа их не подменит.
fn result_file() -> PathBuf {
    sys::program_files().join("WinRust Clay").join("result.tsv")
}

fn elevated(install: bool, group: &[Part], dir: &Path) -> Vec<(Part, Outcome)> {
    let keys = group.iter().map(|p| p.key()).collect::<Vec<_>>().join(",");
    let id = std::process::id();
    let verb = if install { "install" } else { "restore" };
    let args = format!(
        "--admin {verb} {keys} {id} {} \"{}\" \"{}\"",
        i18n::code(),
        sys::user(),
        dir.display()
    );
    let all = |text: String| {
        group
            .iter()
            .map(|p| (*p, Outcome::Failed(text.clone())))
            .collect()
    };
    if let Err(e) = sys::run_elevated(&args) {
        return all(e);
    }
    let text = std::fs::read_to_string(result_file()).unwrap_or_default();
    let mut lines = text.lines();
    if lines.next() != Some(id.to_string().as_str()) {
        return all(tr((
            "установка прервалась",
            "the installation was cut short",
            "instalarea s-a întrerupt",
        ))
        .into());
    }
    let found: Vec<(Part, Outcome)> = lines.filter_map(read_line).collect();
    let lost = || Outcome::Failed(tr(("нет ответа", "no answer", "fără răspuns")).into());
    group
        .iter()
        .map(|p| {
            (
                *p,
                found
                    .iter()
                    .find(|f| f.0 == *p)
                    .map_or_else(lost, |f| f.1.clone()),
            )
        })
        .collect()
}

fn line(part: Part, outcome: &Outcome) -> String {
    let (kind, text) = match outcome {
        Outcome::Done(note) => ("ok", note.clone().unwrap_or_default()),
        Outcome::Failed(e) => ("error", e.clone()),
    };
    format!(
        "{}\t{kind}\t{}\n",
        part.key(),
        text.replace(['\r', '\n'], " ")
    )
}

fn read_line(line: &str) -> Option<(Part, Outcome)> {
    let mut p = line.splitn(3, '\t');
    let (part, kind, text) = (Part::from_key(p.next()?)?, p.next()?, p.next()?.to_string());
    let outcome = if kind == "ok" {
        Outcome::Done(Some(text).filter(|t| !t.is_empty()))
    } else {
        Outcome::Failed(text)
    };
    Some((part, outcome))
}

/// Аргументы после `--admin`.
pub fn admin(args: &[String]) -> Res<()> {
    let [verb, keys, id, lang, user, dir] = args else {
        return Err("--admin".into());
    };
    i18n::set(lang);
    let install = verb == "install";
    let mut text = format!("{id}\n");
    for part in keys.split(',').filter_map(Part::from_key) {
        // Значки пишутся и в настройки человека: чужая учётная запись поменяла бы их не тому
        let outcome = if part == Part::SystemIcons && !sys::user().eq_ignore_ascii_case(user) {
            Outcome::Failed(
                tr((
                    "нужно подтвердить под своей учётной записью",
                    "confirm with your own account",
                    "confirmați cu propriul cont",
                ))
                .into(),
            )
        } else {
            one(install, part, Path::new(dir))
        };
        text += &line(part, &outcome);
    }
    let file = result_file();
    std::fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_survive_the_way_back() {
        let read = |o: Outcome| {
            read_line(line(Part::Programs, &o).trim_end_matches('\n'))
                .map(|r| format!("{r:?}"))
                .unwrap()
        };
        assert_eq!(read(Outcome::Done(None)), "(Programs, Done(None))");
        assert_eq!(
            read(Outcome::Failed("a\nb".into())),
            "(Programs, Failed(\"a b\"))"
        );
    }
}
