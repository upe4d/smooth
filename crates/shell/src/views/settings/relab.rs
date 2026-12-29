//! Две колонки независимых переключателей. Пользуемся штатными фокусом и доступностью Smooth.
use super::*;
use smooth_core::relab::Relab;

struct Feature {
    title: &'static str,
    hint: &'static str,
    flag: fn(&mut Relab) -> &mut bool,
}

impl Feature {
    fn flip(&self, cfg: &mut Config) {
        let value = (self.flag)(&mut cfg.relab);
        *value = !*value;
    }
}

fn features() -> [Feature; 14] {
    [
        Feature {
            title: colors::label("Умная раскладка", "Smart layout"), hint: colors::label("Исправление ввода RU / EN", "Correct RU / EN input"), flag: |r| &mut r.smart_enabled
        },
        Feature { title: tr("Click to switch layout"), hint: tr("Click the flag or letters"), flag: |r| &mut r.click_layout },
        Feature { title: tr("Island alignment"), hint: tr("Left, centre or right"), flag: |r| &mut r.placement },
        Feature { title: tr("App badges"), hint: tr("Unread notifications"), flag: |r| &mut r.badges },
        Feature { title: tr("Start folders"), hint: tr("Drag one app onto another"), flag: |r| &mut r.folders },
        Feature { title: tr("Pins by desktop"), hint: tr("Keep a separate set of pins"), flag: |r| &mut r.desktop_pins },
        Feature { title: tr("Clipboard preview"), hint: tr("Press Space on a saved item"), flag: |r| &mut r.preview },
        Feature { title: tr("Text in screenshots"), hint: tr("Select words to copy locally"), flag: |r| &mut r.ocr },
        Feature { title: tr("QR for copied links"), hint: tr("Show a code in the preview"), flag: |r| &mut r.qr },
        Feature { title: tr("Completed downloads"), hint: tr("Drag files from the bar"), flag: |r| &mut r.downloads },
        Feature { title: tr("Reduce idle work"), hint: tr("Skip unchanged refreshes"), flag: |r| &mut r.efficient },
        Feature { title: tr("Graphics card"), hint: tr("Load, memory, heat and power"), flag: |r| &mut r.gpu },
        Feature { title: tr("Codex replies"), hint: tr("Unread results and chat links"), flag: |r| &mut r.codex_tasks },
        Feature { title: tr("Live Codex limits"), hint: tr("Read usage via the local CLI"), flag: |r| &mut r.live_limits },
    ]
}
fn effects()->[Feature;8]{
    [
        Feature { title: colors::label("Значки ИИ", "AI logos"), hint: colors::label("Логотип и процент в панели", "Provider logo and percentage"), flag: |r| &mut r.agent_marks },
        Feature { title: colors::label("Дата цифрами", "Numeric date"), hint: colors::label("День, месяц и год", "Day, month and year"), flag: |r| &mut r.date_digits },
        Feature { title: colors::label("Кнопка «Пуск»", "Start button"), hint: colors::label("В середине ряда программ", "Centre among app icons"), flag: |r| &mut r.start_mid },
        Feature { title: colors::label("Меню «Пуск»", "Start menu"), hint: colors::label("По центру экрана у панели", "Centre along the bar"), flag: |r| &mut r.menu_mid },
        Feature { title: colors::label("Список раскладок", "Layout picker"), hint: colors::label("Нажмите на язык и выберите", "Click the language to choose"), flag: |r| &mut r.choose_keyboard },
        Feature { title: colors::label("Соседние значки", "Nearby icons"), hint: colors::label("Увеличивать больше соседей", "Widen the hover effect"), flag: |r| &mut r.wide_hover },
        Feature { title: colors::label("Пружина", "Spring motion"), hint: colors::label("Мягкий отскок при открытии", "Bounce when panels open"), flag: |r| &mut r.panel_bounce },
        Feature { title: colors::label("Переход к поиску", "Search transition"), hint: colors::label("Сдвиг списка в «Пуске»", "Slide Start results into view"), flag: |r| &mut r.search_slide },
    ]
}

pub(super) fn page(l: &mut List) {
    cards(l, features(), &[(tr("Search and bar"), 3), (tr("Clipboard and files"), 2), (tr("System and Codex"), 2)]);
}
pub(super) fn motion(l:&mut List){
    cards(l,effects(), &[(colors::label("Панель и движение", "Bar and motion"), 4)]);
    let mut r = l.a.cut_top(48.).inset(12., 6.);
    if !l.dry {
        let n=l.ui.st.cfg.relab.motion_percent.min(100);
        let title=colors::label("Сила эффектов","Effect strength");
        l.ui.text(title,r.cut_left(134.),13.,500,l.ui.c.text);
        l.ui.right(&format!("{n}%"),r,12.,600,l.ui.c.dim);
        r.w-=50.;
        l.ui.slider(r,n as f32/100.,None,title,Slide::ModMotion);
    }
}
fn cards<const N: usize>(l: &mut List, features: [Feature; N], groups: &[(&str, usize)]) {
    let cfg = &l.ui.st.cfg;
    let mut snapshot = cfg.relab.clone();
    let cols = if l.a.w < 536.0 { 1 } else { 2 };
    let mut cards = features.into_iter();
    for &(name, rows) in groups {
        l.section(name);
        for _ in 0..rows * 2 / cols {
            let r = l.a.cut_top(if N == 10 { 56. } else { 58.0 }).inset(0.0, 3.0);
            let width = (r.w + 8.0) / cols as f32 - 8.0;
            for x in [r.x, r.x + width + 8.0].into_iter().take(cols) {
                let Some(feature) = cards.next() else { return };
                if l.dry {
                    continue;
                }
                let card = rect(x, r.y, width, r.h);
                let ui = &mut l.ui;
                ui.p.fill(card, ROW_RADIUS, ui.c.card);
                let enabled = *(feature.flag)(&mut snapshot);
                let (title, hint) = (feature.title, feature.hint);
                ui.text(title, rect(x + 12.0, r.y + 6.0, width - 72.0, 21.0), 13.0, 600, ui.c.text);
                ui.text(hint, rect(x + 12.0, r.y + 26.0, width - 71.0, 19.0), 11.5, 400, ui.c.dim);
                ui.toggle(card, 12.0, ROW_RADIUS, enabled, title, Act::Set(Rc::new(move |c| feature.flip(c))));
                if let Some(spot) = ui.out.spots.last_mut() {
                    spot.detail = hint.into();
                    spot.tip = Some(hint.into());
                }
            }
        }
    }
}

pub(super) fn notice(l: &mut List, title: &str, detail: &str) {
    let r = l.a.cut_top(57.).inset(1., 4.);
    if l.dry {
        return;
    }
    let ui = &mut l.ui;
    ui.p.stroke(r, 12., 1., ui.c.accent);
    let mut area = r.inset(12., 5.);
    ui.text(title, area.cut_top(22.), 13., 600, ui.c.text);
    ui.text(detail, area, 12., 400, ui.c.dim);
}
pub(super) fn smart(l: &mut List) {
    use colors::label;
    notice(
        l,
        label("Только русский и английский · ЙЦУКЕН / QWERTY", "Russian and English only · ЙЦУКЕН / QWERTY"),
        label("Для переключения установите обе раскладки в Windows.", "Install both keyboard layouts in Windows to switch between them."),
    );
    l.toggle(
        label("Умная раскладка", "Smart layout"),
        label("Только доступные текстовые поля. Пароли пропускаются.", "Accessible text fields only. Passwords are skipped."),
        l.ui.st.cfg.relab.smart_enabled,
        |c| c.relab.smart_enabled = !c.relab.smart_enabled,
    );
    cards(
        l,
        [
            Feature {
                title: label("Автоисправление", "Auto-correct"), hint: label("После пробела или паузы", "After a space or pause"), flag: |r| &mut r.smart_auto
            },
            Feature { title: label("Смена языка", "Switch language"), hint: label("После исправления RU / EN", "After correction"), flag: |r| &mut r.smart_switch },
            Feature { title: label("Последнее слово", "Last word"), hint: label("Ctrl + Alt + J", "Ctrl + Alt + J"), flag: |r| &mut r.smart_word },
            Feature { title: label("Выделенный текст", "Selection"), hint: label("Ctrl + Alt + K", "Ctrl + Alt + K"), flag: |r| &mut r.smart_selection },
            Feature { title: label("Отмена замены", "Undo"), hint: label("Ctrl + Alt + U", "Ctrl + Alt + U"), flag: |r| &mut r.smart_undo },
            Feature { title: label("Транслитерация", "Transliteration"), hint: label("Ctrl + Alt + T · privet ↔ привет", "Ctrl + Alt + T"), flag: |r| &mut r.smart_translit },
            Feature { title: label("Смена регистра", "Change case"), hint: label("Ctrl + Alt + L · абв ↔ АБВ", "Ctrl + Alt + L"), flag: |r| &mut r.smart_case },
            Feature {
                title: label("Личный словарь", "Dictionary"), hint: label("Замены и слова-исключения", "Custom rules and exclusions"), flag: |r| &mut r.smart_dictionary
            },
            Feature { title: label("Исключения программ", "Excluded apps"), hint: label("По имени файла .exe", "By executable name"), flag: |r| &mut r.smart_apps },
            Feature { title: label("Пропуск редакторов кода", "Skip code editors"), hint: label("Терминалы и IDE", "Terminals and IDEs"), flag: |r| &mut r.smart_code },
        ],
        &[(label("Ввод и горячие клавиши", "Typing and shortcuts"), 4), (label("Правила и исключения", "Rules and exclusions"), 1)],
    );
    l.button(label("Мои правила", "My rules"), label("Изменения применяются после сохранения", "Changes apply on save"), label("Открыть файл", "Open file"), Act::SmartRules);
}
pub(super) fn placement(l: &mut List) {
    let cfg = &l.ui.st.cfg;
    if !cfg.relab.placement {
        l.button(tr("Island alignment"), tr("Positions are saved while alignment is off"), tr("Turn on"), Act::Set(Rc::new(|cfg| cfg.relab.placement = true)));
    } else {
        l.note(tr("Drag an island to the left, centre or right of the screen."));
    }
    l.section(tr("Align each island"));
    for island in cfg.visible_order() {
        let pick = |anchor| {
            let change: Change = Rc::new(move |c| {
                c.relab.anchors.insert(island, anchor);
            });
            (
                tr(match anchor {
                    Anchor::Left => "Left",
                    Anchor::Centre => "Centre",
                    Anchor::Right => "Right",
                }),
                cfg.relab.anchor(island) == anchor,
                change,
            )
        };
        l.pick(island_name(island), "", &[pick(Anchor::Left), pick(Anchor::Centre), pick(Anchor::Right)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_menus_and_direct_entry() {
        use windows::Win32::System::WinRT::*;
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) }.unwrap();
        let gfx = smooth_compose::Gfx::new().unwrap();
        let ctx = Ctx { apps: 4, monitor: 1, w: 1366.0, h: 768.0 };
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Config::default(), look);
        let draw = |w: What| {
            let mut out = Out::default();
            gfx.offscreen(W as u32, H as u32, 1.0, |p| {
                let mut ui = Ui::new(p, &st, ctx);
                crate::views::draw(&mut ui, &w);
                out = ui.out;
            })
            .unwrap();
            // Навигация и прокручиваемое содержимое рисуются разными слоями.
            if let Some((area, height)) = out.body {
                if matches!(w,What::Settings(Page::Mod|Page::ModMotion)) {
                    assert!(height <= area.h, "feature list exceeds the default viewport");
                }
                gfx.offscreen(area.w as u32, height.ceil() as u32, 1.0, |p| {
                    let mut ui = Ui::new(p, &st, ctx);
                    crate::views::body(&mut ui, &w);
                    out.spots.extend(ui.out.spots);
                })
                .unwrap();
            }
            out.spots
        };
        let pages = |spots: &[Spot]| {
            spots
                .iter()
                .filter_map(|s| match &s.act {
                    Act::Open(What::Settings(p)) => Some(*p),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let entries = pages(&draw(What::Menu(Menu::Bar)));
        assert!(entries.contains(&Page::General) && entries.contains(&Page::Mod));
        let regular = pages(&draw(What::Settings(Page::General)));
        assert!(regular.contains(&Page::Mod));
        assert!(!regular.contains(&Page::ModBar) && !regular.contains(&Page::ModPosition));
        for page in Page::MODS {
            let spots = draw(What::Settings(page));
            let nav = pages(&spots);
            assert!(Page::MODS.iter().all(|p| nav.contains(p)));
            assert_eq!(nav.iter().filter(|p| !p.is_mod()).copied().collect::<Vec<_>>(), [Page::General]);
            if page == Page::Smart {
                let mut count = 0;
                for spot in spots.iter().filter(|s| matches!(s.role, Role::Toggle(_))) {
                    let Act::Set(change) = &spot.act else { panic!("Missing smart switch") };
                    let mut cfg = st.cfg.clone();
                    change(&mut cfg);
                    assert_ne!(cfg.relab, st.cfg.relab);
                    change(&mut cfg);
                    assert_eq!(cfg, st.cfg);
                    count += 1;
                }
                assert_eq!(count, 11);
            }
            if page == Page::ModMotion {assert_eq!(spots.iter().filter(|s| matches!(s.role,Role::Toggle(_))).count(),effects().len());}
            if page == Page::Mod {
                assert_eq!(spots.iter().filter(|s| matches!(s.role, Role::Toggle(_))).count(), features().len());
                for feature in features() {
                    let control = spots.iter().find(|s| s.label == feature.title && matches!(s.role, Role::Toggle(_))).unwrap();
                    let Act::Set(change) = &control.act else { panic!("Missing switch") };
                    let mut cfg = st.cfg.clone();
                    change(&mut cfg);
                    assert_ne!(cfg.relab, st.cfg.relab);
                    change(&mut cfg);
                    assert_eq!(cfg, st.cfg);
                }
            }
        }
    }

    #[test]
    fn all_switches_are_independent_and_reversible() {
        let mut original = Config::default();
        original.bar.pins = Some(vec!["editor".into(), "browser".into()]);
        original.bar.show_greeting = false;
        original.relab.pins_by_desktop.insert("office".into(), vec!["mail".into()]);
        let values = |c: &Config| {
            let mut r = c.relab.clone();
            features().into_iter().chain(effects()).map(|f| *(f.flag)(&mut r)).collect::<Vec<_>>()
        };
        for (i, feature) in features().into_iter().chain(effects()).enumerate() {
            let mut changed = original.clone();
            feature.flip(&mut changed);
            let mut expected = values(&original);
            expected[i] ^= true;
            assert_eq!(values(&changed), expected);
            assert_eq!(changed.bar, original.bar);
            feature.flip(&mut changed);
            assert_eq!(changed, original);
        }
    }
}
