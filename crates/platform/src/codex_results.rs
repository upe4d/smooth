//! Только непрочитанные ответы настольного Codex. Тексты сообщений и содержимое файлов сессий не нужны.
use crate::sqlite::Db;
use std::ffi::CStr;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub id: String,
    pub title: String,
    pub turn: String,
}
pub fn url(id: &str) -> Option<String> {
    let valid = id.len() == 36 && id.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() });
    valid.then(|| format!("codex://threads/{id}"))
}

const UNREAD: &CStr = c"SELECT t.id, substr(t.title,1,100)
    FROM threads t JOIN thread_read_receipts r ON r.thread_id=t.id
    WHERE t.archived=0 AND (t.thread_source IS NULL OR t.thread_source='user')
      AND r.first_unread_turn IS NOT NULL
    ORDER BY t.updated_at DESC LIMIT ?1";
const LAST: &CStr = c"SELECT status, turn_id FROM thread_turns WHERE thread_id=?1 ORDER BY rollout_ordinal DESC LIMIT 1";

fn completed(id: &str, title: &str, turn: &[String]) -> Option<Reply> {
    let [status, key] = turn else { return None };
    if status != "completed" || key.is_empty() || url(id).is_none() {
        return None;
    }
    let clean = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = if clean.is_empty() { "Codex".into() } else { clean.chars().take(80).collect() };
    Some(Reply { id: id.to_owned(), title, turn: key.clone() })
}

pub fn unread(home: &Path) -> Option<Vec<Reply>> {
    let state = Db::open(&home.join("state_5.sqlite"))?;
    let history = Db::open(&home.join("thread_history_1.sqlite"))?;
    let mut list = vec![];
    for row in state.rows(UNREAD, 128)? {
        let [id, title] = row.as_slice() else { continue };
        if let Some(reply) = history.rows_text(LAST, id)?.first().and_then(|turn| completed(id, title, turn)) {
            list.push(reply);
        }
    }
    Some(list)
}

/// Первый снимок заполняет список без шквала уведомлений о старых чатах.
pub fn newly_finished<'a>(previous: Option<&[Reply]>, now: &'a [Reply]) -> Option<&'a Reply> {
    let before = previous?;
    now.iter().find(|r| !before.iter().any(|old| old.id == r.id && old.turn == r.turn))
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "12345678-1234-1234-1234-123456789abc";
    #[test]
    fn only_a_new_complete_turn_opens_a_valid_local_link() {
        for status in ["inProgress", "failed", "interrupted"] {
            assert!(completed(ID, "Title", &[status.into(), "a".into()]).is_none());
        }
        let a = completed(ID, "Title\ntext", &["completed".into(), "a".into()]).unwrap();
        let b = Reply { turn: "b".into(), ..a.clone() };
        assert_eq!(a.title, "Title text");
        assert_eq!(url(&a.id), Some(format!("codex://threads/{ID}")));
        for bad in ["", "../start", "https://example.test", "12345678-1234-1234-1234-123456789ab/", "12345678-1234-1234-1234-123456789abc?x"] {
            assert!(url(bad).is_none());
        }
        let old = std::slice::from_ref(&a);
        assert!(newly_finished(None, old).is_none());
        assert!(newly_finished(Some(old), old).is_none());
        assert_eq!(newly_finished(Some(old), std::slice::from_ref(&b)), Some(&b));
    }
    #[test]
    #[ignore = "requires local Codex Desktop"]
    fn check_live_read_receipts() {
        let home = std::env::var_os("CODEX_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap()).join(".codex"));
        let replies = unread(&home).unwrap();
        assert!(replies.iter().all(|r| url(&r.id).is_some()));
        let history = Db::open(&home.join("thread_history_1.sqlite")).unwrap();
        assert!(history.rows_text(LAST, ID).is_some());
    }
}
