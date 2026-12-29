//! Независимые настройки мода. Исходная панель и общие закрепления остаются в Bar.
use crate::config::{Anchor, Island};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Маркируем сборку отдельно от базовой версии Smooth.
pub const EDITION: &str = "Creative Relab · Mods 1.6.0-local";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relab {
    pub motion_percent: u8,
    pub agent_marks: bool,
    pub keep_media: bool,
    pub date_digits: bool,
    pub start_mid: bool,
    pub menu_mid: bool,
    pub choose_keyboard: bool,
    pub wide_hover: bool,
    pub panel_bounce: bool,
    pub search_slide: bool,
    #[serde(skip_serializing_if = "Appearance::empty")]
    pub appearance: Appearance,
    pub desk_enabled: bool,
    pub desk_tools: Vec<String>,
    pub desk_initialized: bool,
    pub favorites_tools: Vec<String>,
    pub pin_settings: bool,
    pub units: bool,
    pub palette_tool: bool,
    pub base_tool: bool,
    pub aliases_enabled: bool,
    pub memo_enabled: bool,
    pub aliases: String,
    pub memo: String,
    pub app_priority: bool,
    pub smart_enabled: bool,
    pub smart_auto: bool,
    pub smart_switch: bool,
    pub smart_word: bool,
    pub smart_selection: bool,
    pub smart_undo: bool,
    pub smart_translit: bool,
    pub smart_case: bool,
    pub smart_dictionary: bool,
    pub smart_apps: bool,
    pub smart_code: bool,
    pub click_layout: bool,
    pub placement: bool,
    pub badges: bool,
    pub folders: bool,
    pub desktop_pins: bool,
    pub preview: bool,
    pub ocr: bool,
    pub qr: bool,
    pub downloads: bool,
    pub efficient: bool,
    pub gpu: bool,
    pub codex_tasks: bool,
    pub live_limits: bool,
    pub anchors: BTreeMap<Island, Anchor>,
    pub pins_by_desktop: BTreeMap<String, Vec<String>>,
}

impl Default for Relab {
    fn default() -> Self {
        Self {
            motion_percent: 65,
            agent_marks: false,
            keep_media: false,
            date_digits: false,
            start_mid: false,
            menu_mid: false,
            choose_keyboard: false,
            wide_hover: false,
            panel_bounce: false,
            search_slide: false,
            appearance: Appearance::default(),
            desk_enabled:false,
            desk_tools:vec![],
            desk_initialized:false,
            favorites_tools: vec![],
            pin_settings: false,
            units: false,
            palette_tool: false,
            base_tool: false,
            aliases_enabled: false,
            memo_enabled: false,
            aliases: String::new(),
            memo: String::new(),
            app_priority: true,
            smart_enabled: false,
            smart_auto: true,
            smart_switch: true,
            smart_word: true,
            smart_selection: true,
            smart_undo: true,
            smart_translit: true,
            smart_case: true,
            smart_dictionary: true,
            smart_apps: true,
            smart_code: true,
            click_layout: true,
            placement: false,
            badges: true,
            folders: true,
            desktop_pins: false,
            preview: true,
            ocr: true,
            qr: true,
            downloads: false,
            efficient: true,
            gpu: false,
            codex_tasks: false,
            live_limits: false,
            anchors: BTreeMap::new(),
            pins_by_desktop: BTreeMap::new(),
        }
    }
}

impl Relab {
    pub fn anchor(&self, island: Island) -> Anchor {
        self.anchors.get(&island).copied().unwrap_or(if island == Island::ShowDesktop { Anchor::Right } else { Anchor::Centre })
    }

    /// При первом открытии рабочего стола берём общие значки. Копия появляется только при редактировании.
    pub fn desktop<'a>(&self, id: Option<&'a str>) -> Option<&'a str> {
        id.filter(|key| self.desktop_pins && !key.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn old_settings_and_new_toggles_survive() {
        let c = Config::parse("[bar]\nshow_greeting = false\npins = ['editor', 'browser']\n[relab]\nqr = false\nocr = 'invalid'\n[relab.anchors]\nstatus = 'left'");
        assert!(!c.bar.show_greeting && !c.relab.qr && c.relab.ocr);
        assert_eq!(c.relab.anchor(Island::Status), Anchor::Left);
        assert_eq!(c.bar.pins.as_ref().unwrap(), &["editor", "browser"]);
        assert_eq!(Config::parse(&toml::to_string(&c).unwrap()), c);
    }

    // Проверяем копию реального профиля целиком, не выводя пути и значения в журнал.
    #[test]
    #[ignore = "Set SMOOTH_TEST_PROFILE to a saved config.toml"]
    fn saved_profile_roundtrip() {
        fn retained(a: &toml::Value, b: &toml::Value) -> bool {
            match (a, b) {
                (toml::Value::Table(left), toml::Value::Table(right)) => left.iter().all(|(k, v)| right.get(k).is_some_and(|x| retained(v, x))),
                _ => a == b,
            }
        }
        let raw = std::fs::read_to_string(std::env::var_os("SMOOTH_TEST_PROFILE").unwrap()).unwrap();
        let original: toml::Table = raw.parse().unwrap_or_else(|_| panic!("Invalid config"));
        let before = Config::parse(&raw);
        let mut after = before.clone();
        after.relab.smart_auto ^= true;
        after.relab.desktop_pins ^= true;
        after.relab.gpu ^= true;
        let edited = toml::to_string_pretty(&after).unwrap();
        let mut restored = Config::parse(&edited);
        assert!(restored == after);
        restored.relab = before.relab.clone();
        assert!(restored == before);
        // Именно такой сериализатор использует Config::save. Прямой перевод f32 в Value
        // расширяет число до f64, а TOML на диске хранит его краткое десятичное представление.
        let saved: toml::Table = toml::to_string_pretty(&restored).unwrap().parse().unwrap();
        for (section, expected) in original {
            let actual = saved.get(&section).expect("Saved section missing");
            if let Some(fields) = expected.as_table() {
                for (key, old) in fields {
                    assert!(actual.get(key).is_some_and(|new| retained(old, new)), "Changed setting: {section}.{key}");
                }
            } else {
                assert!(retained(&expected, actual));
            }
        }
    }

    #[test]
    fn old_search_switch_migrates() {
        let r: Relab = toml::from_str("layout_search=true").unwrap();
        assert!(!r.smart_enabled);
    }
}

/// Цвета отдельных блоков перекрывают общие значения только для выбранного элемента.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub enabled: bool,
    pub panel: Paint,
    pub blocks: BTreeMap<Island, Paint>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paint {
    pub transparency: Option<u8>,
    pub colors: BTreeMap<String, u32>,
}
impl Appearance {
    fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn target(&mut self, b: Option<Island>) -> &mut Paint {
        self.enabled = true;
        match b {
            Some(i) => self.blocks.entry(i).or_default(),
            None => &mut self.panel,
        }
    }
    pub fn color(&self, b: Option<Island>, key: &str) -> Option<u32> {
        b.and_then(|i| self.blocks.get(&i)).and_then(|p| p.colors.get(key)).or_else(|| self.panel.colors.get(key)).copied()
    }
    pub fn transparency(&self, b: Option<Island>) -> Option<u8> {
        b.and_then(|i| self.blocks.get(&i)).and_then(|p| p.transparency).or(self.panel.transparency).map(|v| v.min(100))
    }
}
#[test]
fn separate_panel_colors() {
    let mut a = Appearance::default();
    let cpu = Some(Island::Cpu);
    a.target(None).colors.insert("text".into(), 123);
    a.target(cpu).colors.insert("text".into(), 456);
    a.target(None).transparency = Some(150);
    assert_eq!(a.transparency(cpu), Some(100));
    assert_eq!(a.color(cpu, "text"), Some(456));
    assert_eq!(a.color(Some(Island::Apps), "text"), Some(123));
    a.target(cpu).colors.clear();
    assert_eq!(a.color(cpu, "text"), Some(123));
}
