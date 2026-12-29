//! Локальные ответы для поиска. Сетевые действия доступны только через штатные команды.
use crate::{calc, relab::Relab, search};

pub fn alias(r: &Relab, q: &str) -> Option<(&'static str, String)> {
    if !r.aliases_enabled || search::shortcut(q).is_some() {
        return None;
    }
    let (key, rest) = q.split_once(' ')?;
    let target = r.aliases.split(';').filter_map(|pair| pair.split_once('=')).find(|(k, _)| k.trim().to_lowercase() == key.to_lowercase() && key.chars().all(char::is_alphabetic))?.1.trim();
    if target.contains(char::is_whitespace) {
        return None;
    }
    search::shortcut(&format!("{target} {rest}"))
}

// Приводим школьную запись площади к одной форме.
fn normal(q: &str) -> String {
    let mut s = q.to_lowercase().replace(['→', '='], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    for (name, short) in [("километр", "км"), ("сантиметр", "см"), ("миллиметр", "мм"), ("метр", "м"), ("килограмм", "кг"), ("грамм", "г")] {
        for end in ["ов", "ах", "ы", "а", ""] {
            s = s.replace(&format!("{name}{end}"), short);
        }
    }
    for (word, short) in [
        ("милях", "мили"),
        ("милю", "мили"),
        ("миля", "мили"),
        ("милей", "мили"),
        ("футов", "ft"),
        ("футах", "ft"),
        ("дюймах", "inch"),
        ("дюймов", "inch"),
        ("часов", "ч"),
        ("минуты", "мин"),
        ("минутах", "мин"),
        ("секундах", "сек"),
    ] {
        s = s.replace(word, short);
    }
    for prefix in ["квадратных ", "квадратные ", "квадратный ", "кв. ", "кв.", "кв "] {
        for u in ["км", "см", "мм", "м"] {
            s = s.replace(&format!("{prefix}{u}"), &format!("{u}²"));
        }
    }
    for u in ["км", "см", "мм", "м", "km", "cm", "mm", "m"] {
        for suffix in ["^2", "2"] {
            s = s.replace(&format!("{u}{suffix}"), &format!("{u}²"));
        }
    }
    s
}
pub fn alternatives(r: &Relab, q: &str, ru: bool) -> Vec<String> {
    if !r.units || q.len() > 256 {
        return vec![];
    }
    let s = normal(q);
    let Some((num, src, tail)) = split_unit(&s) else { return vec![] };
    if !matches!(tail, "" | "в" | "to" | "in") {
        return vec![];
    }
    let Some((kind, scale, shift)) = unit(src) else { return vec![] };
    let names = if ru {
        ["м", "мили", "км", "см", "мм", "ft", "кг", "г", "lb", "c", "f", "ч", "мин", "сек", "м²", "см²", "км²", "га"]
    } else {
        ["m", "miles", "km", "cm", "mm", "ft", "kg", "g", "lb", "c", "f", "h", "min", "s", "m²", "cm²", "km²", "ha"]
    };
    names.iter().filter(|n| unit(n) != Some((kind, scale, shift))).filter_map(|n| convert(num, src, n)).collect()
}
pub fn hint(r: &Relab, q: &str, ru: bool) -> &'static str {
    let s = normal(q);
    let pick = |a, b| if ru { a } else { b };
    if q.is_empty() {
        return pick("Пример — 100 м в см", "Example — 100 m to cm");
    }
    if let Some((_, src, tail)) = split_unit(&s) {
        if !r.units {
            return pick("Включите «Длина, площадь и вес» ниже", "Enable unit conversion below");
        }
        if let Some(to) = tail.split_whitespace().last() {
            if src.ends_with('²') && unit(to).is_some_and(|u| u.0 == 0) {
                return pick("Для площади нужны см². Напишите «в кв см»", "Area needs square units. Try “to cm²”");
            }
        }
        return pick("Укажите обе меры. Например, 5 кг в г", "Use matching units, e.g. 5 kg to g");
    }
    if s.starts_with('#') || s.starts_with("rgb") {
        return pick("Включите цвет и введите #336699", "Enable colours and type #336699");
    }
    if matches!(s.as_str(), "заметка" | "memo") {
        return pick("Сначала запишите заметку ниже", "Write your note below first");
    }
    pick("Попробуйте 2+3 или 10 км в м", "Try 2+3 or 10 km to m")
}
pub fn panel(r: &Relab, q: &str) -> Option<String> {
    answer(r, q).or_else(|| calc::eval(q, true).map(calc::show))
}
fn split_unit(s: &str) -> Option<(&str, &str, &str)> {
    let n = s.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',' | '+' | '-'))?;
    if n == 0 {
        return None;
    }
    let rest = s[n..].trim_start();
    let src = rest.split_whitespace().next()?;
    unit(src)?;
    Some((&s[..n], src, rest[src.len()..].trim()))
}
// Незаконченные команды не отправляем в веб-поиск.
pub fn reserved(r: &Relab, q: &str) -> bool {
    let s = normal(q);
    let first = s.split_whitespace().next().unwrap_or("");
    (r.memo_enabled && matches!(s.as_str(), "memo" | "заметка"))
        || (r.base_tool && matches!(first, "hex" | "bin" | "dec"))
        || (r.palette_tool && (first == "rgb" || first.starts_with("rgb(") || (s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit()))))
        || (r.units && split_unit(&s).is_some())
}

pub fn answer(r: &Relab, q: &str) -> Option<String> {
    let q = q.trim();
    if q.is_empty() || q.len() > 512 {
        return None;
    }
    if r.units {
        let lower = normal(q);
        if let Some((num, src, tail)) = split_unit(&lower) {
            let mut dest = tail.split_whitespace();
            let first = dest.next()?;
            let to = if matches!(first, "в" | "to" | "in") && dest.clone().next().is_some() { dest.next()? } else { first };
            if dest.next().is_some() {
                return None;
            }
            return convert(num, src, to);
        }
    }
    if r.palette_tool && q.to_lowercase().starts_with("rgb ") {
        return rgb(&q[4..].replace(',', " "));
    }
    if r.base_tool {
        for cmd in ["hex", "bin", "dec"] {
            if q.get(..3).is_some_and(|p| p.eq_ignore_ascii_case(cmd)) && q.as_bytes().get(3).is_some_and(u8::is_ascii_digit) {
                return answer(r, &format!("{cmd} {}", &q[3..]));
            }
        }
    }
    if r.memo_enabled && !r.memo.is_empty() && matches!(q.to_lowercase().as_str(), "memo" | "заметка") {
        return Some(r.memo.clone());
    }
    if r.palette_tool {
        if let Some(h) = q.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())) {
            let [_, red, green, blue] = u32::from_str_radix(h, 16).ok()?.to_be_bytes();
            return Some(format!("rgb({red}, {green}, {blue})"));
        }
        if q.get(..4).is_some_and(|s| s.eq_ignore_ascii_case("rgb(")) {
            return rgb(&q.get(4..)?.strip_suffix(')')?.replace(',', " "));
        }
    }
    let lower = q.to_lowercase();
    let mut parts = lower.split_whitespace();
    let a = parts.next()?;
    if r.palette_tool && a == "rgb" {
        return rgb(lower.strip_prefix("rgb")?);
    }
    let b = parts.next()?;
    if parts.next().is_none() {
        if !r.base_tool {
            return None;
        }
        return match a {
            "hex" => Some(format!("{:X}", b.parse::<u64>().ok()?)),
            "bin" => Some(format!("{:b}", b.parse::<u64>().ok()?)),
            "dec" => Some(u64::from_str_radix(b.trim_start_matches("0x"), 16).ok()?.to_string()),
            _ => None,
        };
    };
    None
}
fn convert(a: &str, b: &str, dest: &str) -> Option<String> {
    let x = a.replace(',', ".").parse::<f64>().ok()?;
    let (kind, factor, offset) = unit(b)?;
    let (other, scale, shift) = unit(dest)?;
    if kind != other {
        return None;
    }
    let y = (x * factor + offset - shift) / scale;
    if !y.is_finite() {
        return None;
    }
    let value = if y != 0. && !(1e-8..1e12).contains(&y.abs()) { format!("{y:.8e}") } else { calc::show(y) };
    Some(format!("{value} {dest}"))
}
fn rgb(s: &str) -> Option<String> {
    let mut it = s.split_whitespace();
    let [a, b, c] = [it.next()?, it.next()?, it.next()?].map(str::parse::<u8>);
    if it.next().is_some() {
        return None;
    }
    Some(format!("#{:02X}{:02X}{:02X}", a.ok()?, b.ok()?, c.ok()?))
}
// Группа, масштаб и смещение относительно базовой единицы.
fn unit(s: &str) -> Option<(u8, f64, f64)> {
    Some(match s {
        "м²" | "m²" => (4, 1., 0.),
        "см²" | "cm²" => (4, 0.0001, 0.),
        "мм²" | "mm²" => (4, 0.000001, 0.),
        "км²" | "km²" => (4, 1000000., 0.),
        "га" | "ha" => (4, 10000., 0.),
        "km" | "км" => (0, 1000., 0.),
        "m" | "м" => (0, 1., 0.),
        "cm" | "см" => (0, 0.01, 0.),
        "mm" | "мм" => (0, 0.001, 0.),
        "mi" | "mile" | "miles" | "мили" | "миль" => (0, 1609.344, 0.),
        "ft" | "feet" => (0, 0.3048, 0.),
        "in" | "inch" => (0, 0.0254, 0.),
        "kg" | "кг" => (1, 1., 0.),
        "g" | "г" => (1, 0.001, 0.),
        "lb" | "lbs" => (1, 0.45359237, 0.),
        "c" | "°c" | "с" | "°с" => (2, 1., 0.),
        "f" | "°f" => (2, 5. / 9., -160. / 9.),
        "h" | "ч" => (3, 3600., 0.),
        "min" | "мин" => (3, 60., 0.),
        "s" | "сек" => (3, 1., 0.),
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn miles() {
        let r = Relab { units: true, ..Default::default() };
        assert_eq!(answer(&r, "1 км в милях").as_deref(), Some("0.6213711922 мили"));
        assert!(alternatives(&r, "1 км", true).contains(&"0.6213711922 мили".to_string()));
    }
    #[test]
    fn area_and_length() {
        let r = Relab { units: true, ..Default::default() };
        for q in ["100 кв м в кв см", "100 м² в см²", "100 м2 в см2", "100 квадратных метров в квадратные сантиметры"] {
            assert_eq!(answer(&r, q).as_deref(), Some("1000000 см²"), "{q}")
        }
        assert_eq!(answer(&r, "100 см в метры").as_deref(), Some("1 м"));
        assert_eq!(answer(&r, "100 м в см").as_deref(), Some("10000 см"));
        assert!(reserved(&r, "100 кв м в см") && answer(&r, "100 кв м в см").is_none());
        assert_eq!(panel(&r, "2+3").as_deref(), Some("5"));
    }
    #[test]
    fn flexible_input() {
        let r = Relab { units: true, palette_tool: true, base_tool: true, ..Default::default() };
        for q in ["10км в м", "10 км м", "10 км = м", "10КМ → М"] {
            assert_eq!(answer(&r, q).as_deref(), Some("10000 м"))
        }
        assert_eq!(answer(&r, "hex255").as_deref(), Some("FF"));
        assert_eq!(answer(&r, "rgb 51,102,153").as_deref(), Some("#336699"));
        assert!(reserved(&r, "10 км в") && reserved(&r, "hex foo"));
    }
    #[test]
    fn conversions() {
        let r = Relab { units: true, ..Default::default() };
        for (q, v) in [("10 km to miles", "6.2137119224 miles"), ("72 F in C", "22.2222222222 c"), ("1,5 км в м", "1500 м"), ("0 c to f", "32 f")] {
            assert_eq!(answer(&r, q).as_deref(), Some(v))
        }
        for q in ["1 m to kg", "NaN km to m", "2 km to m extra", "hex 255"] {
            assert_eq!(answer(&r, q), None)
        }
    }
    #[test]
    fn offline_tools() {
        let r = Relab { base_tool: true, palette_tool: true, memo_enabled: true, memo: "план".into(), ..Default::default() };
        for (q, v) in [("hex 255", "FF"), ("bin 42", "101010"), ("dec FF", "255"), ("#336699", "rgb(51, 102, 153)"), ("rgb(51, 102, 153)", "#336699"), ("заметка", "план")] {
            assert_eq!(answer(&r, q).as_deref(), Some(v));
            assert_eq!(answer(&Relab::default(), q), None)
        }
        assert_eq!(answer(&r, "rgb 256 0 0"), None);
    }
    #[test]
    fn only_known_aliases() {
        let r = Relab { aliases_enabled: true, aliases: "г=gh;yt=wiki;evil=cmd".into(), ..Default::default() };
        assert_eq!(alias(&r, "г smooth"), search::shortcut("gh smooth"));
        assert!(alias(&r, "yt video").is_none() && alias(&r, "evil foo").is_none());
    }
}
