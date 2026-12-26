/// Column sizes, in characters. The sync reply compares against text shortened
/// to these same sizes, so both sides must use the same constants.
pub mod limit {
    pub const MANGA_TEXT: usize = 1020;
    pub const MANGA_AUTHOR: usize = 120;
    pub const MANGA_SOURCE: usize = 120;
    pub const MANGA_CONTENT_RATING: usize = 100;
    pub const MANGA_STATE: usize = 24;
    pub const TAG_TITLE: usize = 250;
    pub const TAG_KEY: usize = 120;
    pub const TAG_SOURCE: usize = 120;
    pub const CATEGORY_TITLE: usize = 255;
    pub const CATEGORY_ORDER: usize = 16;
}

/// Shorten client text to its database column size. Without this, one overlong
/// value fails the whole sync, and every retry fails the same way.
pub fn truncate_field(field_name: &str, value: String, max_len: usize) -> String {
    if value.chars().count() <= max_len {
        return value;
    }

    tracing::debug!("truncating {field_name} to {max_len} chars");
    value.chars().take(max_len).collect()
}

/// Whether `stored` is what `truncate_field` keeps of `sent`.
pub fn is_stored_form(stored: &str, sent: &str, max_len: usize) -> bool {
    match sent.char_indices().nth(max_len) {
        Some((end, _)) => stored == &sent[..end],
        None => stored == sent,
    }
}

#[cfg(test)]
mod tests {
    use super::{is_stored_form, truncate_field};

    #[test]
    fn stored_form_matches_what_truncating_keeps() {
        for sent in ["漫画漫画", "漫画漫", "漫画", ""] {
            let stored = truncate_field("f", sent.to_string(), 3);
            assert!(is_stored_form(&stored, sent, 3), "{sent}");
        }
        assert!(!is_stored_form("漫画", "漫画漫画", 3));
        assert!(!is_stored_form("漫画漫画", "漫画漫画", 3));
    }

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(truncate_field("f", "漫画漫画".to_string(), 3), "漫画漫");
        assert_eq!(truncate_field("f", "漫画".to_string(), 2), "漫画");
    }
}
