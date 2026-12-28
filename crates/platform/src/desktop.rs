//! Определяем рабочий стол, не меняя его и не перемещая окна.
use crate::{
    util,
    watch::{event, handle, Watch},
    Post,
};
use windows::core::{GUID, HSTRING};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{ResetEvent, WaitForMultipleObjects, INFINITE};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
fn keys() -> Vec<String> {
    let mut keys = vec![format!(r"{EXPLORER}\VirtualDesktops")];
    let mut session = 0u32;
    if unsafe { ProcessIdToSessionId(std::process::id(), &mut session) }.is_ok() {
        keys.push(format!(r"{EXPLORER}\SessionInfo\{session}\VirtualDesktops"));
    }
    keys
}
fn from_bytes(bytes: &[u8]) -> Option<GUID> {
    let b = <[u8; 16]>::try_from(bytes).ok()?;
    (b != [0; 16]).then(|| GUID::from_u128(u128::from_be_bytes([b[3], b[2], b[1], b[0], b[5], b[4], b[7], b[6], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]])))
}
fn registry_id() -> Option<GUID> {
    let keys = keys();
    let value = |k: &str, name: &str| util::reg_bytes(HKEY_CURRENT_USER, k, name).and_then(|b| from_bytes(&b));
    keys.iter().find_map(|k| value(k, "CurrentVirtualDesktop")).or_else(|| keys.iter().find_map(|k| value(k, "VirtualDesktopIDs")))
}
fn focused_id() -> Option<GUID> {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() {
            return None;
        }
        let manager: IVirtualDesktopManager = CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL).ok()?;
        if !manager.IsWindowOnCurrentVirtualDesktop(h).ok()?.as_bool() {
            return None;
        }
        manager.GetWindowDesktopId(h).ok().filter(|id| *id != GUID::zeroed())
    }
}
pub fn current() -> Option<String> {
    registry_id().or_else(focused_id).map(|id| format!("{id:?}"))
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}
fn listen(stop: HANDLE, post: Post<()>) -> Option<()> {
    let mut targets = vec![];
    for path in keys() {
        let mut key = HKEY::default();
        let event = event()?;
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, KEY_NOTIFY, &mut key) }.is_ok() {
            targets.push((Key(key), event));
        }
    }
    let arm = |i: usize| {
        let (key, signal) = targets.get(i)?;
        unsafe {
            ResetEvent(handle(signal)).ok()?;
            RegNotifyChangeKeyValue(key.0, false, REG_NOTIFY_CHANGE_LAST_SET, Some(handle(signal)), true).ok().ok()
        }
    };
    if targets.is_empty() {
        return None;
    }
    let mut handles = vec![stop];
    for (i, (_, e)) in targets.iter().enumerate() {
        arm(i)?;
        handles.push(handle(e));
    }
    post(());
    loop {
        let value = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        if value == WAIT_OBJECT_0 {
            return Some(());
        }
        let i = value.0.checked_sub(WAIT_OBJECT_0.0 + 1)? as usize;
        arm(i)?;
        post(());
    }
}

pub fn watch(post: Post<()>) -> Option<Watch> {
    Watch::start("virtual-desktop", move |stop| {
        let _ = listen(stop, post);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_shell_follow_the_same_byte_order() {
        let id = from_bytes(&[0x78, 0x56, 0x34, 0x12, 2, 1, 4, 3, 5, 6, 7, 8, 9, 10, 11, 12]).unwrap();
        assert_eq!(id, GUID::from_u128(0x12345678_0102_0304_0506_0708090a0b0c));
        for n in [0, 8, 16, 32] {
            assert!(from_bytes(&vec![0; n]).is_none());
        }
    }
    #[test]
    #[ignore = "requires a Windows desktop"]
    fn check_live_desktop() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        assert!(current().is_some_and(|id| !id.is_empty()));
    }
}
