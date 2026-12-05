use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Id = 0,
    En = 1,
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(Lang::En as u8);
static USE_12H: AtomicBool = AtomicBool::new(false);
static ID_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
static EN_MAP: OnceLock<HashMap<String, String>> = OnceLock::new();

const ID_PO: &str = include_str!("../locales/id.po");
const EN_PO: &str = include_str!("../locales/en.po");

fn unescape_po_quoted(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

pub fn parse_po(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut cur_id: Option<String> = None;
    let mut cur_str: Option<String> = None;
    let mut reading_str = false;

    let flush = |map: &mut HashMap<String, String>, id: &mut Option<String>, val: &mut Option<String>| {
        if let (Some(k), Some(v)) = (id.take(), val.take())
            && !k.is_empty()
            && !v.is_empty()
        {
            map.insert(k, v);
        }
    };

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            flush(&mut map, &mut cur_id, &mut cur_str);
            reading_str = false;
            continue;
        }
        if let Some(rest) = line.strip_prefix("msgid ") {
            flush(&mut map, &mut cur_id, &mut cur_str);
            cur_id = unescape_po_quoted(rest);
            reading_str = false;
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            cur_str = unescape_po_quoted(rest);
            reading_str = true;
        } else if line.starts_with('"')
            && let Some(part) = unescape_po_quoted(line)
        {
            if reading_str {
                if let Some(ref mut v) = cur_str {
                    v.push_str(&part);
                }
            } else if let Some(ref mut k) = cur_id {
                k.push_str(&part);
            }
        }
    }
    flush(&mut map, &mut cur_id, &mut cur_str);
    map
}

fn lang_file_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NoorGates")
        .join("lang.txt")
}

fn time_fmt_file_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("NoorGates")
        .join("time_format.txt")
}

pub fn init_from_disk() {
    if let Ok(raw) = fs::read_to_string(lang_file_path()) {
        match raw.trim() {
            "id" => CURRENT_LANG.store(Lang::Id as u8, Ordering::SeqCst),
            _ => CURRENT_LANG.store(Lang::En as u8, Ordering::SeqCst),
        }
    } else {
        CURRENT_LANG.store(Lang::En as u8, Ordering::SeqCst);
    }
    let use_12 = fs::read_to_string(time_fmt_file_path())
        .map(|s| s.trim() == "12h")
        .unwrap_or(false);
    USE_12H.store(use_12, Ordering::SeqCst);
}

pub fn is_12h() -> bool {
    USE_12H.load(Ordering::SeqCst)
}

pub fn set_12h(use_12h: bool) {
    USE_12H.store(use_12h, Ordering::SeqCst);
    let p = time_fmt_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(p, if use_12h { "12h" } else { "24h" });
}

pub fn format_hm(t: chrono::NaiveTime) -> String {
    if is_12h() {
        t.format("%I:%M %p").to_string()
    } else {
        t.format("%H:%M").to_string()
    }
}

pub fn format_hms(t: chrono::NaiveTime) -> String {
    if is_12h() {
        t.format("%I:%M:%S %p").to_string()
    } else {
        t.format("%H:%M:%S").to_string()
    }
}

pub fn current_lang() -> Lang {
    if CURRENT_LANG.load(Ordering::SeqCst) == Lang::En as u8 {
        Lang::En
    } else {
        Lang::Id
    }
}

pub fn set_lang(lang: Lang) {
    CURRENT_LANG.store(lang as u8, Ordering::SeqCst);
    let p = lang_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let code = match lang {
        Lang::Id => "id",
        Lang::En => "en",
    };
    let _ = fs::write(p, code);
}

pub fn tr<'a>(key: &'a str) -> &'a str {
    let map = match current_lang() {
        Lang::Id => ID_MAP.get_or_init(|| parse_po(ID_PO)),
        Lang::En => EN_MAP.get_or_init(|| parse_po(EN_PO)),
    };
    map.get(key).map(|s| s.as_str()).unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_po_files() {
        let id = parse_po(ID_PO);
        let en = parse_po(EN_PO);
        assert_eq!(id.get("ui.settings").map(|s| s.as_str()), Some("Pengaturan"));
        assert_eq!(en.get("ui.settings").map(|s| s.as_str()), Some("Settings"));
        assert_eq!(id.get("ov.break").map(|s| s.as_str()), Some("WAKTUNYA ISTIRAHAT!"));
        assert_eq!(en.get("ov.break").map(|s| s.as_str()), Some("TIME FOR A BREAK!"));
    }
}
