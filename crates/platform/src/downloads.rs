//! Tells when a download is complete, from what happens to the names in the folder for them.
use crate::watch::{event, handle, Watch};
use crate::Post;
use smooth_core::downloads::complete;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::{ResetEvent, WaitForMultipleObjects, INFINITE};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::UI::Shell::FOLDERID_Downloads;

#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub path: String,
    pub bytes: u64,
}

/// Names that changed: what happened, and to which.
fn changes(b: &[u8]) -> Vec<(FILE_ACTION, String)> {
    let word = |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    let (mut at, mut out) = (0, vec![]);
    while let (Some(next), Some(action), Some(len)) = (word(at), word(at + 4), word(at + 8)) {
        let Some(name) = b.get(at + 12..at + 12 + len as usize) else { break };
        out.push((FILE_ACTION(action), String::from_utf16_lossy(&name.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())));
        if next == 0 {
            break;
        }
        at += next as usize;
    }
    out
}

/// Следим только за переименованиями завершённых загрузок. История папки при запуске не сканируется.
pub fn watch(post: Post<Download>) -> Option<Watch> {
    Watch::start("downloads", move |stop| {
        if let Some(dir) = crate::apps::known_dir(&FOLDERID_Downloads) {
            let _ = listen(stop, dir, post, || {});
        }
    })
}

fn listen(stop: HANDLE, dir: PathBuf, post: Post<Download>, ready: impl FnOnce()) -> Option<()> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    let flags = FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED;
    let h = unsafe { CreateFileW(&HSTRING::from(dir.as_os_str()), FILE_LIST_DIRECTORY.0, share, None, OPEN_EXISTING, flags, None) }.ok()?;
    let _folder = unsafe { OwnedHandle::from_raw_handle(h.0) };
    let done = event()?;
    let mut buffer = vec![0u32; 4096];
    let mut from = String::new();
    let mut notify = Some(ready);
    loop {
        let mut io = OVERLAPPED { hEvent: handle(&done), ..Default::default() };
        let mut n = 0u32;
        unsafe {
            ResetEvent(io.hEvent).ok()?;
            ReadDirectoryChangesW(h, buffer.as_mut_ptr().cast(), size_of_val(&buffer[..]) as u32, false, FILE_NOTIFY_CHANGE_FILE_NAME, None, Some(&mut io), None).ok()?;
            if let Some(f) = notify.take() {
                f();
            }
            let woke = WaitForMultipleObjects(&[stop, io.hEvent], false, INFINITE);
            if woke.0 != WAIT_OBJECT_0.0 + 1 {
                // Отмена асинхронна. Держим буфер и OVERLAPPED до фактического завершения.
                let _ = CancelIoEx(h, Some(&io));
                let _ = GetOverlappedResult(h, &io, &mut n, true);
                return Some(());
            }
            GetOverlappedResult(h, &io, &mut n, true).ok()?;
        }
        if n == 0 {
            from.clear();
            continue;
        }
        let bytes: Vec<u8> = buffer.iter().flat_map(|w| w.to_le_bytes()).take(n as usize).collect();
        for (action, name) in changes(&bytes) {
            match action {
                FILE_ACTION_RENAMED_OLD_NAME => from = name,
                FILE_ACTION_RENAMED_NEW_NAME if complete(&std::mem::take(&mut from), &name) => {
                    let path = dir.join(name);
                    if let Ok(meta) = path.symlink_metadata() {
                        if meta.is_file() {
                            post(Download { path: path.to_string_lossy().into_owned(), bytes: meta.len() });
                        }
                    }
                }
                _ => from.clear(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_finished_download_and_stopping_releases_the_folder() {
        use std::{
            fs,
            sync::{mpsc, Arc},
            time::Duration,
        };
        let folder = std::env::temp_dir().join(format!("smooth-download-test-{}-{}", std::process::id(), crate::util::now()));
        fs::create_dir(&folder).unwrap();
        let (ready, start) = mpsc::channel();
        let (sent, rx) = mpsc::channel();
        let (finished, end) = mpsc::channel();
        let path = folder.clone();
        let guard = Watch::start("download-test", move |stop| {
            let ok = listen(
                stop,
                path,
                Arc::new(move |d| {
                    let _ = sent.send(d);
                }),
                move || {
                    let _ = ready.send(());
                },
            );
            let _ = finished.send(ok);
        })
        .unwrap();
        let wait = Duration::from_secs(5);
        start.recv_timeout(wait).unwrap();
        let tmp = folder.join("note.txt.crdownload");
        let done = folder.join("note.txt");
        fs::write(&tmp, b"hello").unwrap();
        fs::rename(&tmp, &done).unwrap();
        let msg = rx.recv_timeout(wait).unwrap();
        assert_eq!(msg.path, done.to_string_lossy());
        assert_eq!(msg.bytes, 5);
        drop(guard);
        assert!(end.recv_timeout(wait).unwrap().is_some());
        assert!(rx.try_recv().is_err());
        fs::remove_file(done).unwrap();
        fs::remove_dir(folder).unwrap();
    }
    #[test]
    fn reads_what_windows_writes_down() {
        let entry = |next: u32, action: u32, name: &str| {
            let name: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
            [&next.to_le_bytes()[..], &action.to_le_bytes(), &(name.len() as u32).to_le_bytes(), &name].concat()
        };
        let two = [entry(16, 4, "ab"), entry(0, 5, "ż.pdf")].concat();
        assert_eq!(changes(&two), [(FILE_ACTION_RENAMED_OLD_NAME, "ab".into()), (FILE_ACTION_RENAMED_NEW_NAME, "ż.pdf".into())]);
        assert!(changes(&[]).is_empty() && changes(&two[..9]).is_empty());
        assert_eq!(changes(&two[..20]).len(), 1, "cut off in the middle");
    }
}
