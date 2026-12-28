//! Остановка ожидания через системное событие. Закрытие настройки не блокирует поток интерфейса.
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{CreateEventW, SetEvent};

pub(crate) fn event() -> Option<OwnedHandle> {
    let h = unsafe { CreateEventW(None, true, false, None) }.ok()?;
    Some(unsafe { OwnedHandle::from_raw_handle(h.0) })
}

pub(crate) fn handle(h: &OwnedHandle) -> HANDLE {
    HANDLE(h.as_raw_handle())
}

pub struct Watch(Arc<OwnedHandle>);
impl Watch {
    pub(crate) fn start(name: &str, run: impl FnOnce(HANDLE) + Send + 'static) -> Option<Self> {
        let signal = Arc::new(event()?);
        let worker = signal.clone();
        crate::util::thread(name, move || run(handle(&worker)));
        Some(Self(signal))
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = unsafe { SetEvent(handle(&self.0)) };
    }
}
