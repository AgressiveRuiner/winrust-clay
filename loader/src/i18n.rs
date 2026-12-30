//! Язык интерфейса: русский, английский или румынский, как в Windows.

use std::sync::atomic::{AtomicU8, Ordering};

/// Одна и та же надпись: русский, английский, румынский.
pub type Text = (&'static str, &'static str, &'static str);

static CURRENT: AtomicU8 = AtomicU8::new(1);

pub fn set(code: &str) {
    let index = match code {
        "ru" => 0,
        "ro" => 2,
        _ => 1,
    };
    CURRENT.store(index, Ordering::Relaxed);
}

pub fn code() -> &'static str {
    ["ru", "en", "ro"][CURRENT.load(Ordering::Relaxed) as usize]
}

pub fn tr(text: Text) -> &'static str {
    match CURRENT.load(Ordering::Relaxed) {
        0 => text.0,
        1 => text.1,
        _ => text.2,
    }
}
