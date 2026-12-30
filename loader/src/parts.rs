//! Что умеет загрузчик: список частей, их состояние, установка и возврат.

use std::path::{Path, PathBuf};

use crate::files::{self, File, find, sum_of, verified};
use crate::i18n::{Text, tr};
use crate::keep::Keep;
use crate::{Res, sys};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    Programs,
    Look,
    Folders,
    Windows,
    SystemIcons,
    DesktopIcons,
    Wallpaper,
    Terminal,
    ClipCopilot,
    TextCopilot,
    ClayPanel,
    Leveler,
    SharkPult,
}

pub use Part::*;

/// Порядок установки. Папки раньше программ: перезапуск программ сразу подхватит настройку.
pub const ALL: [Part; 13] = [
    Folders,
    Programs,
    Look,
    Windows,
    SystemIcons,
    DesktopIcons,
    Wallpaper,
    Terminal,
    ClipCopilot,
    TextCopilot,
    ClayPanel,
    Leveler,
    SharkPult,
];

/// Как части стоят в окне.
pub const GROUPS: [(Text, &[Part]); 3] = [
    (
        ("WinRust", "WinRust", "WinRust"),
        &[Programs, Look, Folders],
    ),
    (
        ("Windows", "Windows", "Windows"),
        &[Windows, SystemIcons, DesktopIcons, Wallpaper, Terminal],
    ),
    (
        ("Программы", "Programs", "Programe"),
        &[ClipCopilot, TextCopilot, ClayPanel, Leveler, SharkPult],
    ),
];

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    Off,
    On,
    /// Стоит, но не то, что несёт этот загрузчик.
    Old,
    /// Поставить нельзя, и почему.
    No(String),
}

/// Программа WinRust: файл выпуска и места, где она может стоять.
const PATCHED: [(&str, &[&str]); 6] = [
    ("topbar.exe", &["topbar/topbar.exe"]),
    (
        "rust-explorer.exe",
        &[
            "rust-explorer/rust-explorer.exe",
            "winrust-files/rs-files.exe",
        ],
    ),
    ("rs-shell.exe", &["rust-explorer/rs-shell.exe"]),
    ("rs-launcher.exe", &["rs-search/rs-launcher.exe"]),
    ("rust-settings.exe", &["rust-settings/rust-settings.exe"]),
    ("wintools.exe", &["wintools/wintools.exe"]),
];

const ICONS: &str = "clay-icons.exe";
const PICTURE: &str = "plasty-4k.png";
const WINDOWS_PS1: &str = include_str!("../../windows.ps1");
const APPS_PS1: &str = include_str!("../../apps/apps.ps1");
const LOOKS: &str = include_str!("../../clay.txt");
/// Вид, который включается: плавающий док, как у автора.
const LOOK: &str = "Глина, плавающий док";

impl Part {
    pub fn key(self) -> &'static str {
        match self {
            Programs => "programs",
            Look => "look",
            Folders => "folders",
            Windows => "windows",
            SystemIcons => "system-icons",
            DesktopIcons => "desktop-icons",
            Wallpaper => "wallpaper",
            Terminal => "terminal",
            ClipCopilot => "clipcopilot",
            TextCopilot => "textcopilot",
            ClayPanel => "claypanel",
            Leveler => "leveler",
            SharkPult => "sharkpult",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        ALL.into_iter().find(|p| p.key() == key)
    }

    /// Название и пояснение.
    pub fn text(self) -> (Text, Text) {
        match self {
            Programs => (
                (
                    "Доработанные программы",
                    "Improved programs",
                    "Programe îmbunătățite",
                ),
                (
                    "Панель во всю ширину, буфер и PS5 Upload в острове, диспетчер устройств с поиском, новые поля поиска",
                    "Full-width bar, clipboard and PS5 Upload in the island, Device Manager with a search, new search fields",
                    "Bară pe toată lățimea, clipboard și PS5 Upload în insulă, Manager dispozitive cu căutare, câmpuri noi",
                ),
            ),
            Look => (
                (
                    "Тема «Глина» для панели",
                    "Clay look for the bar",
                    "Tema „Argilă” pentru bară",
                ),
                (
                    "Плавающий док, ровные плитки значков, динамический остров",
                    "Floating dock, equal icon tiles, dynamic island",
                    "Dock flotant, plăci egale pentru pictograme, insulă dinamică",
                ),
            ),
            Folders => (
                (
                    "Все папки в проводнике WinRust",
                    "All folders in WinRust's explorer",
                    "Toate dosarele în exploratorul WinRust",
                ),
                (
                    "Рабочий стол остаётся прежним. Полностью включится после следующего входа",
                    "The desktop stays as it is. Takes full effect after the next sign-in",
                    "Desktopul rămâne cum este. Efect complet după următoarea conectare",
                ),
            ),
            Windows => (
                ("Цвета Windows", "Windows colours", "Culorile Windows"),
                (
                    "Тёмный режим, серые заголовки, терракотовое выделение",
                    "Dark mode, grey title bars, terracotta highlights",
                    "Mod întunecat, bare de titlu gri, evidențiere teracotă",
                ),
            ),
            SystemIcons => (
                (
                    "Значки папок, дисков и файлов",
                    "Folder, drive and file icons",
                    "Pictograme pentru dosare, discuri și fișiere",
                ),
                (
                    "Ещё корзина и стрелка на ярлыках. Старые значки могут держаться до следующего входа",
                    "The bin and the shortcut arrow too. Old icons may stay until the next sign-in",
                    "Plus coșul și săgeata scurtăturilor. Cele vechi pot rămâne până la următoarea conectare",
                ),
            ),
            DesktopIcons => (
                (
                    "Значки на рабочем столе",
                    "Desktop icons",
                    "Pictograme pe desktop",
                ),
                (
                    "Ярлыки и папки на одинаковых плитках. Новые ярлыки сами не меняются",
                    "Shortcuts and folders on equal tiles. New shortcuts are not changed by themselves",
                    "Scurtături și dosare pe plăci egale. Cele noi nu se schimbă singure",
                ),
            ),
            Wallpaper => (
                ("Обои «Пласты»", "Wallpaper “Layers”", "Fundal „Straturi”"),
                (
                    "Картинка 4K в той же палитре",
                    "A 4K picture in the same colours",
                    "Imagine 4K în aceleași culori",
                ),
            ),
            Terminal => (
                (
                    "Терминал, Git Bash и mpv",
                    "Terminal, Git Bash and mpv",
                    "Terminal, Git Bash și mpv",
                ),
                (
                    "Чего на компьютере нет, пропускается",
                    "What is not installed is skipped",
                    "Ce nu este instalat se omite",
                ),
            ),
            ClipCopilot => (
                ("ClipCopilot", "ClipCopilot", "ClipCopilot"),
                (
                    "Журнал буфера по Win+V: поиск, картинки, телефон",
                    "Clipboard history on Win+V: search, pictures, phone",
                    "Istoric clipboard pe Win+V: căutare, imagini, telefon",
                ),
            ),
            TextCopilot => (
                ("TextCopilot", "TextCopilot", "TextCopilot"),
                (
                    "Исправляет раскладку и текст, переводит. Для перевода нужен ключ Claude API",
                    "Fixes layout and text, translates. Translation needs a Claude API key",
                    "Corectează textul și traduce. Traducerea cere o cheie Claude API",
                ),
            ),
            ClayPanel => (
                ("ClayPanel", "ClayPanel", "ClayPanel"),
                (
                    "Тёмная панель управления",
                    "A dark Control Panel",
                    "Panou de control întunecat",
                ),
            ),
            Leveler => (
                ("Leveler", "Leveler", "Leveler"),
                (
                    "Ровная громкость во всех программах",
                    "Even loudness in every program",
                    "Volum uniform în toate programele",
                ),
            ),
            SharkPult => (
                ("SharkPult", "SharkPult", "SharkPult"),
                (
                    "Только для наушников Razer BlackShark V3 Pro",
                    "Only for the Razer BlackShark V3 Pro headset",
                    "Doar pentru căștile Razer BlackShark V3 Pro",
                ),
            ),
        }
    }

    /// Отмечена ли часть сразу.
    pub fn wanted(self) -> bool {
        self != SharkPult
    }

    /// Нужны права администратора.
    pub fn admin(self) -> bool {
        matches!(self, Programs | SystemIcons)
    }

    /// Файлы выпуска, без которых часть не поставить.
    pub fn needs(self) -> Vec<&'static str> {
        match self {
            Programs => PATCHED
                .iter()
                .filter(|p| places(p.1).next().is_some())
                .map(|p| p.0)
                .collect(),
            SystemIcons | DesktopIcons => vec![ICONS],
            Wallpaper => vec![PICTURE],
            _ => self.program().map(|p| p.1).into_iter().collect(),
        }
    }

    /// Папка своей программы и её файл.
    fn program(self) -> Option<(&'static str, &'static str)> {
        Some(match self {
            ClipCopilot => ("ClipCopilot", "clipcopilot.exe"),
            TextCopilot => ("TextCopilot", "textcopilot.exe"),
            ClayPanel => ("ClayPanel", "claypanel.exe"),
            Leveler => ("Leveler", "leveler.exe"),
            SharkPult => ("SharkPult", "sharkpult.exe"),
            _ => return None,
        })
    }

    pub fn state(self) -> State {
        match self {
            Programs => programs_state(),
            Look => match winrust() {
                Err(e) => State::No(e),
                Ok(()) if !at("topbar/topbar.exe").is_file() => State::No(tr(NO_BAR).into()),
                Ok(()) => on(!look_keep().is_empty()),
            },
            Folders => match winrust() {
                Err(e) => State::No(e),
                Ok(()) if !at("rust-explorer/rs-shell.exe").is_file() => {
                    State::No(tr(NO_EXPLORER).into())
                }
                Ok(()) => on(sys::folders_on()),
            },
            Windows => on(home().join("windows-before.json").is_file()),
            SystemIcons => icons_state(
                sys::program_data()
                    .join("winrust-clay/icons/system/before.tsv")
                    .is_file(),
                &admin_home(),
            ),
            DesktopIcons => icons_state(mark("desktop-icons").is_file(), &home().join("loader")),
            Wallpaper => on(mark("wallpaper").is_file()),
            Terminal => {
                on(std::fs::read_dir(home().join("apps-before"))
                    .is_ok_and(|mut d| d.next().is_some()))
            }
            _ => {
                let (dir, exe) = self.program().unwrap();
                let path = sys::local().join("Programs").join(dir).join(exe);
                match (sum_of(&path), find(exe)) {
                    (None, _) => State::Off,
                    (Some(now), Ok(f)) if now != f.sha => State::Old,
                    _ => State::On,
                }
            }
        }
    }

    /// Ставит часть. `dir`: папка со скачанными файлами. Отдаёт замечание для человека, если оно есть.
    pub fn install(self, dir: &Path) -> Res<Option<Text>> {
        if let State::No(why) = self.state() {
            return Err(why);
        }
        match self {
            Programs => return programs_install(dir),
            Look => look_install()?,
            Folders => sys::set_folders()?,
            Windows => sys::powershell(&home().join("loader/windows.ps1"), WINDOWS_PS1, false)?,
            Terminal => sys::powershell(&home().join("loader/apps.ps1"), APPS_PS1, false)?,
            SystemIcons => {
                let exe = own_copy(dir, ICONS, &admin_home())?;
                let arrow = sys::icons(&exe, &["arrow"])?;
                let system = sys::icons(&exe, &["system"])?;
                return Ok(some(sys::icons(&exe, &["files"])? && system && arrow));
            }
            DesktopIcons => {
                let exe = own_copy(dir, ICONS, &home().join("loader"))?;
                write(&mark("desktop-icons"), b"1")?;
                let shortcuts = sys::icons(&exe, &["apply"])?;
                return Ok(some(sys::icons(&exe, &["folders"])? && shortcuts));
            }
            Wallpaper => {
                let picture = own_copy(dir, PICTURE, &home().join("wallpaper"))?;
                sys::set_wallpaper(&picture, &mark("wallpaper"))?;
            }
            _ => return self.program_install(dir),
        }
        Ok(None)
    }

    pub fn restore(self) -> Res<Option<Text>> {
        match self {
            Programs => return programs_restore(),
            Look => look_restore()?,
            Folders => sys::restore_folders()?,
            Windows => sys::powershell(&home().join("loader/windows.ps1"), WINDOWS_PS1, true)?,
            Terminal => sys::powershell(&home().join("loader/apps.ps1"), APPS_PS1, true)?,
            SystemIcons => {
                let exe = admin_home().join(ICONS);
                // Папка доступна для записи только администратору. Там может лежать и программа прежнего
                // выпуска: своё она вернёт сама, а значков файлов она ещё не знала
                let files = !home().join("icons/files/before.tsv").is_file()
                    || sys::icons(&exe, &["files", "--restore"])?;
                let arrow = sys::icons(&exe, &["arrow", "--restore"])?;
                return Ok(some(
                    sys::icons(&exe, &["system", "--restore"])? && arrow && files,
                ));
            }
            DesktopIcons => {
                let exe = home().join("loader").join(ICONS);
                let shortcuts = sys::icons(&exe, &["restore"])?;
                let whole = sys::icons(&exe, &["folders", "--restore"])? && shortcuts;
                let _ = std::fs::remove_file(mark("desktop-icons"));
                return Ok(some(whole));
            }
            Wallpaper => sys::restore_wallpaper(&mark("wallpaper"))?,
            _ => return self.program_restore(),
        }
        Ok(None)
    }

    fn program_install(self, dir: &Path) -> Res<Option<Text>> {
        let (name, exe) = self.program().unwrap();
        let path = sys::local().join("Programs").join(name).join(exe);
        if sys::running(exe).iter().any(|p| !same(p, &path)) {
            return Ok(Some((
                "уже работает из другой папки, не трогаю",
                "already runs from another folder, left as it is",
                "rulează deja din alt dosar, lăsat neschimbat",
            )));
        }
        let bytes = verified(&dir.join(exe), find(exe)?)?;
        program_keep(name).put(&[(path.clone(), bytes)])?;
        sys::start_link(name, &path)?;
        let busy = !sys::running(exe).is_empty();
        Ok(Some(if busy {
            (
                "новая версия заработает после перезапуска программы",
                "the new version starts when the program is restarted",
                "versiunea nouă pornește după repornirea programului",
            )
        } else {
            (
                "откройте из меню «Пуск»",
                "open it from Start",
                "deschideți din Start",
            )
        }))
    }

    fn program_restore(self) -> Res<Option<Text>> {
        let (name, exe) = self.program().unwrap();
        let path = sys::local().join("Programs").join(name).join(exe);
        let keep = program_keep(name);
        if !keep.holds(&path) {
            return Ok(Some((
                "стояла до загрузчика, не трогаю",
                "was here before this installer, left as it is",
                "exista înainte de acest program, lăsat neschimbat",
            )));
        }
        sys::close(exe, &path);
        keep.restore()?;
        if !path.exists() {
            sys::remove_start_link(name);
        }
        Ok(None)
    }
}

const NO_WINRUST: Text = (
    "Сначала нужен WinRust 0.9.0",
    "WinRust 0.9.0 is needed first",
    "Mai întâi este necesar WinRust 0.9.0",
);
const NO_BAR: Text = (
    "В WinRust не поставлена панель",
    "WinRust's bar is not installed",
    "Bara WinRust nu este instalată",
);
const NO_EXPLORER: Text = (
    "В WinRust не поставлен проводник",
    "WinRust's explorer is not installed",
    "Exploratorul WinRust nu este instalat",
);
const NOTHING: Text = (
    "В WinRust не поставлена ни одна из программ с доработками",
    "None of the improved programs is installed in WinRust",
    "Niciunul dintre programele îmbunătățite nu este instalat în WinRust",
);
const SOME_LEFT: Text = (
    "часть значков не поменялась",
    "some icons were not changed",
    "unele pictograme nu s-au schimbat",
);

fn some(whole: bool) -> Option<Text> {
    (!whole).then_some(SOME_LEFT)
}

fn on(yes: bool) -> State {
    if yes { State::On } else { State::Off }
}

fn same(a: &Path, b: &Path) -> bool {
    let plain = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
    plain(a) == plain(b)
}

/// Папка человека, общая со скриптами темы.
pub fn home() -> PathBuf {
    sys::local().join("winrust-clay")
}

/// Папка администратора: отсюда запускается то, что работает с его правами.
fn admin_home() -> PathBuf {
    sys::program_files().join("WinRust Clay")
}

fn mark(name: &str) -> PathBuf {
    home().join("loader").join(format!("{name}.txt"))
}

fn programs_keep() -> Keep {
    Keep::new(admin_home().join("before"))
}

fn look_keep() -> Keep {
    Keep::new(home().join("loader").join("look-before"))
}

fn program_keep(name: &str) -> Keep {
    Keep::new(home().join("loader").join("programs-before").join(name))
}

fn at(place: &str) -> PathBuf {
    sys::program_files().join(place)
}

fn places(all: &'static [&'static str]) -> impl Iterator<Item = PathBuf> {
    all.iter().map(|p| at(p)).filter(|p| p.is_file())
}

fn write(path: &Path, bytes: &[u8]) -> Res<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Значки прежнего выпуска можно обновить: программа рядом с ними другая.
fn icons_state(done: bool, dir: &Path) -> State {
    let ours = find(ICONS).ok().map(|f| f.sha.to_string());
    match done {
        false => State::Off,
        true if ours.is_some() && sum_of(&dir.join(ICONS)) != ours => State::Old,
        true => State::On,
    }
}

/// Проверенная копия файла там, где он будет жить.
fn own_copy(dir: &Path, name: &str, to: &Path) -> Res<PathBuf> {
    let bytes = verified(&dir.join(name), find(name)?)?;
    let path = to.join(name);
    if sum_of(&path).as_deref() != Some(files::sum(&bytes).as_str()) {
        write(&path, &bytes)?;
    }
    Ok(path)
}

/// Правки собраны из кода 0.9.0 и подходят только к нему.
pub fn winrust() -> Res<()> {
    match winrust_version() {
        None => Err(tr(NO_WINRUST).into()),
        Some(v) if v == "0.9.0" => Ok(()),
        Some(v) => {
            let text = tr((
                "Правки сделаны для 0.9.0, а стоит",
                "The changes are for 0.9.0, installed is",
                "Modificările sunt pentru 0.9.0, instalat este",
            ));
            Err(format!("{text} {v}"))
        }
    }
}

pub fn winrust_version() -> Option<String> {
    let text = std::fs::read_to_string(at("WinRust/version.txt")).ok()?;
    Some(text.trim().trim_start_matches('v').to_string()).filter(|v| !v.is_empty())
}

fn programs_state() -> State {
    let keep = programs_keep();
    if let Err(e) = winrust() {
        return State::No(e);
    }
    let all: Vec<(File, PathBuf)> = PATCHED
        .iter()
        .filter_map(|p| Some((find(p.0).ok()?, p.1)))
        .flat_map(|(f, p)| places(p).map(move |p| (f, p)))
        .collect();
    if all.is_empty() {
        return State::No(tr(NOTHING).into());
    }
    if all.iter().all(|(f, p)| sum_of(p).as_deref() == Some(f.sha)) {
        State::On
    } else if keep.is_empty() {
        State::Off
    } else {
        State::Old
    }
}

fn programs_install(dir: &Path) -> Res<Option<Text>> {
    winrust()?;
    let mut all = Vec::new();
    for (name, spots) in PATCHED {
        for path in places(spots) {
            all.push((path, verified(&dir.join(name), find(name)?)?));
        }
    }
    if all.is_empty() {
        return Err(tr(NOTHING).into());
    }
    programs_keep().put(&all)?;
    // Новый WinRust заменил бы правки молча: пусть сначала спросит
    let notify = sys::ask_before_updates(&admin_home().join("updates.txt"));
    let restarted = sys::restart_winrust();
    notify?;
    Ok((!restarted).then_some(AFTER_LOGON))
}

const AFTER_LOGON: Text = (
    "заработает после следующего входа в Windows",
    "takes effect after the next sign-in",
    "va funcționa după următoarea conectare la Windows",
);

fn programs_restore() -> Res<Option<Text>> {
    let left = programs_keep().restore()?;
    sys::restore_updates(&admin_home().join("updates.txt"))?;
    let restarted = sys::restart_winrust();
    if !left.is_empty() {
        return Ok(Some((
            "WinRust обновился, новые программы оставлены",
            "WinRust has been updated, its newer programs stay",
            "WinRust a fost actualizat, programele noi rămân",
        )));
    }
    Ok((!restarted).then_some(AFTER_LOGON))
}

/// Файлы вида и что в них должно быть.
fn look_files(themes_now: &str) -> Vec<(PathBuf, Vec<u8>)> {
    let shared = sys::program_data().join("WinRust");
    let own = sys::roaming();
    let line = LOOKS
        .lines()
        .find(|l| l.split('\t').next() == Some(LOOK))
        .expect("вид в clay.txt");
    let fields: Vec<&str> = line.split('\t').collect();
    let mut all = vec![
        (shared.join("themes.txt"), with_looks(themes_now)),
        (shared.join("windows-looks.txt"), String::new()), // пара «светлый и тёмный вид» перекрыла бы этот
        (shared.join("bar-opacity.txt"), fields[2].into()),
        (shared.join("colors.txt"), fields[3].replace(';', "\n")),
        (shared.join("autohide.txt"), "0".into()),
        (shared.join("style.txt"), fields[1].into()),
        (
            own.join("WinRust").join("settings-no-aurora.txt"),
            "1".into(),
        ),
    ];
    let bar = [
        ("dock-space", "1"),
        ("dock-fill", "1"),
        ("icon-tiles", "1"),
        ("flat", "1"),
        ("island", "1"),
        ("island-copy", "1"),
        ("island-quiet", "2"),
    ];
    all.extend(
        bar.map(|(name, value)| (own.join(format!("topbar-{name}.txt")), value.to_string())),
    );
    all.into_iter().map(|(p, t)| (p, t.into_bytes())).collect()
}

/// Прежний список видов и наши в конце.
fn with_looks(now: &str) -> String {
    let ours: Vec<&str> = LOOKS.lines().filter(|l| !l.trim().is_empty()).collect();
    let name = |l: &str| l.split('\t').next().unwrap_or_default().to_string();
    let names: Vec<String> = ours.iter().map(|l| name(l)).collect();
    let mut text = String::new();
    for l in now
        .trim_start_matches('\u{FEFF}')
        .lines()
        .filter(|l| !l.trim().is_empty() && !names.contains(&name(l)))
        .chain(ours)
    {
        text += l;
        text.push('\n');
    }
    text
}

fn look_install() -> Res<()> {
    winrust()?;
    let themes = sys::program_data().join("WinRust").join("themes.txt");
    let now = std::fs::read_to_string(themes).unwrap_or_default();
    look_keep().put(&look_files(&now))?;
    sys::look_changed();
    Ok(())
}

fn look_restore() -> Res<()> {
    look_keep().restore()?;
    sys::look_changed();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_are_added_once_and_the_users_own_stay() {
        let once = with_looks("\u{FEFF}Моя\tflat\t85\tbg=000000;\nГлина\tdock\t1\t\n");
        assert!(once.starts_with("Моя\tflat\t85\tbg=000000;\nГлина\tnormal\t100\t"));
        assert_eq!(once.lines().count(), 4);
        assert_eq!(with_looks(&once), once);
    }

    #[test]
    fn the_look_that_is_switched_on_is_the_dock() {
        let files = look_files("");
        let text = |name: &str| {
            files
                .iter()
                .find(|f| f.0.ends_with(name))
                .map(|f| String::from_utf8(f.1.clone()).unwrap())
                .unwrap()
        };
        assert_eq!(
            (text("style.txt").as_str(), text("bar-opacity.txt").as_str()),
            ("dock", "100")
        );
        assert!(text("colors.txt").starts_with("bg=191919\nline=303030\n"));
    }

    #[test]
    fn every_part_is_shown_once_and_found_by_its_key() {
        let shown: Vec<Part> = GROUPS.iter().flat_map(|g| g.1).copied().collect();
        assert_eq!(shown.len(), ALL.len());
        for part in ALL {
            assert!(shown.contains(&part));
            assert_eq!(Part::from_key(part.key()), Some(part));
        }
    }
}
