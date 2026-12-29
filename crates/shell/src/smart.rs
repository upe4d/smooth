//! Локальный помощник Windows живёт до закрытия канала управления Smooth.
use smooth_core::relab::Relab;
use smooth_platform::util;
use std::{
    io::Write,
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::Mutex,
};
static WORKER: Mutex<Option<Child>> = Mutex::new(None);
const DATA: &str = include_str!("../smart/words.txt");
const INPUT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/Smooth-Input.exe"));
fn rules() -> std::path::PathBuf {
    util::data_dir().join("SmartLayout.txt")
}
pub fn open_rules() {
    let path = rules();
    if let Ok(mut f) = std::fs::OpenOptions::new().create_new(true).write(true).open(&path) {
        let _ = f.write_all("\u{feff}# UTF-8. Уберите # перед нужным примером. / Remove # to enable a rule.\r\n# app=example.exe\r\n# skip=бренд\r\n# ghbdtn=привет\r\n".as_bytes());
    }
    let _ = Command::new("notepad.exe").arg(path).spawn();
}
pub fn configure(r: &Relab) {
    let Ok(mut guard) = WORKER.lock() else { return };
    if !r.smart_enabled {
        if let Some(mut child) = guard.take() {
            child.stdin.take();
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        return;
    }
    if guard.as_mut().is_some_and(|p| p.try_wait().ok().flatten().is_some()) {
        *guard = None;
    }
    if guard.is_none() {
        let Ok(mut path) = std::env::current_exe().map(|p| p.with_file_name("Smooth-Input.exe")) else { return };
        if path.exists() && std::fs::read(&path).ok().as_deref() != Some(INPUT) {
            // Выбираем отдельный файл для каждой сборки. Перед запуском сверяем все байты.
            use std::hash::{DefaultHasher, Hasher};
            let mut version = DefaultHasher::new();
            version.write(INPUT);
            path.set_file_name(format!("Smooth-Input-{:016x}.exe", version.finish()));
        }
        // Если скачали один EXE, распаковываем только свой встроенный компонент.
        if !path.exists() {
            if let Ok(mut f) = std::fs::OpenOptions::new().create_new(true).write(true).open(&path) {
                if f.write_all(INPUT).is_err() {
                    return;
                }
            }
        }
        if std::fs::read(&path).ok().as_deref() != Some(INPUT) {
            return;
        }
        *guard = Command::new(path).arg(rules()).stdin(Stdio::piped()).creation_flags(0x08000000).spawn().ok();
    }
    if let Some(pipe) = guard.as_mut().and_then(|p| p.stdin.as_mut()) {
        let flags = [r.smart_auto, r.smart_switch, r.smart_word, r.smart_selection, r.smart_undo, r.smart_translit, r.smart_case, r.smart_dictionary, r.smart_apps, r.smart_code];
        let _ = writeln!(pipe, "{}", flags.map(|on| if on { '1' } else { '0' }).iter().collect::<String>());
    }
}
/// Собственное поле Smooth не экспортирует TextPattern.
pub fn internal(t: &mut smooth_core::edit::TextBox, r: &Relab) {
    if t.caret != t.len() || t.composing() {
        return;
    }
    let tail = t.text.trim_end();
    let word = tail.split_whitespace().next_back().unwrap_or("");
    if word.chars().count() < 3 || word.rsplit_once('.').is_some_and(|(_, ext)| {
        !ext.is_empty() && ext.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    }) {
        return;
    }
    let Some(new) = smooth_core::search::other_layout(word) else { return };
    let matches = |x: &str| {
        let low = x.to_lowercase();
        DATA.split_whitespace().any(|w| w == low)
    };
    if !matches(&new) || matches(word) {
        return;
    }
    let mut s = tail[..tail.len() - word.len()].to_owned();
    s.push_str(&new);
    s.push_str(&t.text[tail.len()..]);
    t.set(&s);
    if r.smart_switch
        && matches!(smooth_platform::keyboard::current_language_id() & 1023, 9 | 25)
        && new.chars().any(|c| c.is_alphabetic() && c.is_ascii() != (smooth_platform::keyboard::current_language_id() & 1023 == 9))
    {
        smooth_platform::keyboard::next();
    }
}
#[test]
fn own_search_rewrites_input() {
    let mut t = smooth_core::edit::TextBox::new(",kjryjn");
    let r = Relab { smart_switch: false, ..Relab::default() };
    internal(&mut t, &r);
    assert_eq!(t.text, "блокнот");
}
