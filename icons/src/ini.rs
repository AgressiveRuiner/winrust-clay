//! desktop.ini: the file that gives a folder its own icon.

/// `text` with the folder's icon set to `icon`; None: the file does not describe the folder.
pub fn with_icon(text: &str, icon: &str) -> Option<String> {
    let is = |line: &str, key: &str| line.split('=').next().is_some_and(|k| k.trim().eq_ignore_ascii_case(key));
    let (mut out, mut inside, mut done) = (String::new(), false, false);
    for line in text.lines() {
        let head = line.trim();
        if head.starts_with('[') {
            inside = head.eq_ignore_ascii_case("[.ShellClassInfo]");
        } else if inside && ["IconResource", "IconFile", "IconIndex"].iter().any(|k| is(line, k)) {
            continue;
        }
        out += line;
        out += "\r\n";
        if inside && !done {
            out += &format!("IconResource={icon}\r\n");
            done = true;
        }
    }
    done.then_some(out)
}

/// The text of a desktop.ini, UTF-16 with its mark or plain ASCII, and whether it was UTF-16.
pub fn decode(bytes: &[u8]) -> Option<(String, bool)> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let wide: Vec<u16> = rest.as_chunks().0.iter().map(|&c| u16::from_le_bytes(c)).collect();
        return String::from_utf16(&wide).ok().map(|s| (s, true));
    }
    bytes.is_ascii().then(|| (String::from_utf8_lossy(bytes).into_owned(), false))
}

pub fn encode(text: &str, wide: bool) -> Vec<u8> {
    if wide { [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect() } else { text.into() }
}

#[test]
fn only_the_folders_icon_changes() {
    let old = "\r\n[.ShellClassInfo]\r\nLocalizedResourceName=@%SystemRoot%\\system32\\shell32.dll,-21770\r\nIconResource=%SystemRoot%\\system32\\imageres.dll,-112\r\nIconFile=x\r\nIconIndex=-235\r\n[Other]\r\nIconFile=y\r\n";
    let new = "\r\n[.ShellClassInfo]\r\nIconResource=C:\\a.ico,0\r\nLocalizedResourceName=@%SystemRoot%\\system32\\shell32.dll,-21770\r\n[Other]\r\nIconFile=y\r\n";
    assert_eq!(with_icon(old, "C:\\a.ico,0").as_deref(), Some(new));
    assert_eq!(with_icon("[Other]\r\n", "x"), None);
    let wide = encode("\u{41f}=1", true);
    assert_eq!(decode(&wide), Some(("\u{41f}=1".into(), true)));
    assert_eq!(decode(&[0xCF]), None);
}
