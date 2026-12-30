//! Окно: части с галочками, внизу ход работы и две кнопки. Цвета темы «Глина».

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout,
    Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2,
};

use crate::i18n::{Text, tr};
use crate::job::{self, Event, Outcome};
use crate::parts::{self, ALL, GROUPS, Part, State};
use crate::{Res, TITLE};

const BG: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
const SIDE: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const CARD: Color32 = Color32::from_rgb(0x24, 0x24, 0x23);
const LINE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x38);
const HOVER: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x2C);
const TEXT: Color32 = Color32::from_rgb(0xEF, 0xEF, 0xEF);
const DIM: Color32 = Color32::from_rgb(0x9C, 0x9C, 0x9C);
const ACCENT: Color32 = Color32::from_rgb(0xD9, 0x77, 0x57);
const GREEN: Color32 = Color32::from_rgb(0x6D, 0xBB, 0x72);
const RED: Color32 = Color32::from_rgb(0xE5, 0x69, 0x5E);

const ON: Text = ("стоит", "installed", "instalat");
const OLD: Text = ("есть новее", "update ready", "există mai nou");

enum Message {
    Event(Event),
    States(HashMap<Part, State>, Option<String>),
    WinRust(Res<()>),
    End,
}

pub struct Window {
    ctx: egui::Context,
    states: HashMap<Part, State>,
    winrust: Option<String>,
    picked: Vec<Part>,
    outcomes: HashMap<Part, Outcome>,
    now: Option<(String, Option<f32>)>,
    /// Почему не открылся установщик WinRust.
    trouble: Option<String>,
    working: bool,
    reading: bool,
    read: Instant,
    messages: Option<Receiver<Message>>,
    states_in: Option<Receiver<Message>>,
}

pub fn style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let onest = FontData::from_static(include_bytes!("../assets/Onest.ttf"));
    fonts
        .font_data
        .insert("onest".into(), std::sync::Arc::new(onest));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "onest".into());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    let v = &mut style.visuals;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = LINE;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT;
    for (w, fill) in [
        (&mut v.widgets.noninteractive, CARD),
        (&mut v.widgets.inactive, HOVER),
        (&mut v.widgets.hovered, LINE),
        (&mut v.widgets.active, LINE),
    ] {
        w.corner_radius = CornerRadius::same(10);
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.0, TEXT);
        w.expansion = 0.0;
    }
    style.spacing.item_spacing = vec2(10.0, 10.0);
    style.spacing.button_padding = vec2(18.0, 10.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(14.0));
    ctx.set_style_of(egui::Theme::Dark, style);
}

impl Window {
    pub fn new(ctx: egui::Context) -> Self {
        let mut new = Self {
            ctx,
            states: HashMap::new(),
            winrust: None,
            picked: ALL.into_iter().filter(|p| p.wanted()).collect(),
            outcomes: HashMap::new(),
            now: None,
            trouble: None,
            working: false,
            reading: false,
            read: Instant::now(),
            messages: None,
            states_in: None,
        };
        new.look_around();
        new
    }

    /// Состояние частей читается в стороне: суммы больших файлов считаются не мгновенно.
    fn look_around(&mut self) {
        if self.reading || self.working {
            return;
        }
        self.reading = true;
        let (tx, rx) = channel();
        self.states_in = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let states = ALL.into_iter().map(|p| (p, p.state())).collect();
            let _ = tx.send(Message::States(states, parts::winrust_version()));
            ctx.request_repaint();
        });
    }

    fn start(&mut self, work: impl FnOnce(&dyn Fn(Message)) + Send + 'static) {
        self.working = true;
        self.trouble = None;
        let (tx, rx) = channel();
        self.messages = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let send = |m| {
                let _ = tx.send(m);
                ctx.request_repaint();
            };
            work(&send);
            send(Message::End);
        });
    }

    fn take(&mut self) {
        let all: Vec<Message> = [&self.messages, &self.states_in]
            .into_iter()
            .flatten()
            .flat_map(|rx| rx.try_iter().collect::<Vec<_>>())
            .collect();
        for message in all {
            match message {
                Message::Event(Event::Now(text, part)) => self.now = Some((text, part)),
                Message::Event(Event::Part(part, outcome)) => {
                    self.outcomes.insert(part, outcome);
                }
                Message::States(states, winrust) => {
                    (self.states, self.winrust) = (states, winrust);
                    self.reading = false;
                    self.read = Instant::now();
                }
                Message::WinRust(done) => self.trouble = done.err(),
                Message::End => {
                    self.working = false;
                    self.now = None;
                    self.look_around();
                }
            }
        }
    }

    fn chosen(&self, install: bool) -> Vec<Part> {
        let fits = |p: &Part| match self.states.get(p) {
            Some(State::Off) => install,
            Some(State::On) => !install,
            Some(State::Old) => true,
            _ => false,
        };
        self.picked.iter().copied().filter(fits).collect()
    }

    fn run(&mut self, install: bool) {
        let chosen = self.chosen(install);
        self.outcomes.clear();
        self.start(move |send| job::run(install, &chosen, None, &|e| send(Message::Event(e))));
    }

    fn get_winrust(&mut self) {
        self.start(|send| {
            let done = job::winrust(&|e| send(Message::Event(e)));
            send(Message::WinRust(done));
        });
    }

    fn banner(&mut self, ui: &mut Ui) {
        if self.states.is_empty() || self.winrust.is_some() {
            return;
        }
        let frame = egui::Frame::new()
            .fill(ACCENT.gamma_multiply(0.14))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(18, 14));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr(("WinRust ещё не стоит", "WinRust is not installed yet", "WinRust nu este instalat încă"))).size(15.0));
            ui.add_space(-4.0);
            let hint = tr((
                "Загрузчик скачает версию 0.9.0 со страницы её авторов и откроет их установщик. Поставьте там панель, проводник, поиск, параметры и инструменты, потом вернитесь сюда.",
                "This downloads version 0.9.0 from its authors' page and opens their installer. Install the bar, explorer, search, settings and tools there, then come back.",
                "Se descarcă versiunea 0.9.0 de pe pagina autorilor și se deschide programul lor de instalare. Instalați acolo bara, exploratorul, căutarea, setările și instrumentele, apoi reveniți.",
            ));
            ui.label(RichText::new(hint).size(13.0).color(DIM));
            let name = tr(("Скачать WinRust 0.9.0", "Download WinRust 0.9.0", "Descarcă WinRust 0.9.0"));
            if ui.add_enabled(!self.working, egui::Button::new(name)).clicked() {
                self.get_winrust();
            }
            if let Some(e) = &self.trouble {
                ui.label(RichText::new(e).size(13.0).color(RED));
            }
        });
    }

    fn row(&mut self, ui: &mut Ui, part: Part) {
        let state = self.states.get(&part).cloned();
        let blocked = matches!(state, Some(State::No(_)));
        let usable = !self.working && !blocked && state.is_some();
        let on = self.picked.contains(&part) && !blocked;
        let (name, hint) = part.text();
        // Вторая строка: итог, если часть только что ставили, иначе причина отказа или пояснение
        let (under, ink) = match (self.outcomes.get(&part), &state) {
            (Some(Outcome::Failed(e)), _) => (e.clone(), RED),
            (Some(Outcome::Done(Some(note))), _) => (note.clone(), TEXT),
            (_, Some(State::No(why))) => (why.clone(), DIM),
            _ => (tr(hint).to_string(), DIM),
        };
        let width = ui.available_width();
        let label = match state {
            Some(State::On) => Some((tr(ON), GREEN)),
            Some(State::Old) => Some((tr(OLD), ACCENT)),
            _ => None,
        };
        let painter = ui.painter().clone();
        let tag =
            label.map(|(t, c)| painter.layout_no_wrap(t.into(), FontId::proportional(13.0), c));
        let room = width - 46.0 - 16.0 - tag.as_ref().map_or(0.0, |g| g.size().x + 14.0);
        let title = painter.layout(
            tr(name).into(),
            FontId::proportional(14.5),
            if blocked { DIM } else { TEXT },
            room,
        );
        let under = painter.layout(under, FontId::proportional(12.5), ink, room);
        let height = title.size().y + under.size().y + 3.0 + 20.0;
        let (rect, response) = ui.allocate_exact_size(
            vec2(width, height),
            if usable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response
            .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, usable, on, tr(name)));
        if usable && response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(12), HOVER);
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                CornerRadius::same(12),
                Stroke::new(1.5, ACCENT),
                StrokeKind::Inside,
            );
        }
        let tick = Rect::from_center_size(rect.left_center() + vec2(24.0, 0.0), vec2(20.0, 20.0));
        if on {
            painter.rect_filled(
                tick,
                CornerRadius::same(6),
                if usable {
                    ACCENT
                } else {
                    ACCENT.gamma_multiply(0.5)
                },
            );
            let at = |x: f32, y: f32| tick.min + vec2(x, y);
            let stroke = Stroke::new(2.0, BG);
            painter.line_segment([at(5.0, 10.5), at(8.7, 14.0)], stroke);
            painter.line_segment([at(8.7, 14.0), at(15.0, 6.5)], stroke);
        } else {
            painter.rect_stroke(
                tick,
                CornerRadius::same(6),
                Stroke::new(1.5, LINE),
                StrokeKind::Inside,
            );
        }
        let left = rect.min + vec2(46.0, 10.0);
        let below = left + vec2(0.0, title.size().y + 3.0);
        painter.galley(left, title, TEXT);
        painter.galley(below, under, DIM);
        if let Some(tag) = tag {
            painter.galley(
                rect.right_center() - vec2(tag.size().x + 16.0, tag.size().y / 2.0),
                tag,
                TEXT,
            );
        }
        if response.clicked() {
            match self.picked.iter().position(|p| *p == part) {
                Some(i) => drop(self.picked.remove(i)),
                None => self.picked.push(part),
            }
        }
    }

    fn bottom(&mut self, ui: &mut Ui) {
        if let Some((text, share)) = &self.now {
            ui.label(RichText::new(text).size(13.0).color(DIM));
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(3), LINE);
            let share = share.unwrap_or(1.0);
            ui.painter().rect_filled(
                Rect::from_min_size(rect.min, vec2(rect.width() * share, 6.0)),
                CornerRadius::same(3),
                ACCENT,
            );
        }
        let (put, back) = (self.chosen(true).len(), self.chosen(false).len());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let count = |t: Text, n: usize| {
                if n > 0 {
                    format!("{} ({n})", tr(t))
                } else {
                    tr(t).to_string()
                }
            };
            let text = RichText::new(count(("Поставить", "Install", "Instalează"), put))
                .color(BG)
                .strong();
            if ui
                .add_enabled(
                    !self.working && put > 0,
                    egui::Button::new(text).fill(ACCENT),
                )
                .clicked()
            {
                self.run(true);
            }
            let text = count(("Вернуть как было", "Undo", "Anulează"), back);
            if ui
                .add_enabled(!self.working && back > 0, egui::Button::new(text))
                .clicked()
            {
                self.run(false);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let failed = self
                    .outcomes
                    .values()
                    .filter(|o| matches!(o, Outcome::Failed(_)))
                    .count();
                let text = match (self.working, self.outcomes.is_empty(), failed) {
                    (true, ..) | (_, true, _) => String::new(),
                    (.., 0) => tr(("Готово", "Done", "Gata")).into(),
                    (.., n) => format!("{}: {n}", tr(("Не вышло", "Failed", "Eșuat"))),
                };
                ui.label(RichText::new(text).color(if failed > 0 { RED } else { GREEN }));
            });
        });
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.take();
        // WinRust могли поставить или обновить рядом
        if ui.input(|i| i.focused) && self.read.elapsed() > Duration::from_secs(4) {
            self.look_around();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(4));
        let foot = egui::Frame::new()
            .fill(SIDE)
            .inner_margin(Margin::symmetric(24, 14));
        egui::Panel::bottom("bottom")
            .resizable(false)
            .show_separator_line(false)
            .frame(foot)
            .show(ui, |ui| self.bottom(ui));
        let main = egui::Frame::new().fill(BG).inner_margin(Margin {
            left: 24,
            right: 8,
            top: 18,
            bottom: 0,
        });
        egui::CentralPanel::no_frame().frame(main).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 16.0);
                ui.label(RichText::new(tr(TITLE)).size(24.0));
                ui.add_space(-6.0);
                let sub = tr((
                    "Правки для WinRust 0.9.0 и Windows. Всё, что меняется, сначала сохраняется.",
                    "Changes for WinRust 0.9.0 and Windows. Whatever is changed is saved first.",
                    "Modificări pentru WinRust 0.9.0 și Windows. Tot ce se schimbă se salvează mai întâi.",
                ));
                ui.label(RichText::new(sub).size(13.0).color(DIM));
                ui.add_space(4.0);
                self.banner(ui);
                for (name, group) in GROUPS {
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr(name)).size(13.0).color(DIM));
                    ui.add_space(-4.0);
                    let card = egui::Frame::new().fill(CARD).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(4));
                    card.show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for part in group {
                            self.row(ui, *part);
                        }
                    });
                }
                ui.add_space(16.0);
            });
        });
    }
}
