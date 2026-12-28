//! Text found in a picture: which reading of it to believe, and what of it is chosen.
use crate::{rect, Rect};

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub r: Rect,
    /// Where its words are. In the text there is a space between them.
    pub words: Vec<Rect>,
}
/// How much a line looks like something a person has written. The reader for the wrong alphabet makes
/// words like `npvtBeT` of what it sees.
fn sense(s: &str) -> f32 {
    let latin_line = s.chars().filter(|c| c.is_ascii_alphabetic()).count() * 2 > s.chars().filter(|c| c.is_alphabetic()).count();
    let word = |w: &str| {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        let n = w.chars().filter(|c| c.is_alphabetic()).count() as f32;
        let latin = w.chars().any(|c| c.is_ascii_alphabetic());
        let other = w.chars().any(|c| c.is_alphabetic() && !c.is_ascii() && !('\u{c0}'..='\u{24f}').contains(&c));
        let cased = w.chars().skip(1).any(|c| c.is_uppercase()) && w.chars().any(|c| c.is_lowercase());
        let digits = n > 0.0 && w.chars().any(|c| c.is_ascii_digit());
        let mute = n > 3.0 && latin && !w.to_lowercase().contains(['a', 'e', 'i', 'o', 'u', 'y']);
        // `апу` for `any`, `fi]es` for `files`, `fjnjshed` for `finished`.
        let alike = latin_line && other && w.chars().all(|c| "аеорсухкмтнвипАВЕКМНОРСТУХ".contains(c));
        let broken = w.contains(['[', ']', '|', '{', '}']);
        let hooked = latin && w.as_bytes().windows(2).any(|p| p[0] == b'j' && p[1].is_ascii_lowercase() && !b"aeiouy".contains(&p[1]));
        if alike || broken || hooked || latin && other || cased || digits || mute {
            n * 0.2
        } else {
            n
        }
    };
    s.split_whitespace().map(word).sum()
}
fn meet(a: Rect, b: Rect) -> bool {
    let h = a.bottom().min(b.bottom()) - a.y.max(b.y);
    let w = a.right().min(b.right()) - a.x.max(b.x);
    h > a.h.min(b.h) * 0.5 && w > 0.0
}

/// One reading out of several of the same picture, line by line whichever makes the most sense.
pub fn best(mut readings: Vec<Vec<Line>>) -> Vec<Line> {
    let whole = |v: &Vec<Line>| v.iter().map(|l| sense(&l.text)).sum::<f32>();
    readings.sort_by(|a, b| whole(b).total_cmp(&whole(a)));
    let mut all = readings.into_iter();
    let mut out = all.next().unwrap_or_default();
    for l in all.flatten() {
        let there: f32 = out.iter().filter(|o| meet(o.r, l.r)).map(|o| sense(&o.text)).sum();
        if sense(&l.text) > there + 1.0 {
            out.retain(|o| !meet(o.r, l.r));
            out.push(l);
        }
    }
    out.sort_by(|a, b| a.r.y.total_cmp(&b.r.y).then(a.r.x.total_cmp(&b.r.x)));
    out
}

/// Text as it stands in the picture, for the clipboard.
pub fn plain(lines: &[Line]) -> String {
    let mut out = String::new();
    let mut last: Option<Rect> = None;
    for l in lines {
        out += match last {
            None => "",
            Some(p) if meet(p, rect(p.x, l.r.y, p.w, l.r.h)) => "  ",
            Some(p) if l.r.y - p.bottom() > p.h * 1.2 => "\n\n",
            Some(_) => "\n",
        };
        out += &l.text;
        last = Some(l.r);
    }
    out
}

/// What of the text somebody means who drags from here to there: every word that was touched. A click means the line.
pub fn picked(lines: &[Line], from: (f32, f32), to: (f32, f32)) -> Vec<Line> {
    let (x, y) = (from.0.min(to.0), from.1.min(to.1));
    let (right, bottom) = (from.0.max(to.0), from.1.max(to.1));
    let touched = |r: &Rect| r.x <= right && r.right() >= x && r.y <= bottom && r.bottom() >= y;
    if right - x < 5.0 && bottom - y < 5.0 {
        return lines.iter().find(|l| touched(&l.r)).cloned().into_iter().collect();
    }
    let part = |l: &Line| {
        let (text, words): (Vec<&str>, Vec<Rect>) = l.text.split(' ').zip(&l.words).filter(|w| touched(w.1)).unzip();
        let (first, last) = (words.first()?, words.last()?);
        Some(Line { text: text.join(" "), r: rect(first.x, l.r.y, last.right() - first.x, l.r.h), words })
    };
    lines.iter().filter_map(part).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(text: &str, x: f32, y: f32) -> Line {
        let mut at = x;
        let word = |w: &str| {
            let r = rect(at, y, w.chars().count() as f32 * 8.0, 16.0);
            at = r.right() + 8.0;
            r
        };
        let words = text.split(' ').map(word).collect();
        Line { text: text.into(), r: rect(x, y, text.chars().count() as f32 * 8.0, 16.0), words }
    }
    #[test]
    fn takes_the_words_that_were_dragged_over() {
        let v = [l("Order number 4815", 0.0, 0.0), l("Total 99", 0.0, 20.0), l("Menu", 400.0, 0.0)];
        let text = |from, to| plain(&picked(&v, from, to));
        assert_eq!(text((60.0, 8.0), (130.0, 9.0)), "number 4815");
        assert_eq!(text((130.0, 9.0), (60.0, 8.0)), "number 4815", "to the left as well");
        assert_eq!(text((50.0, 4.0), (200.0, 30.0)), "number 4815\n99", "not the other column");
        assert_eq!(text((60.0, 25.0), (61.0, 25.0)), "Total 99", "a click takes the line");
        assert_eq!(text((300.0, 0.0), (302.0, 1.0)), "");
        assert_eq!(text((200.0, 40.0), (390.0, 90.0)), "");
        let one = &picked(&v, (60.0, 8.0), (130.0, 9.0))[0];
        assert_eq!((one.r.x, one.r.right(), one.words.len()), (48.0, 136.0, 2));
    }
    #[test]
    fn believes_the_reader_that_makes_sense() {
        let russian = vec![l("Привет мир", 0.0, 0.0), l("Орen апу fi]es fjnjshed", 0.0, 40.0)];
        let english = vec![l("npvtBeT Mvp", 0.0, 1.0), l("Open any files finished", 0.0, 40.0)];
        for v in [vec![russian.clone(), english.clone()], vec![english, russian]] {
            assert_eq!(best(v).iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["Привет мир", "Open any files finished"]);
        }
        assert!(best(vec![]).is_empty());
    }
    #[test]
    fn plain_text_keeps_its_lines() {
        assert_eq!(plain(&[l("a", 0.0, 0.0), l("b", 90.0, 1.0), l("c", 0.0, 20.0), l("d", 0.0, 90.0)]), "a  b\nc\n\nd");
    }
}
