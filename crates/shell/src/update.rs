//! В форке официальный канал обслуживает только Smooth-Original.exe.
//! Запущенный мод не заменяется и не перезапускается.
use crate::jobs::{Link, Msg};
use smooth_core::i18n::tr;
use smooth_core::release::{self, Release, Version, LARGEST, REPO};
use smooth_platform::util::{sha256, thread};
use smooth_platform::web;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

const ORIGINAL: &str = "Smooth-Original.exe";
pub enum Answer {
    Newest(Release, Option<Version>),
    Nothing,
    Silence,
}

pub fn memory_file() -> PathBuf {
    crate::app::file("relab-updates.json")
}

fn sibling(me: &Path) -> Option<PathBuf> {
    let name = me.file_name()?.to_str()?;
    // Если кто-то переименовал сам мод, никогда не выбираем его целью обновления.
    if name.eq_ignore_ascii_case(ORIGINAL) || name.eq_ignore_ascii_case("Smooth-Original.pending.exe") || name.eq_ignore_ascii_case("Smooth-Original.previous.exe") {
        return None;
    }
    Some(me.with_file_name(ORIGINAL))
}

pub fn original() -> Option<PathBuf> {
    sibling(&std::env::current_exe().ok()?)
}

pub fn installed() -> Option<Version> {
    original().and_then(|path| smooth_platform::wins::smooth_version(&path))
}

/// GitHub shows a private repository only to those who have signed in, and `gh` has, if it is there.
/// Smooth itself never sees a password or a token.
fn gh(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("gh").arg("api").args(args).stdin(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).output().ok()?;
    out.status.success().then_some(out.stdout)
}

pub fn look(link: &Link) {
    let link = link.clone();
    thread("update", move || {
        let path = format!("repos/{REPO}/releases/latest");
        let text = match web::get(&format!("https://api.github.com/{path}")) {
            Err(e) if web::missing(&e) => Ok(gh(&[&path]).map(|b| String::from_utf8_lossy(&b).into_owned())),
            r => r.map(Some),
        };
        link.send(Msg::Release(match text {
            Ok(t) => t.and_then(|t| release::read(&t)).map_or(Answer::Nothing, |r| Answer::Newest(r, installed())),
            Err(_) => Answer::Silence,
        }));
    });
}

/// Вызывается только кнопкой установки. Проверка при старте ничего не скачивает.
pub fn fetch(link: &Link, r: Release) {
    let link = link.clone();
    thread("update", move || {
        let done = bytes(&link, &r).and_then(|b| {
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            replace(&me, &b, &r).map(|()| r.version)
        });
        link.send(Msg::Updated(done));
    });
}
fn bytes(link: &Link, r: &Release) -> Result<Vec<u8>, String> {
    let mut told = 0;
    let part = |n: usize| {
        let p = (n as u64 * 100 / r.size.max(1)).min(100);
        if p >= told + 2 {
            told = p;
            link.send(Msg::Fetched(p as f32 / 100.0));
        }
    };
    let b = match web::fetch(&r.url, LARGEST as usize, part) {
        Err(e) if web::missing(&e) => {
            let path = r.api.strip_prefix("https://api.github.com/").unwrap_or(&r.api);
            gh(&["-H", "Accept: application/octet-stream", path]).ok_or(e.message())?
        }
        b => b.map_err(|e| e.message())?,
    };
    if b.len() as u64 != r.size || sha256(&b) != r.sum {
        return Err(tr("What arrived is not what was published").into());
    }
    Ok(b)
}

fn protected() -> String {
    tr("The original file is unavailable or in use").into()
}

fn replace(me: &Path, bytes: &[u8], r: &Release) -> Result<(), String> {
    use std::io::Write;
    let target = sibling(me).ok_or_else(protected)?;
    let temp = target.with_extension("pending.exe");
    let previous = target.with_extension("previous.exe");
    if bytes.len() as u64 != r.size || sha256(bytes) != r.sum {
        return Err(tr("What arrived is not what was published").into());
    }
    // Не перезаписываем неизвестные файлы или ссылки с совпадающими именами.
    let present = target.try_exists().map_err(|e| e.to_string())?;
    if present && (target.is_symlink() || smooth_platform::wins::smooth_version(&target).is_none_or(|v| v >= r.version)) {
        return Err(protected());
    }
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e| e.to_string())?;
    let write = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    let result = (|| {
        write.map_err(|e| e.to_string())?;
        if smooth_platform::wins::smooth_version(&temp) != Some(r.version) || says(&temp).as_deref() != Some(&format!("{} {}", smooth_core::APP, r.version)) {
            return Err(tr("The new version does not start on this computer").into());
        }
        if present {
            if previous.is_symlink() || previous.exists() && smooth_platform::wins::smooth_version(&previous).is_none() {
                return Err(protected());
            }
            let old = std::fs::read(&target).map_err(|e| e.to_string())?;
            if previous.with_extension("tmp").exists() || previous.with_extension("tmp").is_symlink() {
                return Err(protected());
            }
            // Сохраняем предыдущий оригинал отдельно. Запущенную сборку не затрагиваем.
            smooth_core::store::write_atomic(&previous, &old).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&temp, &target).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

/// What a program answers to `--version`, if it does so within a moment.
pub(super) fn says(exe: &Path) -> Option<String> {
    let mut p = Command::new(exe).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().ok()?;
    // Whoever looks for viruses wants to see a new program first, and may take a while.
    let end = wait(&mut p, Duration::from_secs(20));
    if end.is_none() {
        let _ = p.kill();
    }
    let out = p.wait_with_output().ok()?;
    end.filter(|ok| *ok).map(|_| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
/// `Some(true)`: it has ended well. `None`: it is still running after that time.
fn wait(p: &mut Child, time: Duration) -> Option<bool> {
    let since = Instant::now();
    loop {
        if let Ok(Some(s)) = p.try_wait() {
            return Some(s.success());
        }
        if since.elapsed() > time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_is_never_the_running_program() {
        let exe = Path::new(r"C:\Some.folder\smooth.exe");
        let orig = sibling(exe).unwrap();
        assert_eq!(orig, Path::new(r"C:\Some.folder\Smooth-Original.exe"));
        assert!(sibling(&orig).is_none());
        assert!(sibling(Path::new("SMOOTH-ORIGINAL.EXE")).is_none());
        assert!(sibling(&orig.with_extension("pending.exe")).is_none());
        assert!(sibling(&orig.with_extension("previous.exe")).is_none());
    }
    #[test]
    fn a_wrong_file_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("smooth-companion-test-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        let exe = dir.join("smooth.exe");
        let target = sibling(&exe).unwrap();
        std::fs::write(&exe, b"mod").unwrap();
        let input = b"not a program";
        let mut r = Release { version: Version(9, 9, 9), notes: vec![], url: String::new(), api: String::new(), size: input.len() as u64, sum: String::new(), page: String::new() };
        assert!(replace(&exe, input, &r).is_err());
        r.sum = sha256(input);
        assert!(replace(&exe, input, &r).is_err());
        assert!(!target.exists());
        std::fs::write(&target, b"unrelated file").unwrap();
        assert!(replace(&exe, input, &r).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"mod");
        assert_eq!(std::fs::read(&target).unwrap(), b"unrelated file");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "Set SMOOTH_VERIFIED_ORIGINAL to the official 0.6.0 Windows binary"]
    fn install_official_release_without_replacing_mod() {
        let b = std::fs::read(std::env::var_os("SMOOTH_VERIFIED_ORIGINAL").unwrap()).unwrap();
        let r = Release {
            version: Version(0, 6, 0),
            notes: vec![],
            url: String::new(),
            api: String::new(),
            size: 4145664,
            sum: "bf679294d0c67624f6a3b18cb7696f0d0abe8dab573194613a09f0adfe42cfc8".into(),
            page: String::new(),
        };
        let dir = std::env::temp_dir().join(format!("smooth-verified-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        let me = dir.join("smooth.exe");
        let orig = sibling(&me).unwrap();
        std::fs::write(&me, b"mod").unwrap();
        let result = replace(&me, &b, &r);
        assert_eq!(std::fs::read(&me).unwrap(), b"mod");
        result.unwrap();
        assert_eq!(sha256(&std::fs::read(&orig).unwrap()), r.sum);
        assert_eq!(smooth_platform::wins::smooth_version(&orig), Some(r.version));
        assert!(replace(&me, &b, &r).is_err());
        assert_eq!(std::fs::read(&me).unwrap(), b"mod");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
