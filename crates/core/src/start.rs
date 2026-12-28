//! The pinned grid in Start. Folder ids survive a rename, a move and changes to shortcuts.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StartPins(pub Vec<Pin>);

/// An app is still a string, so old lists of ids work as they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Pin {
    App(String),
    Folder(Folder),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u32,
    pub name: String,
    pub apps: Vec<String>,
}

/// A drag refers to an item, never to its position in a list that may change under the pointer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    App(String),
    Folder(u32),
}

/// A boundary before the given slot, or the shortcut at that slot in the displayed grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Between(usize),
    Over(usize),
}

impl Zone {
    /// Fractions of the cell width and height. Leave the gutters free for insertion.
    pub fn at(slot: usize, x: f32, y: f32) -> Self {
        if (0.25..=0.75).contains(&x) && (0.1..=0.9).contains(&y) {
            Self::Over(slot)
        } else {
            Self::Between(slot + usize::from(x > 0.5))
        }
    }
}

/// Indices in a target refer to the unmodified grid, even while the neighbours slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Cancel,
    Insert,
    Wait(usize),
    Group(usize),
    Out,
}

pub struct Drag {
    pub folder: Option<u32>,
    pub tiles: Vec<Tile>,
    pub from: usize,
    pub gap: usize,
    pub target: Target,
}

impl Drag {
    pub fn new(pins: &StartPins, folder: Option<u32>, pin: &Tile) -> Option<Self> {
        let tiles = pins.tiles(folder)?;
        let from = tiles.iter().position(|t| t == pin)?;
        Some(Self { folder, tiles, from, gap: from, target: Target::Cancel })
    }

    /// The held tile leaves a hole. All intervening tiles move one place towards its old position.
    pub fn position(&self, i: usize) -> usize {
        if i == self.from {
            return self.gap;
        }
        let compact = i - usize::from(i > self.from);
        compact + usize::from(compact >= self.gap)
    }

    /// The edges of each cell and the space between cells are insertion points.
    /// Keep a potential group under the pointer until it is armed or the pointer leaves.
    pub fn aim(&mut self, zone: Option<Zone>, outside_folder: bool) {
        let slot = match zone {
            None => {
                self.target = if self.folder.is_some() && outside_folder { Target::Out } else { Target::Cancel };
                self.gap = self.from;
                return;
            }
            Some(Zone::Between(edge)) => edge - usize::from(edge > self.gap),
            Some(Zone::Over(slot)) => {
                if slot != self.gap && slot < self.tiles.len() && self.folder.is_none() && matches!(self.tiles[self.from], Tile::App(_)) {
                    let compact = slot - usize::from(slot > self.gap);
                    let i = compact + usize::from(compact >= self.from);
                    self.target = if matches!(self.tiles[i], Tile::Folder(_)) || self.target == Target::Group(i) { Target::Group(i) } else { Target::Wait(i) };
                    return;
                }
                slot
            }
        };
        self.gap = slot.min(self.tiles.len() - 1);
        self.target = Target::Insert;
    }

    pub fn preview(&self, i: usize) -> Option<&str> {
        match &self.tiles[self.from] {
            Tile::App(id) if self.target == Target::Group(i) => Some(id),
            _ => None,
        }
    }

    pub fn arm(&mut self) {
        if let Target::Wait(i) = self.target {
            self.target = Target::Group(i);
        }
    }

    pub fn finish(self, pins: &mut StartPins, name: &str) -> bool {
        // The app index may have refreshed while the button was down.
        if pins.tiles(self.folder).as_ref() != Some(&self.tiles) {
            return false;
        }
        match self.target {
            Target::Cancel => false,
            Target::Out => match (self.folder, &self.tiles[self.from]) {
                (Some(id), Tile::App(app)) => pins.move_out(id, app),
                _ => false,
            },
            Target::Group(i) => pins.group(&self.tiles[self.from], &self.tiles[i], name),
            Target::Insert | Target::Wait(_) => {
                let to = match self.target {
                    Target::Wait(i) => self.position(i),
                    _ => self.gap,
                };
                if let Some(id) = self.folder {
                    let Some(f) = pins.folder_mut(id) else { return false };
                    crate::layout::move_item(&mut f.apps, self.from, to);
                } else {
                    crate::layout::move_item(&mut pins.0, self.from, to);
                }
                self.from != to
            }
        }
    }
}

impl Pin {
    fn matches(&self, tile: &Tile) -> bool {
        match (self, tile) {
            (Pin::App(a), Tile::App(b)) => a == b,
            (Pin::Folder(f), Tile::Folder(id)) => f.id == *id,
            _ => false,
        }
    }
}

impl StartPins {
    pub fn from_bar(ids: &[String]) -> Self {
        Self(ids.iter().cloned().map(Pin::App).collect())
    }

    pub fn folder(&self, id: u32) -> Option<&Folder> {
        self.0.iter().find_map(|p| match p {
            Pin::Folder(f) if f.id == id => Some(f),
            _ => None,
        })
    }

    fn folder_mut(&mut self, id: u32) -> Option<&mut Folder> {
        self.0.iter_mut().find_map(|p| match p {
            Pin::Folder(f) if f.id == id => Some(f),
            _ => None,
        })
    }

    pub fn contains(&self, id: &str) -> bool {
        self.0.iter().any(|p| match p {
            Pin::App(a) => a == id,
            Pin::Folder(f) => f.apps.iter().any(|a| a == id),
        })
    }

    pub fn set_pin(&mut self, id: &str, on: bool) {
        if on {
            if !self.contains(id) {
                self.0.push(Pin::App(id.into()));
            }
        } else {
            self.0.retain_mut(|p| match p {
                Pin::App(a) => a != id,
                Pin::Folder(f) => {
                    f.apps.retain(|a| a != id);
                    true
                }
            });
        }
    }

    /// Плоское представление «Пуска» при отключённых папках. Исходную группировку не меняем.
    pub fn flat_tiles(&self) -> Vec<Tile> {
        self.0
            .iter()
            .flat_map(|pin| match pin {
                Pin::App(id) => std::slice::from_ref(id),
                Pin::Folder(f) => f.apps.as_slice(),
            })
            .cloned()
            .map(Tile::App)
            .collect()
    }

    pub fn tiles(&self, folder: Option<u32>) -> Option<Vec<Tile>> {
        Some(if let Some(id) = folder {
            self.folder(id)?.apps.iter().cloned().map(Tile::App).collect()
        } else {
            self.0
                .iter()
                .map(|p| match p {
                    Pin::App(a) => Tile::App(a.clone()),
                    Pin::Folder(f) => Tile::Folder(f.id),
                })
                .collect()
        })
    }

    /// Use the same available name in the preview and on release.
    pub fn folder_name(&self, base: &str) -> String {
        let mut title = base.to_owned();
        let mut suffix = 2;
        while self.0.iter().any(|p| matches!(p, Pin::Folder(f) if f.name == title)) {
            title = format!("{base} ({suffix})");
            suffix += 1;
        }
        title
    }

    /// Keep the destination's place. The hovered shortcut is the first child.
    pub fn group(&mut self, from: &Tile, to: &Tile, name: &str) -> bool {
        let Tile::App(app) = from else { return false };
        let index = |t| self.0.iter().position(|p| p.matches(t));
        let (Some(i), Some(j)) = (index(from), index(to)) else { return false };
        if i == j {
            return false;
        }
        match &mut self.0[j] {
            Pin::Folder(f) => f.apps.push(app.clone()),
            Pin::App(other) => {
                let apps = vec![other.clone(), app.clone()];
                let id = (1..).find(|&id| self.folder(id).is_none()).unwrap();
                self.0[j] = Pin::Folder(Folder { id, name: self.folder_name(name), apps });
            }
        }
        self.0.remove(i);
        true
    }

    pub fn rename(&mut self, id: u32, name: &str) {
        if let Some(f) = self.folder_mut(id).filter(|_| !name.trim().is_empty()) {
            f.name = name.trim().into();
        }
    }

    pub fn ungroup(&mut self, id: u32) {
        let Some(i) = self.0.iter().position(|p| p.matches(&Tile::Folder(id))) else { return };
        if let Pin::Folder(f) = self.0.remove(i) {
            self.0.splice(i..i, f.apps.into_iter().map(Pin::App));
        }
    }

    pub fn move_out(&mut self, folder: u32, app: &str) -> bool {
        let Some(i) = self.0.iter().position(|p| p.matches(&Tile::Folder(folder))) else { return false };
        let Pin::Folder(f) = &mut self.0[i] else { return false };
        let Some(j) = f.apps.iter().position(|a| a == app) else { return false };
        let id = f.apps.remove(j);
        self.0.insert(i + 1, Pin::App(id));
        true
    }

    pub fn mend(&mut self, mut resolve: impl FnMut(&str) -> String) {
        for p in &mut self.0 {
            match p {
                Pin::App(a) => *a = resolve(a),
                Pin::Folder(f) => {
                    for a in &mut f.apps {
                        *a = resolve(a);
                    }
                }
            }
        }
        self.repair();
    }

    /// A shortcut and a program can turn out to refer to the same app.
    pub fn repair(&mut self) {
        let mut apps = HashSet::new();
        let mut folders = HashSet::new();
        self.0.retain_mut(|p| match p {
            Pin::App(a) => apps.insert(a.clone()),
            Pin::Folder(f) => {
                if !folders.insert(f.id) {
                    f.id = (1..).find(|id| folders.insert(*id)).unwrap();
                }
                f.apps.retain(|a| apps.insert(a.clone()));
                true
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn app(s: &str) -> Tile {
        Tile::App(s.into())
    }

    fn pins() -> StartPins {
        StartPins::from_bar(&["a".into(), "b".into(), "c".into()])
    }

    #[test]
    fn moving_between_rows_does_not_arm_a_folder() {
        let mut p = pins();
        let mut d = Drag::new(&p, None, &app("a")).unwrap();
        d.aim(Some(Zone::at(1, 0.5, 0.5)), false);
        assert_eq!(d.target, Target::Wait(1));
        d.aim(Some(Zone::at(1, 0.5, 0.98)), false);
        d.arm();
        assert_eq!(d.target, Target::Insert);
        d.aim(Some(Zone::at(5, 0.5, 0.5)), false);
        assert_eq!(d.gap, 2);
        assert!(d.finish(&mut p, "Folder"));
        assert_eq!(p.tiles(None).unwrap(), ["b", "c", "a"].map(app));
    }

    #[test]
    fn moves_the_gap_in_both_directions_then_inserts() {
        let mut p = pins();
        let mut d = Drag::new(&p, None, &app("a")).unwrap();
        d.aim(Some(Zone::at(1, 0.95, 0.5)), false);
        assert_eq!([0, 1, 2].map(|i| d.position(i)), [1, 0, 2]);
        d.aim(Some(Zone::at(2, 0.05, 0.5)), false);
        assert_eq!(d.gap, 1);
        d.aim(Some(Zone::at(2, 0.95, 0.5)), false);
        assert!(d.finish(&mut p, "Folder"));
        assert_eq!(p.tiles(None).unwrap(), ["b", "c", "a"].map(app));
        let mut d = Drag::new(&p, None, &app("a")).unwrap();
        d.aim(Some(Zone::at(0, 0.0, 0.5)), false);
        assert!(d.finish(&mut p, "Folder"));
        assert_eq!(p, pins());
    }

    #[test]
    fn only_a_sustained_hover_groups_and_a_changed_grid_cancels() {
        let mut p = pins();
        let mut d = Drag::new(&p, None, &app("c")).unwrap();
        d.aim(Some(Zone::at(0, 0.5, 0.5)), false);
        assert_eq!(d.target, Target::Wait(0));
        d.arm();
        d.aim(Some(Zone::at(0, 0.52, 0.5)), false);
        assert_eq!(d.target, Target::Group(0));
        d.aim(Some(Zone::at(1, 0.5, 0.5)), false);
        assert_eq!(d.target, Target::Wait(1));
        d.aim(None, false);
        d.arm();
        assert!(!d.finish(&mut p, "Folder"));
        assert_eq!(p, pins());
        let mut d = Drag::new(&p, None, &app("c")).unwrap();
        d.aim(Some(Zone::at(0, 0.5, 0.5)), false);
        d.arm();
        p.set_pin("a", false);
        assert!(!d.finish(&mut p, "Folder"));
        assert!(p.folder(1).is_none());
    }

    #[test]
    fn hover_on_a_shifted_app_uses_the_visible_target() {
        let mut p = pins();
        let mut d = Drag::new(&p, None, &app("a")).unwrap();
        d.aim(Some(Zone::at(2, 0.98, 0.5)), false);
        d.aim(Some(Zone::at(0, 0.5, 0.5)), false);
        d.arm();
        assert!(d.finish(&mut p, "Tools"));
        assert_eq!(p.folder(1).unwrap().apps, ["b", "a"]);
        let mut d = Drag::new(&p, None, &app("c")).unwrap();
        d.aim(Some(Zone::at(0, 0.5, 0.5)), false);
        assert_eq!(d.target, Target::Group(0));
        assert!(d.finish(&mut p, "Tools"));
        let mut d = Drag::new(&p, Some(1), &app("c")).unwrap();
        d.aim(Some(Zone::at(0, 0.5, 0.5)), false);
        d.arm();
        assert!(d.finish(&mut p, "Tools"));
        assert_eq!(p.folder(1).unwrap().apps, ["c", "b", "a"]);
        let mut d = Drag::new(&p, Some(1), &app("b")).unwrap();
        d.aim(None, true);
        assert!(d.finish(&mut p, "Tools"));
        p.ungroup(1);
        assert_eq!(p.tiles(None).unwrap(), ["c", "a", "b"].map(app));
    }

    #[test]
    fn unique_names_and_no_nested_folders() {
        let mut p = pins();
        p.set_pin("d", true);
        assert!(p.group(&app("a"), &app("c"), "Folder"));
        assert!(p.group(&app("d"), &app("b"), "Folder"));
        assert_eq!(p.folder(2).unwrap().name, "Folder (2)");
        assert!(!p.group(&Tile::Folder(2), &Tile::Folder(1), "Folder"));
        let mut d = Drag::new(&p, None, &Tile::Folder(2)).unwrap();
        d.aim(Some(Zone::at(1, 0.5, 0.5)), false);
        d.arm();
        assert!(d.finish(&mut p, "Folder"));
        assert_eq!(p.tiles(None).unwrap(), [Tile::Folder(1), Tile::Folder(2)]);
    }

    #[test]
    fn pins_are_unique_across_folders_and_can_be_removed_from_search() {
        let mut p = pins();
        p.group(&app("a"), &app("b"), "Work");
        p.set_pin("a", true);
        p.mend(|s| if s == "c" { "a".into() } else { s.into() });
        assert_eq!(p.0.len(), 1);
        p.set_pin("a", false);
        assert!(!p.contains("a"));
        p.set_pin("b", false);
        assert!(p.folder(1).unwrap().apps.is_empty());
        p.ungroup(1);
        assert!(p.0.is_empty());
    }

    #[test]
    fn old_lists_and_folders_round_trip_in_toml() {
        let mut cfg = Config::parse(
            r#"[bar]
start_pins = ["a", "b", "c"]"#,
        );
        assert_eq!(cfg.bar.start_pins, Some(pins()));
        let p = cfg.bar.start_pins.as_mut().unwrap();
        p.group(&app("a"), &app("b"), "Work");
        p.rename(1, "  Работа  ");
        p.rename(1, " ");
        assert_eq!(p.folder(1).unwrap().name, "Работа");
        assert_eq!(Config::parse(&toml::to_string_pretty(&cfg).unwrap()), cfg);
        let p = cfg.bar.start_pins.as_mut().unwrap();
        p.group(&app("c"), &Tile::Folder(1), "Work");
        assert_eq!(Config::parse(&toml::to_string_pretty(&cfg).unwrap()), cfg);
        cfg.bar.start_pins.as_mut().unwrap().ungroup(1);
        assert_eq!(Config::parse(&toml::to_string_pretty(&cfg).unwrap()), cfg);
    }
}
