//! Internet shortcuts (.url, Steam's games among them): an ini file whose section names the icon.

/// `text` with its icon set to `icon`; every other line stays.
pub fn with_icon(text: &str, icon: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in text.lines() {
        let key = line.split('=').next().unwrap_or("").trim();
        if inside && (key.eq_ignore_ascii_case("IconFile") || key.eq_ignore_ascii_case("IconIndex")) {
            continue;
        }
        out += line;
        out += "\r\n";
        if line.trim_start().starts_with('[') {
            inside = line.trim().eq_ignore_ascii_case("[InternetShortcut]");
            if inside {
                out += &format!("IconIndex=0\r\nIconFile={icon}\r\n");
            }
        }
    }
    out
}

#[cfg(test)]
#[test]
fn only_the_icon_changes() {
    let was = "[{000214A0-0000-0000-C000-000000000046}]\r\nProp3=19,0\r\n[InternetShortcut]\r\nIDList=\r\nIconIndex=3\r\nURL=steam://rungameid/1\r\nIconFile=C:\\a.ico\r\n";
    assert_eq!(with_icon(was, "D:\\b.ico"), "[{000214A0-0000-0000-C000-000000000046}]\r\nProp3=19,0\r\n[InternetShortcut]\r\nIconIndex=0\r\nIconFile=D:\\b.ico\r\nIDList=\r\nURL=steam://rungameid/1\r\n");
}
