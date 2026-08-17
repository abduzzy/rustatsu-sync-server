/// Shorten client text to its database column size. Without this, one overlong
/// value fails the whole sync, and every retry fails the same way.
pub fn truncate_field(field_name: &str, value: String, max_len: usize) -> String {
    if value.chars().count() <= max_len {
        return value;
    }

    tracing::debug!("truncating {field_name} to {max_len} chars");
    value.chars().take(max_len).collect()
}

#[cfg(test)]
mod tests {
    use super::truncate_field;

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(truncate_field("f", "漫画漫画".to_string(), 3), "漫画漫");
        assert_eq!(truncate_field("f", "漫画".to_string(), 2), "漫画");
    }
}
