//! Активная раскладка именно окна ввода, а не потока панели Smooth.
use crate::util::hwnd;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SISO639LANGNAME, LOCALE_SLOCALIZEDDISPLAYNAME};
use windows::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayoutList, HKL};
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, PostMessageW, WM_INPUTLANGCHANGEREQUEST};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flag {
    Russia,
    UnitedStates,
    UnitedKingdom,
    #[default]
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub language_id: u16,
    pub code: String,
    pub name: String,
    pub flag: Flag,
}
impl Layout {
    /// При потере фокуса на мгновение оставляем последнее известное значение.
    pub fn updated(&self, id: u16) -> Option<Self> {
        (id != 0 && id != self.language_id).then(|| from_language_id(id))
    }
}
impl Default for Layout {
    fn default() -> Self {
        Self { language_id: 0, code: "—".into(), name: "Раскладка недоступна".into(), flag: Flag::Other }
    }
}
fn locale(id: u16, field: u32) -> Option<String> {
    let mut buffer = [0u16; 128];
    let n = unsafe { GetLocaleInfoW(u32::from(id), field, Some(&mut buffer)) };
    (n > 1).then(|| String::from_utf16_lossy(&buffer[..n.saturating_sub(1) as usize]))
}
pub fn from_language_id(id: u16) -> Layout {
    if id == 0 {
        return Layout::default();
    }
    let flag = match id {
        0x0419 => Flag::Russia,
        0x0409 => Flag::UnitedStates,
        0x0809 => Flag::UnitedKingdom,
        _ => Flag::Other,
    };
    let code = locale(id, LOCALE_SISO639LANGNAME).map(|s| s.to_uppercase()).unwrap_or_else(|| format!("{id:04X}"));
    let name = locale(id, LOCALE_SLOCALIZEDDISPLAYNAME).unwrap_or_else(|| code.clone());
    Layout { language_id: id, code, name, flag }
}
pub fn current() -> Layout {
    from_language_id(current_language_id())
}

/// Для обычной сверки достаточно идентификатора без выделения строк и чтения локали.
pub fn current_language_id() -> u16 {
    window_language_id(unsafe { GetForegroundWindow() })
}

fn window_language_id(foreground: HWND) -> u16 {
    if foreground.is_invalid() {
        return 0;
    }
    active(foreground).map_or(0, |(_, id)| id as u16)
}

fn installed() -> Vec<isize> {
    unsafe {
        let mut v = vec![HKL::default(); GetKeyboardLayoutList(None).max(0) as usize];
        let n = GetKeyboardLayoutList(Some(&mut v));
        v.iter().take(n.max(0) as usize).map(|l| l.0 as isize).collect()
    }
}

/// The window with the keyboard and its layout, if available.
fn active(front: HWND) -> Option<(isize, isize)> {
    unsafe {
        let thread = GetWindowThreadProcessId(front, None);
        if thread == 0 {
            return None;
        }
        // The frame of a Store app belongs to another program than what is typed in.
        let mut i = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        let h = if GetGUIThreadInfo(thread, &mut i).is_ok() && !i.hwndFocus.is_invalid() { i.hwndFocus } else { front };
        layout(h).map(|l| (h.0 as isize, l))
    }
}

fn layout(h: HWND) -> Option<isize> {
    unsafe {
        let mut b = [0u16; 32];
        let n = GetClassNameW(h, &mut b);
        // A console window claims to belong to the program in it, which knows nothing of the layout.
        let console = String::from_utf16_lossy(&b[..n.max(0) as usize]) == "ConsoleWindowClass";
        let ime = if console { ImmGetDefaultIMEWnd(h) } else { HWND::default() };
        let thread = GetWindowThreadProcessId(if ime.is_invalid() { h } else { ime }, None);
        if thread == 0 {
            return None;
        }
        let l = GetKeyboardLayout(thread).0 as isize;
        (l != 0).then_some(l)
    }
}

fn after(all: &[isize], now: isize) -> Option<isize> {
    let at = all.iter().position(|l| *l == now).map_or(0, |i| i + 1);
    all.get(at % all.len().max(1)).copied().filter(|l| *l != now)
}

/// Give the window being typed in its next layout. Windows does not allow it for programs run as administrator.
pub fn next() {
    if let Some((h, to)) = active(unsafe { GetForegroundWindow() }).and_then(|(h, now)| Some((h, after(&installed(), now)?))) {
        ask(h, to);
    }
}
// Проверяем, что выбранная раскладка всё ещё установлена.
pub fn choices() -> Vec<(isize,String)> {
    installed().into_iter().map(|id| (id, from_language_id(id as u16).name)).collect()
}
pub fn choose(id:isize) {
    if installed().contains(&id) {
        if let Some((h,_))=active(unsafe {GetForegroundWindow()}) {ask(h,id);}
    }
}
fn ask(h: isize, to: isize) {
    let _ = unsafe { PostMessageW(Some(hwnd(h)), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(to)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn next_goes_round() {
        assert_eq!((after(&[1, 2], 1), after(&[1, 2], 2), after(&[1, 2], 9)), (Some(2), Some(1), Some(1)));
        assert_eq!((after(&[1], 1), after(&[], 1)), (None, None));
    }

    /// Изолированное окно принимает реальные запросы Windows и возвращается к исходной раскладке.
    #[test]
    #[ignore = "requires two installed Windows keyboard layouts"]
    fn switch_hidden_test_window() {
        use std::time::{Duration, Instant};
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::*;
        let all = installed();
        assert!(all.len() >= 2);
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || unsafe {
            let h = CreateWindowExW(Default::default(), w!("STATIC"), None, WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap();
            tx.send(h.0 as isize).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                if m.message == WM_APP {
                    break;
                }
                DispatchMessageW(&m);
            }
            DestroyWindow(h).unwrap();
        });
        let h = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let start = layout(hwnd(h)).unwrap();
        let target = after(&all, start).unwrap();
        let mut ids = Vec::new();
        for to in [target, start] {
            ask(h, to);
            let until = Instant::now() + Duration::from_secs(2);
            while Instant::now() < until && layout(hwnd(h)) != Some(to) {
                std::thread::sleep(Duration::from_millis(5));
            }
            ids.push(window_language_id(hwnd(h)));
        }
        unsafe { PostMessageW(Some(hwnd(h)), WM_APP, WPARAM(0), LPARAM(0)) }.unwrap();
        worker.join().unwrap();
        assert_eq!(ids, [target as u16, start as u16]);
    }

    #[test]
    fn layout_sync_ignores_missing_focus_and_duplicate_notifications() {
        let ru = from_language_id(0x0419);
        assert!(ru.updated(window_language_id(Default::default())).is_none());
        assert!(ru.updated(0x0419).is_none());
        let us = ru.updated(0x0409).unwrap();
        assert_eq!(us.flag, Flag::UnitedStates);
        assert!(us.updated(0).is_none());
        let uk = us.updated(0x0809).unwrap();
        assert_eq!(uk.flag, Flag::UnitedKingdom);
        assert_eq!(uk.updated(0x0419).unwrap(), ru);
    }
    #[test]
    fn russian_and_english_are_distinct() {
        let ru = from_language_id(0x0419);
        let us = from_language_id(0x0409);
        let uk = from_language_id(0x0809);
        assert_eq!((ru.code.as_str(), ru.flag), ("RU", Flag::Russia));
        assert_eq!((us.code.as_str(), us.flag), ("EN", Flag::UnitedStates));
        assert_eq!((uk.code.as_str(), uk.flag), ("EN", Flag::UnitedKingdom));
    }
    #[test]
    fn other_languages_and_no_input_do_not_fake_english() {
        assert_eq!(from_language_id(0x0407).code, "DE");
        assert_eq!(from_language_id(0).code, "—");
        assert_eq!(from_language_id(0).flag, Flag::Other);
    }
}
