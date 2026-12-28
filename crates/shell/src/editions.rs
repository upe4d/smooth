//! Переключение ярлыком. Не запускаем два владельца одной панели и одного профиля.
use crate::{guard, update, win};
use smooth_core::i18n::tr;
use smooth_platform::util;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::core::{Error, Result};
use windows::Win32::Foundation::E_FAIL;

fn fail() -> Error {
    Error::new(E_FAIL, tr("Could not switch editions"))
}
fn current() -> Option<(u32, PathBuf)> {
    let pid = win::instance()?;
    Some((pid, PathBuf::from(util::process_path(pid)?)))
}
fn same(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str()) || a.canonicalize().ok().zip(b.canonicalize().ok()).is_some_and(|(x, y)| x.as_os_str().eq_ignore_ascii_case(y.as_os_str()))
}

fn end(pid: u32, reason: win::Call) -> Result<()> {
    if win::instance() != Some(pid) || win::call(reason) != Some(pid) || !guard::ended(pid, Duration::from_secs(10)) {
        return Err(fail());
    }
    Ok(())
}

pub fn return_to_mod() -> Result<bool> {
    let Some((pid, path)) = current() else { return Ok(false) };
    if update::original().is_some_and(|other| same(&path, &other)) {
        end(pid, win::Call::Quit)?;
        return Ok(true);
    }
    Ok(false)
}

pub fn start_original(trial: bool) -> Result<()> {
    let dest = update::original().ok_or_else(fail)?;
    let v = update::installed().ok_or_else(|| Error::new(E_FAIL, tr("Get the official Smooth release")))?;
    let me = std::env::current_exe().map_err(|_| fail())?;
    if update::says(&dest).as_deref() != Some(&format!("{} {}", smooth_core::APP, v)) {
        return Err(fail());
    }
    let mut switched = false;
    if let Some((pid, path)) = current() {
        if same(&path, &dest) {
            win::call(win::Call::Show);
            return Ok(());
        }
        if !same(&path, &me) {
            return Err(fail());
        }
        end(pid, win::Call::Switch)?;
        switched = true;
    }
    // До первого запуска оригинала переведём старый формат настроек, если он ещё используется.
    let before = || -> Result<()> {
        if win::instance().is_some() {
            return Err(fail());
        }
        smooth_core::profile::load(&util::data_dir()).map_err(|e| Error::new(E_FAIL, e.to_string()))?;
        let mut child = Command::new(&dest).args(trial.then_some("--try")).spawn().map_err(|_| fail())?;
        for _ in 0..100 {
            if win::instance() == Some(child.id()) {
                return Ok(());
            }
            if child.try_wait().map_err(|_| fail())?.is_some() {
                return Err(fail());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        // Если запуск задержался, не прерываем его и не открываем вторую оболочку.
        Ok(())
    };
    let ok = before();
    if ok.is_err() && switched && win::instance().is_none() {
        let _ = Command::new(me).args(trial.then_some("--try")).spawn();
    }
    ok
}
