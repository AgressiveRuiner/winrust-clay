//! Прежние файлы. Перед первой заменой файл копируется сюда, повторная установка копию не трогает.
//! Возврат кладёт копию назад, только если на месте всё ещё лежит наш файл: то, что пришло позже
//! (обновление WinRust, правка руками), остаётся.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Res;
use crate::files::{sum, sum_of};

pub struct Keep {
    dir: PathBuf,
}

/// Что стоит на месте файла и чем оно было раньше.
#[derive(Clone)]
struct Entry {
    path: PathBuf,
    /// Сумма нашего файла.
    ours: String,
    /// Имя копии; пусто, если раньше файла не было.
    copy: String,
}

fn fail(path: &Path) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn beside(path: &Path, end: &str) -> PathBuf {
    PathBuf::from(format!("{}.{end}", path.display()))
}

/// Работающую программу нельзя перезаписать, но можно переименовать. Новый файл встаёт на место одним шагом.
pub fn swap(path: &Path, bytes: &[u8]) -> Res<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(fail(dir))?;
    }
    let new = beside(path, "new");
    fs::write(&new, bytes).map_err(fail(&new))?;
    let old = aside(path)?;
    if let Err(e) = fs::rename(&new, path) {
        if let Some(old) = &old {
            let _ = fs::rename(old, path);
        }
        let _ = fs::remove_file(&new);
        return Err(fail(path)(e));
    }
    if let Some(old) = old {
        let _ = fs::remove_file(old); // не выйдет, пока программа работает: WinRust убирает такие сам
    }
    Ok(())
}

/// Отодвигает файл в сторону. None, если файла нет.
fn aside(path: &Path) -> Res<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let free = (0..100)
        .map(|n| {
            if n == 0 {
                "old".into()
            } else {
                format!("old{n}")
            }
        })
        .map(|e| beside(path, &e));
    for old in free {
        let _ = fs::remove_file(&old);
        if !old.exists() {
            return fs::rename(path, &old)
                .map(|()| Some(old))
                .map_err(fail(path));
        }
    }
    Err(format!("{}: .old", path.display()))
}

pub fn remove(path: &Path) -> Res<()> {
    if let Some(old) = aside(path)? {
        let _ = fs::remove_file(old);
    }
    Ok(())
}

impl Keep {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn index(&self) -> PathBuf {
        self.dir.join("index.tsv")
    }

    fn read(&self) -> Vec<Entry> {
        let text = fs::read_to_string(self.index()).unwrap_or_default();
        text.lines()
            .filter_map(|l| {
                let mut p = l.split('\t');
                Some(Entry {
                    path: p.next()?.into(),
                    ours: p.next()?.into(),
                    copy: p.next()?.into(),
                })
            })
            .collect()
    }

    fn write(&self, all: &[Entry]) -> Res<()> {
        if all.is_empty() {
            let _ = fs::remove_file(self.index());
            return Ok(());
        }
        fs::create_dir_all(&self.dir).map_err(fail(&self.dir))?;
        let text: String = all
            .iter()
            .map(|e| format!("{}\t{}\t{}\n", e.path.display(), e.ours, e.copy))
            .collect();
        let new = self.dir.join("index.new");
        fs::write(&new, text).map_err(fail(&new))?;
        fs::rename(&new, self.index()).map_err(fail(&new))
    }

    pub fn holds(&self, path: &Path) -> bool {
        self.read().iter().any(|e| e.path == path)
    }

    pub fn is_empty(&self) -> bool {
        self.read().is_empty()
    }

    /// Прежнее содержимое файла, если он был.
    #[cfg(test)]
    pub fn before(&self, path: &Path) -> Option<Vec<u8>> {
        let e = self
            .read()
            .into_iter()
            .find(|e| e.path == path && !e.copy.is_empty())?;
        fs::read(self.dir.join(e.copy)).ok()
    }

    /// Ставит все файлы или ни одного.
    pub fn put(&self, files: &[(PathBuf, Vec<u8>)]) -> Res<()> {
        let first = self.read();
        let mut all = first.clone();
        let mut undo = Vec::new();
        let mut run = || -> Res<()> {
            for (path, bytes) in files {
                let now = fs::read(path).ok();
                let sha = sum(bytes);
                let known = all.iter().position(|e| &e.path == path);
                let stale =
                    known.is_none_or(|i| now.as_deref().map(sum).as_ref() != Some(&all[i].ours));
                if stale && now.as_deref() != Some(bytes) {
                    // На месте чужой файл: это и есть «как было»
                    let copy = match &now {
                        None => String::new(),
                        Some(b) => {
                            let copy = sum(b);
                            fs::create_dir_all(&self.dir).map_err(fail(&self.dir))?;
                            fs::write(self.dir.join(&copy), b).map_err(fail(&self.dir))?;
                            copy
                        }
                    };
                    let entry = Entry {
                        path: path.clone(),
                        ours: sha,
                        copy,
                    };
                    match known {
                        Some(i) => all[i] = entry,
                        None => all.push(entry),
                    }
                } else if let Some(i) = known {
                    all[i].ours = sha;
                }
                // Сначала запись о прежнем файле, потом замена
                self.write(&all)?;
                if now.as_deref() != Some(bytes) {
                    swap(path, bytes)?;
                    undo.push((path.clone(), now));
                }
            }
            Ok(())
        };
        let done = run();
        if done.is_err() {
            let back = undo.into_iter().rev().all(|(path, was)| match was {
                Some(b) => swap(&path, &b).is_ok(),
                None => remove(&path).is_ok(),
            });
            if back {
                let _ = self.write(&first);
            }
        }
        done
    }

    /// Возвращает прежние файлы. Отдаёт пути, которые пришлось оставить: там уже не наш файл.
    pub fn restore(&self) -> Res<Vec<PathBuf>> {
        let mut all = self.read();
        let mut left = Vec::new();
        while let Some(e) = all.last() {
            if sum_of(&e.path).as_ref() != Some(&e.ours) {
                left.push(e.path.clone());
            } else if e.copy.is_empty() {
                remove(&e.path)?;
            } else {
                let copy = self.dir.join(&e.copy);
                swap(&e.path, &fs::read(&copy).map_err(fail(&copy))?)?;
            }
            all.pop();
            self.write(&all)?;
        }
        let _ = fs::remove_dir_all(&self.dir);
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> (PathBuf, Keep) {
        let dir = std::env::temp_dir().join(format!("clay-keep-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let keep = Keep::new(dir.join("before"));
        (dir, keep)
    }

    #[test]
    fn old_files_come_back_and_new_ones_go() {
        let (dir, keep) = place("round");
        let (a, b) = (dir.join("a"), dir.join("b"));
        fs::write(&a, "old").unwrap();
        keep.put(&[(a.clone(), b"one".into()), (b.clone(), b"one".into())])
            .unwrap();
        keep.put(&[(a.clone(), b"two".into()), (b.clone(), b"two".into())])
            .unwrap();
        assert_eq!(
            (fs::read(&a).unwrap(), keep.before(&a), keep.before(&b)),
            (b"two".into(), Some(b"old".into()), None)
        );
        assert!(keep.restore().unwrap().is_empty());
        assert_eq!(
            (fs::read(&a).unwrap(), b.exists(), keep.is_empty()),
            (b"old".to_vec(), false, true)
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_came_later_stays() {
        let (dir, keep) = place("later");
        let a = dir.join("a");
        fs::write(&a, "old").unwrap();
        keep.put(&[(a.clone(), b"ours".into())]).unwrap();
        fs::write(&a, "update").unwrap();
        assert_eq!(keep.restore().unwrap(), std::slice::from_ref(&a));
        assert_eq!(fs::read(&a).unwrap(), b"update");
        // после обновления «как было» уже оно
        keep.put(&[(a.clone(), b"ours".into())]).unwrap();
        fs::write(&a, "update 2").unwrap();
        keep.put(&[(a.clone(), b"ours".into())]).unwrap();
        keep.restore().unwrap();
        assert_eq!(fs::read(&a).unwrap(), b"update 2");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_file_that_already_is_ours_needs_no_return() {
        let (dir, keep) = place("same");
        let a = dir.join("a");
        fs::write(&a, "ours").unwrap();
        keep.put(&[(a.clone(), b"ours".into())]).unwrap();
        assert!(keep.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failure_puts_everything_back() {
        let (dir, keep) = place("fail");
        let a = dir.join("a");
        fs::write(&a, "old").unwrap();
        // родитель второго файла занят обычным файлом
        assert!(
            keep.put(&[(a.clone(), b"new".into()), (a.join("x"), b"new".into())])
                .is_err()
        );
        assert_eq!(
            (fs::read(&a).unwrap(), keep.is_empty()),
            (b"old".to_vec(), true)
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
