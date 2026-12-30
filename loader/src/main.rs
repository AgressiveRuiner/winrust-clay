#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Ставит правки «Глины» для WinRust 0.9.0 и Windows и возвращает всё как было.
//!
//!   WinRust-Clay-Setup                                          окно
//!   WinRust-Clay-Setup --install all --log FILE [--from DIR]    без окна; вместо all части через запятую
//!   WinRust-Clay-Setup --restore all --log FILE
//!   WinRust-Clay-Setup --status FILE
//!
//! `--from`: папка с файлами выпуска вместо скачивания. Суммы проверяются и тогда.

#[cfg(not(windows))]
compile_error!("только для Windows");

mod files;
mod i18n;
mod job;
mod keep;
mod parts;
#[path = "win.rs"]
mod sys;
mod ui;

use std::cell::RefCell;
use std::path::Path;

use eframe::egui;
use parts::{ALL, Part};

pub type Res<T> = Result<T, String>;

pub const TITLE: i18n::Text = (
    "Глина для WinRust",
    "Clay for WinRust",
    "Argilă pentru WinRust",
);

fn chosen(text: &str) -> Res<Vec<Part>> {
    if text == "all" {
        return Ok(ALL.to_vec());
    }
    text.split(',')
        .map(|k| Part::from_key(k).ok_or(format!("? {k}")))
        .collect()
}

/// Без окна: итог по каждой части строкой в файл. false, если что-то не вышло.
fn silent(args: &[String]) -> Res<bool> {
    let value = |flag: &str| {
        args.windows(2)
            .find(|w| w[0] == flag)
            .map(|w| w[1].as_str())
    };
    let install = args[0] == "--install";
    let list = chosen(value(&args[0]).ok_or("all")?)?;
    let log = value("--log").ok_or("--log")?;
    let (text, whole) = (RefCell::new(String::new()), std::cell::Cell::new(true));
    job::run(install, &list, value("--from").map(Path::new), &|event| {
        if let job::Event::Part(part, outcome) = event {
            let (word, said) = match outcome {
                job::Outcome::Done(note) => ("ok", note.unwrap_or_default()),
                job::Outcome::Failed(e) => ("error", e),
            };
            whole.set(whole.get() && word == "ok");
            *text.borrow_mut() += &format!("{word} {} {said}\n", part.key());
        }
    });
    std::fs::write(log, text.into_inner()).map_err(|e| e.to_string())?;
    Ok(whole.get())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    i18n::set(sys::language());
    let done = match args.first().map(String::as_str) {
        Some("--admin") => job::admin(&args[1..]).map(|()| true),
        Some("--install" | "--restore") => silent(&args),
        Some("--status") if args.len() == 2 => {
            let text: String = ALL
                .iter()
                .map(|p| format!("{} {:?}\n", p.key(), p.state()))
                .collect();
            std::fs::write(&args[1], text)
                .map(|()| true)
                .map_err(|e| e.to_string())
        }
        Some(_) => Err("--install | --restore | --status".into()),
        None => window(),
    };
    match done {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}

fn window() -> Res<bool> {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("значок");
    let viewport = egui::ViewportBuilder::default()
        .with_title(i18n::tr(TITLE))
        .with_inner_size([760.0, 860.0])
        .with_min_inner_size([600.0, 480.0])
        .with_icon(icon);
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "WinRustClaySetup",
        options,
        Box::new(|cc| {
            ui::style(&cc.egui_ctx);
            Ok(Box::new(ui::Window::new(cc.egui_ctx.clone())))
        }),
    )
    .map(|()| true)
    .map_err(|e| e.to_string())
}
