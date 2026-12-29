//! Один профиль для двух сборок. Оригинал читает простой порядок блоков и плоский
//! список «Пуска». В relab.toml остаётся только то, чего у него нет.
use crate::config::{Config, Island, KeyboardIndicator};
use crate::relab::Relab;
use crate::start::{Folder, Pin, StartPins, Tile};
use crate::store;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Extras {
    settings: Relab,
    keyboard_indicator: KeyboardIndicator,
    show_greeting: bool,
    clipboard: Option<Position>,
    #[serde(default)]
    folders: Vec<Folder>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Position {
    index: usize,
    before: Option<Island>,
    after: Option<Island>,
}

impl Extras {
    fn extract(c: &Config) -> Self {
        let order = &c.bar.order;
        let clipboard = order.iter().position(|i| *i == Island::Clipboard).map(|index| Position { index, before: order.get(index + 1).copied(), after: index.checked_sub(1).map(|i| order[i]) });
        let folders = c
            .bar
            .start_pins
            .iter()
            .flat_map(|p| &p.0)
            .filter_map(|p| match p {
                Pin::Folder(f) => Some(f.clone()),
                Pin::App(_) => None,
            })
            .collect();
        Self { settings: c.relab.clone(), keyboard_indicator: c.bar.keyboard_indicator, show_greeting: c.bar.show_greeting, clipboard, folders }
    }

    fn apply(self, c: &mut Config) {
        c.relab = self.settings;
        c.bar.keyboard_indicator = self.keyboard_indicator;
        c.bar.show_greeting = self.show_greeting;
        let order = &mut c.bar.order;
        order.retain(|i| !matches!(i, Island::Clipboard | Island::Gpu));
        if let Some(pos) = self.clipboard {
            let at = |i| order.iter().position(|e| *e == i);
            let index = pos.after.and_then(at).map(|i| i + 1).or_else(|| pos.before.and_then(at)).unwrap_or(pos.index.min(order.len()));
            order.insert(index, Island::Clipboard);
        }
        if let Some(start) = &mut c.bar.start_pins {
            regroup(start, self.folders);
        }
        c.repair();
    }
}

// Если в оригинале открепили приложение, не возвращаем его из старой папки.
// Новые значки остаются на своих местах. Для папки важна позиция первого участника.
fn regroup(start: &mut StartPins, folders: Vec<Folder>) {
    if folders.is_empty() {
        return;
    }
    let members: HashMap<_, _> = folders.iter().enumerate().flat_map(|(i, f)| f.apps.iter().map(move |a| (a.as_str(), i))).collect();
    let mut placed = HashMap::new();
    let mut result = Vec::new();
    for pin in std::mem::take(&mut start.0) {
        let Pin::App(id) = pin else {
            result.push(pin);
            continue;
        };
        let Some(&group) = members.get(id.as_str()) else {
            result.push(Pin::App(id));
            continue;
        };
        let i = *placed.entry(group).or_insert_with(|| {
            let f = &folders[group];
            result.push(Pin::Folder(Folder { id: f.id, name: f.name.clone(), apps: Vec::new() }));
            result.len() - 1
        });
        if let Pin::Folder(f) = &mut result[i] {
            f.apps.push(id);
        }
    }
    start.0 = result;
}

fn modern(t: &toml::Table) -> bool {
    t.contains_key("relab")
        || t.get("bar").and_then(|b| b.as_table()).is_some_and(|b| {
            b.contains_key("keyboard_indicator")
                || b.contains_key("show_greeting")
                || b.get("order").and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|x| matches!(x.as_str(), Some("clipboard" | "gpu"))))
                || b.get("start_pins").and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|x| x.is_table()))
        })
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read(path) {
        Ok(b) if b.starts_with(&[255, 254]) => String::from_utf16(&b[2..].chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect::<Vec<_>>()).map(Some).map_err(invalid),
        Ok(b) => String::from_utf8(b.strip_prefix(&[239, 187, 191]).unwrap_or(&b).to_vec()).map(Some).map_err(invalid),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn invalid(_: impl std::fmt::Display) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "Invalid Smooth settings. The files have been left untouched.")
}

pub fn load(dir: &Path) -> io::Result<Config> {
    let source = read(&dir.join("config.toml"))?.unwrap_or_default();
    let table = source.parse::<toml::Table>().map_err(invalid)?;
    let mut c = Config::parse(&source);
    if modern(&table) {
        // Перенос предыдущего формата обратим. Порядок записи защищает от прерывания
        // между файлами: пока общий файл старый, данные берутся именно из него.
        let backup = dir.join("config.before-relab.toml");
        if !backup.exists() {
            store::write_atomic(&backup, source.as_bytes())?;
        }
        save(dir, &c)?;
    } else if let Some(raw) = read(&dir.join("relab.toml"))? {
        let extra: Extras = toml::from_str(&raw).map_err(invalid)?;
        extra.apply(&mut c);
    }
    Ok(c)
}

fn common(c: &Config) -> io::Result<toml::Table> {
    let mut flat = c.clone();
    flat.bar.order.retain(|i| !matches!(i, Island::Clipboard | Island::Gpu));
    if let Some(pins) = &mut flat.bar.start_pins {
        pins.0 = pins
            .flat_tiles()
            .into_iter()
            .filter_map(|t| match t {
                Tile::App(a) => Some(Pin::App(a)),
                Tile::Folder(_) => None,
            })
            .collect();
    }
    let mut data = toml::to_string_pretty(&flat).map_err(invalid)?.parse::<toml::Table>().map_err(invalid)?;
    data.remove("relab");
    let bar = data.get_mut("bar").and_then(|t| t.as_table_mut()).ok_or_else(|| invalid("missing bar"))?;
    bar.remove("keyboard_indicator");
    bar.remove("show_greeting");
    Ok(data)
}

// Обновляем только изменённые настройки, сохраняя неизвестные поля будущих версий.
fn merge(mut old: toml::Table, before: &toml::Table, after: toml::Table) -> toml::Table {
    old.remove("relab");
    if let Some(bar) = old.get_mut("bar").and_then(|t| t.as_table_mut()) {
        bar.remove("keyboard_indicator");
        bar.remove("show_greeting");
    }
    for (section, value) in after {
        let Some(fresh) = value.as_table() else { continue };
        let prev = before.get(&section).and_then(|t| t.as_table());
        let Some(target) = old.get_mut(&section).and_then(|v| v.as_table_mut()) else {
            old.insert(section, value);
            continue;
        };
        if let Some(prev) = prev {
            for k in prev.keys().filter(|k| !fresh.contains_key(*k)) {
                target.remove(k);
            }
        }
        for (k, v) in fresh {
            let legacy = section == "bar"
                && (k == "order" || k == "start_pins")
                && target.get(k).and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|x| x.is_table() || k == "order" && matches!(x.as_str(), Some("clipboard" | "gpu"))));
            if legacy || prev.and_then(|m| m.get(k)) != Some(v) || !target.contains_key(k) {
                target.insert(k.clone(), v.clone());
            }
        }
    }
    old
}

pub fn save(dir: &Path, c: &Config) -> io::Result<()> {
    let path = dir.join("config.toml");
    let extra = dir.join("relab.toml");
    let raw = read(&path)?.unwrap_or_default();
    let old = raw.parse::<toml::Table>().map_err(invalid)?;
    let before = common(&Config::parse(&raw))?;
    let data = merge(old.clone(), &before, common(c)?);
    let primary = toml::to_string_pretty(&data).map_err(invalid)?;
    let secondary = toml::to_string_pretty(&Extras::extract(c)).map_err(invalid)?;
    if read(&extra)?.as_deref() != Some(&secondary) {
        store::write_atomic(&extra, secondary.as_bytes())?;
    }
    if data != old {
        store::write_atomic(&path, primary.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    struct Sample(PathBuf);
    impl Sample {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!("smooth-split-{tag}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Sample {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn tools_survive_restart() {
        let d = Sample::new("tools");
        let mut c = Config::default();
        c.relab.aliases = "г=gh".into();
        c.relab.memo = "план".into();
        c.relab.units = true;
        save(&d.0,&c).unwrap();
        assert_eq!(load(&d.0).unwrap().relab,c.relab);
        assert!(!std::fs::read_to_string(d.0.join("config.toml")).unwrap().contains("план"));
    }
    #[test]
    fn original_settings_and_mod_settings_do_not_overwrite_one_another() {
        let d = Sample::new("roundtrip");
        let p = d.0.join("config.toml");
        let mut c =
            Config::parse("[bar]\norder=['apps','clipboard','pill','status']\nkeyboard_indicator='text'\nshow_greeting=false\npins=['a','b']\nstart_pins=['a','b','c']\n[relab]\nlayout_search=false");
        c.relab.appearance.target(None).transparency = Some(100);
        c.relab.appearance.target(Some(crate::config::Island::Status)).colors.insert("clock".into(), 0x123456);
        let start = c.bar.start_pins.as_mut().unwrap();
        assert!(start.group(&Tile::App("b".into()), &Tile::App("a".into()), "Tools"));
        c.relab.pins_by_desktop.insert("office".into(), vec!["c".into()]);
        c.save(&p).unwrap();
        let initial = std::fs::read(&p).unwrap();
        assert_eq!(load(&d.0).unwrap(), c);
        assert_eq!(std::fs::read(d.0.join("config.before-relab.toml")).unwrap(), initial);
        let mut official: toml::Table = read(&p).unwrap().unwrap().parse().unwrap();
        assert!(!modern(&official));
        let b = official.get_mut("bar").unwrap().as_table_mut().unwrap();
        assert_eq!(b["order"].clone().try_into::<Vec<String>>().unwrap(), ["apps", "pill", "status"]);
        assert_eq!(b["start_pins"].clone().try_into::<Vec<String>>().unwrap(), ["a", "b", "c"]);
        // Имитируем запись оригиналом: меняем тему, порядок и закрепления. Неизвестные ключи исчезают.
        b.insert("start_pins".into(), toml::Value::try_from(["new", "b", "c"]).unwrap());
        b.insert("pins".into(), toml::Value::try_from(["b", "a"]).unwrap());
        b.insert("order".into(), toml::Value::try_from(["status", "apps", "pill"]).unwrap());
        b.insert("future".into(), toml::Value::Boolean(true));
        b.insert("edge".into(), toml::Value::String("top".into()));
        let updated = toml::to_string_pretty(&official).unwrap();
        std::fs::write(&p, &updated).unwrap();
        let mut restored = load(&d.0).unwrap();
        assert_eq!(restored.bar.pins.as_ref().unwrap(), &["b", "a"]);
        assert_eq!(restored.bar.edge, crate::config::Edge::Top);
        assert_eq!(restored.bar.order, [Island::Status, Island::Apps, Island::Clipboard, Island::Pill]);
        let pins = restored.bar.start_pins.as_ref().unwrap();
        assert_eq!(pins.folder(1).unwrap().apps, ["b"]);
        assert!(!pins.contains("a") && pins.contains("new"));
        assert!(!restored.bar.show_greeting);
        assert_eq!(restored.bar.keyboard_indicator, KeyboardIndicator::Text);
        assert_eq!(restored.relab, c.relab);
        restored.relab.smart_enabled = true;
        save(&d.0, &restored).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), updated);
        restored.bar.edge = crate::config::Edge::Bottom;
        save(&d.0, &restored).unwrap();
        let raw = std::fs::read_to_string(&p).unwrap();
        assert!(raw.contains("future = true"));
        assert_eq!(Config::parse(&raw).bar.edge, crate::config::Edge::Bottom);
        assert_eq!(load(&d.0).unwrap(), restored);
    }
    #[test]
    fn bad_toml_never_resets_existing_settings() {
        let d = Sample::new("bad");
        let p = d.0.join("config.toml");
        std::fs::write(&p, "[broken").unwrap();
        assert!(load(&d.0).is_err());
        assert!(save(&d.0, &Config::default()).is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "[broken");
        assert!(!d.0.join("relab.toml").exists());
    }
    #[test]
    #[ignore = "Set SMOOTH_TEST_PROFILE to a saved config.toml"]
    fn real_profile_shared_with_original() {
        let before = std::fs::read_to_string(std::env::var_os("SMOOTH_TEST_PROFILE").unwrap()).unwrap();
        let d = Sample::new("actual");
        let p = d.0.join("config.toml");
        std::fs::write(&p, &before).unwrap();
        let expected = Config::parse(&before);
        let c = load(&d.0).unwrap();
        assert!(expected == c);
        let plain = read(&p).unwrap().unwrap();
        assert!(!modern(&plain.parse().unwrap()));
        assert!(load(&d.0).unwrap() == expected);
        let mut original = Config::parse(&plain);
        original.bar.labels ^= true;
        let mut updated = common(&original).unwrap();
        updated.remove("relab");
        std::fs::write(&p, toml::to_string_pretty(&updated).unwrap()).unwrap();
        let mut expected = expected;
        expected.bar.labels ^= true;
        assert!(load(&d.0).unwrap() == expected);
    }
}
