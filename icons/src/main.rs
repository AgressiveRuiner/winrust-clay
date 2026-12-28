//! clay-icons: the shortcuts on the desktop get icons in one look. Only the shortcut's own icon setting changes, the
//! programs do not. The shortcuts are copied aside first and `restore` puts them back.
//!
//!   clay-icons apply [--public]      your desktop; --public: the one all users share (as administrator)
//!   clay-icons restore [--public]

#[allow(dead_code)]
mod ico;
mod tile;
#[allow(dead_code)]
mod url;

#[cfg(windows)]
mod desktop;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let public = args.iter().any(|a| a == "--public");
    let done = match args.first().map(String::as_str) {
        Some("apply") => desktop::apply(public),
        Some("restore") => desktop::restore(public),
        _ => Err("clay-icons apply [--public] | restore [--public]".into()),
    };
    match done {
        Ok(0) => std::process::ExitCode::SUCCESS,
        Ok(_) => std::process::ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}
