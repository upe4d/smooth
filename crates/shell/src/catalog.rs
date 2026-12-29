//! Только каталог. Строки поиска, заметки и буфер на сервер не уходят.
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Tool {
    pub id: String,
    pub ru: String,
    pub en: String,
    pub url: String,
}
impl Tool {
    pub fn title(&self) -> &str {
        if smooth_core::i18n::language_code() == "ru" {
            &self.ru
        } else {
            &self.en
        }
    }
}
pub fn parse(raw: &str) -> Option<Vec<Tool>> {
    let data: Value = serde_json::from_str(raw).ok()?;
    if data["version"] != 1 {
        return None;
    }
    let list = data["tools"].as_array()?;
    if list.is_empty() || list.len() > 64 {
        return None;
    }
    let mut tools = Vec::<Tool>::new();
    for row in list {
        let id = row["id"].as_str()?;
        // Старые сетевые каталоги ещё содержат убранный блокнот.
        if id=="notepad" {continue;}
        if id.is_empty() || id.len() > 56 || !id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') || tools.iter().any(|t| t.id == id) {
            return None;
        }
        let path = if id == "reclip" { "/reclip/".to_owned() } else { format!("/browsery/tools/{id}/") };
        if row["path"] != path {
            return None;
        }
        let title = |key: &str| row[key].as_str().filter(|v| !v.is_empty() && v.len() <= 160 && !v.contains(char::is_control)).map(String::from);
        tools.push(Tool { id: id.into(), ru: title("title")?, en: title("en")?, url: format!("https://tools.crrl.ru{path}") });
    }
    Some(tools)
}
pub fn bundled() -> Vec<Tool> {
    parse(include_str!("catalog.json")).unwrap_or_default()
}
#[test]
fn rejects_external_pages() {
    assert_eq!(bundled().len(), 14);
    assert!(parse(&include_str!("catalog.json").replace("/reclip/", "https://example.org/")).is_none());
}

// Сокращатель имеет собственный API. В список Пуска его не добавляем.
pub fn window_tools(catalog:&[Tool])->Vec<Tool>{
    let known=bundled();
    let mut list:Vec<_>=catalog.iter().filter(|t|known.iter().any(|b|b.id==t.id)).cloned().collect();
    list.insert(0,Tool{id:"reference".into(),ru:"Справочник кода".into(),en:"Code reference".into(),url:"https://tools.crrl.ru/reference/".into()});
    list.insert(0,Tool{id:"share-image".into(),ru:"Передать картинку".into(),en:"Share an image".into(),url:"https://tools.crrl.ru/i/".into()});
    list.insert(0,Tool{id:"privatebin".into(),ru:"Заметка по ссылке".into(),en:"Share a note".into(),url:"https://tools.crrl.ru/n/".into()});
    list.insert(0,Tool{id:"shortener".into(),ru:"Сократить ссылку".into(),en:"Shorten a link".into(),url:"https://tools.crrl.ru/shortener/".into()});
    list
}
