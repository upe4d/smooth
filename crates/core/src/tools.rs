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

pub fn answer(r: &Relab, q: &str) -> Option<String> {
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
    let Some(join) = parts.next() else {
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
    if !r.units || !matches!(join, "to" | "in" | "в") {
        return None;
    }
    let dest = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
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
        "km" | "км" => (0, 1000., 0.),
        "m" | "м" => (0, 1., 0.),
        "cm" | "см" => (0, 0.01, 0.),
        "mm" | "мм" => (0, 0.001, 0.),
        "mi" | "mile" | "miles" | "миль" => (0, 1609.344, 0.),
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
