//! Редактор меняет только панель. Настройки сохраняют читаемую системную тему.
use super::*;
use smooth_core::color::{rgb, Color, Palette};

pub(crate) fn label(ru: &'static str, en: &'static str) -> &'static str {
    if smooth_core::i18n::language_code() == "ru" {
        ru
    } else {
        en
    }
}
pub(crate) fn block(b: Option<Island>) -> &'static str {
    b.map(island_name).unwrap_or(label("Вся панель", "Entire bar"))
}
pub(crate) fn parts(b: Option<Island>) -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("background", "Фон", "Background"),
        ("text", "Основной текст", "Text"),
        ("dim", "Подписи", "Secondary text"),
        ("accent", "Акцент", "Accent"),
        ("rim", "Контур", "Outline"),
        ("hover", "Наведение", "Hover"),
        ("button", "Значки кнопок", "Button icons"),
        ("clock", "Время", "Time"),
        ("date", "Дата", "Date"),
        ("weather", "Погода", "Weather"),
        ("battery", "Заряд", "Battery"),
        ("volume", "Громкость", "Volume"),
        ("net", "Сеть", "Network"),
        ("layout", "Текст раскладки", "Layout text"),
        ("mic", "Микрофон", "Microphone"),
        ("camera", "Камера", "Camera"),
    ]
    .into_iter()
    .take(if b == Some(Island::Status) { 16 } else { 7 })
    .chain(
        [("start", "Пуск", "Start"), ("badge", "Уведомления", "Badges"), ("active", "Активная программа", "Active app"), ("running", "Открытые программы", "Running apps")]
            .into_iter()
            .take(if b == Some(Island::Apps) { 4 } else { 0 }),
    )
    .map(|(k, r, e)| (k, label(r, e)))
}
impl State {
    pub(crate) fn bar_color(&self, b: Island, key: &str, fallback: Color) -> Color {
        let a = &self.cfg.relab.appearance;
        if a.enabled {
            a.color(Some(b), key).map(rgb).unwrap_or(fallback)
        } else {
            fallback
        }
    }
    pub(crate) fn bar_style(&self, w: &What) -> (Palette, f32) {
        let mut p = self.pal;
        let What::Island(i) = w else { return (p, 1.) };
        let a = &self.cfg.relab.appearance;
        if !a.enabled {
            return (p, 1.);
        }
        let col = |key, base| self.bar_color(*i, key, base);
        p.button = a.color(Some(*i), "button").map(rgb);
        p.start = a.color(Some(*i), "start").map(rgb).or(p.button);
        p.badge = col("badge", p.badge);
        p.text = col("text", p.text);
        p.dim = col("dim", p.dim);
        p.accent = col("accent", p.accent);
        p.rim = col("rim", p.rim);
        p.glow = col("hover", p.glow).alpha(p.glow.a);
        if let Some(bg) = a.color(Some(*i), "background").map(rgb) {
            p.solid = bg;
            p.tint = (bg.alpha(p.tint.0.a), bg.alpha(p.tint.1.a));
        }
        // При ручной прозрачности обои видны напрямую. Контент остаётся непрозрачным.
        if let Some(t) = a.transparency(Some(*i)) {
            let opacity = 1. - t as f32 / 100.;
            p.tint = (p.tint.0.alpha(opacity), p.tint.1.alpha(opacity));
            p.rim = p.rim.alpha(p.rim.a * opacity);
            return (p, opacity);
        }
        (p, 1.)
    }
}
pub(crate) fn current(st: &State) -> u32 {
    let (b, key, p) = (st.color_block, st.color_part, st.pal);
    let a = &st.cfg.relab.appearance;
    let (source, c) = match key {
        "background" => (key, p.tint.0),
        "dim" | "date" | "battery" => ("dim", p.dim),
        "badge" => (key, p.badge),
        "running" => (key, p.faint),
        "camera" => (key, p.good),
        "mic" => (key, p.warn),
        "accent" | "start" | "active" => ("accent", p.accent),
        "rim" => (key, p.rim),
        "hover" => (key, p.glow),
        _ => ("text", p.text),
    };
    a.color(b, key).or_else(|| a.color(b, source)).unwrap_or_else(|| u32::from_str_radix(&c.hex()[1..], 16).unwrap_or_default())
}
pub(super) fn page(l: &mut List) {
    let st = l.ui.st;
    let (b, key) = (st.color_block, st.color_part);
    let a = &st.cfg.relab.appearance;
    let v = current(st);
    l.toggle(
        label("Свои цвета", "Custom colours"),
        label("Изменения включают оформление автоматически", "Editing a colour enables the theme"),
        a.enabled,
        |c| c.relab.appearance.enabled = !c.relab.appearance.enabled,
    );
    l.select(label("Блок", "Block"), "", block(b), 196., Menu::ColorBlock);
    let mut r = l.a.cut_top(52.).inset(ROW_PAD, 10.);
    if !l.dry {
        let ui = &mut l.ui;
        let t = a.transparency(b);
        ui.text(label("Прозрачность", "Transparency"), r.cut_left(119.), 13., 500, ui.c.text);
        let auto = rect(r.right() - 70., r.y, 70., 32.);
        ui.button(auto, None, label("Авто", "Auto"), Kind::Normal, Act::Set(Rc::new(move |c| c.relab.appearance.target(b).transparency = None)));
        r.w -= 78.;
        let n = t.unwrap_or_else(|| ((1. - st.pal.tint.0.a) * 100.).round() as u8);
        ui.right(&if t.is_some() { format!("{n}%") } else { label("Авто", "Auto").into() }, r, 12., 600, ui.c.dim);
        r.w -= 49.;
        ui.slider(r.inset(0., 6.), n as f32 / 100., None, label("Прозрачность", "Transparency"), Slide::Transparency);
    }
    l.select(label("Элемент", "Element"), "", parts(b).find(|x| x.0 == key).unwrap().1, 196., Menu::ColorPart);
    let mut area = l.a.cut_top(254.).inset(ROW_PAD, 6.);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    let mut line = area.cut_top(38.);
    let w = line.w / 12.;
    for x in [0x111318, 0x444955, 0x969da9, 0xffffff, 0xff6666, 0xffa448, 0xffd85a, 0x64df94, 0x43d6dc, 0x649aff, 0xaf89ff, 0xf678bc] {
        let q = line.cut_left(w).inset(3., 4.);
        ui.p.fill(q, 8., rgb(x));
        ui.p.stroke(q, 8., if x == v { 2. } else { 1. }, if x == v { ui.c.accent } else { ui.c.line });
        ui.spot(
            q,
            &format!("#{x:06X}"),
            8.,
            Act::Set(Rc::new(move |c| {
                c.relab.appearance.target(b).colors.insert(key.into(), x);
            })),
        );
    }
    area.cut_top(8.);
    let preview = area.cut_left(112.);
    ui.p.fill(rect(preview.x, preview.y, 96., 76.), 12., rgb(v));
    ui.center(&format!("#{v:06X}"), rect(preview.x, preview.y + 78., 96., 29.), 14., 600, ui.c.text);
    let base = ui.c.accent;
    for (shift, name, color) in [(16, "R", 0xe45959), (8, "G", 0x36b578), (0, "B", 0x508afb)] {
        let mut row = area.cut_top(36.);
        let n = (v >> shift) & 255;
        ui.text(name, row.cut_left(22.), 13., 600, ui.c.text);
        ui.right(&n.to_string(), row, 13., 500, ui.c.text);
        row.w -= 40.;
        ui.c.accent = rgb(color);
        ui.slider(row.inset(0., 8.), n as f32 / 255., None, name, Slide::Channel(shift));
    }
    ui.c.accent = base;
    let mut buttons = rect(preview.x, area.y + 14., area.right() - preview.x, 34.);
    let width = (buttons.w - 16.) / 3.;
    ui.button(buttons.cut_left(width), None, label("Вставить HEX", "Paste HEX"), Kind::Normal, Act::PasteColor);
    buttons.cut_left(8.);
    ui.button(
        buttons.cut_left(width),
        None,
        label("Сбросить цвет", "Reset colour"),
        Kind::Normal,
        Act::Set(Rc::new(move |c| {
            c.relab.appearance.target(b).colors.remove(key);
        })),
    );
    buttons.cut_left(8.);
    ui.button(
        buttons,
        None,
        if b.is_some() { label("Сбросить блок", "Reset block") } else { label("Сбросить общие", "Reset global") },
        Kind::Normal,
        Act::Set(Rc::new(move |c| *c.relab.appearance.target(b) = Default::default())),
    );
}

#[test]
fn transparent_panel_keeps_content_and_settings_visible() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Config::default(), look);
    let bar = What::Island(Island::Cpu);
    let a = st.cfg.relab.appearance.target(None);
    a.transparency = Some(100);
    a.colors.insert("text".into(), 0xff0000);
    let (p, o) = st.bar_style(&bar);
    assert_eq!((p.rim.a, p.tint.0.a, p.tint.1.a, o), (0., 0., 0., 0.));
    assert_eq!(p.text, rgb(0xff0000));
    assert_eq!(st.bar_style(&What::Settings(Page::ModColors)), (st.pal, 1.));
    st.cfg.relab.appearance.target(Some(Island::Cpu)).transparency = Some(0);
    assert_eq!(st.bar_style(&bar).0.tint.0.a, 1.);
    st.cfg.relab.appearance.enabled = false;
    assert_eq!(st.bar_style(&bar), (st.pal, 1.));
}
