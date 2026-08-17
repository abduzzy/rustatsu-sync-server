//! JSON rows of a Kotatsu backup. See `docs/backup-format.md`.
//!
//! Optional fields are those with a default in the app, which also reads
//! `null` as "use the default".

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct IndexRow {
    pub app_id: Option<String>,
    pub app_version: Option<i64>,
    pub created_at: Option<i64>,
}

/// `M` is a reference when writing, so shared manga aren't copied.
#[derive(Serialize, Deserialize)]
pub struct HistoryRow<M> {
    pub manga_id: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub chapter_id: i64,
    pub page: i32,
    pub scroll: Option<f32>,
    pub percent: Option<f32>,
    pub chapters: Option<i32>,
    pub manga: M,
}

#[derive(Serialize, Deserialize)]
pub struct CategoryRow {
    /// 32-bit in the app.
    pub category_id: i32,
    pub created_at: i64,
    pub sort_key: i32,
    pub title: String,
    pub order: Option<String>,
    pub track: Option<bool>,
    pub show_in_lib: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct FavouriteRow<M> {
    pub manga_id: i64,
    pub category_id: i64,
    pub sort_key: Option<i32>,
    pub pinned: Option<bool>,
    pub created_at: i64,
    pub manga: M,
}

#[derive(Serialize, Deserialize)]
pub struct MangaRow {
    pub id: i64,
    pub title: String,
    pub alt_title: Option<String>,
    pub url: String,
    pub public_url: String,
    pub rating: Option<f32>,
    pub nsfw: Option<bool>,
    pub content_rating: Option<String>,
    pub cover_url: String,
    pub large_cover_url: Option<String>,
    pub state: Option<String>,
    pub author: Option<String>,
    pub source: String,
    pub tags: Option<Vec<TagRow>>,
}

#[derive(Serialize, Deserialize)]
pub struct TagRow {
    pub id: i64,
    pub title: String,
    pub key: String,
    pub source: String,
    pub pinned: Option<bool>,
}

/// The app writes `NaN` and `Infinity`, which JSON doesn't allow. Turn them
/// into `null`, leaving text inside strings alone.
pub fn replace_special_numbers(json: &str) -> Cow<'_, str> {
    if !json.contains("NaN") && !json.contains("Infinity") {
        return Cow::Borrowed(json);
    }

    let mut output = String::with_capacity(json.len());
    let mut in_string = false;
    let mut rest = json;
    while let Some(character) = rest.chars().next() {
        if in_string {
            // Skip an escaped character together with its backslash.
            let length = match character {
                '\\' => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
                _ => character.len_utf8(),
            };
            in_string = character != '"';
            output.push_str(&rest[..length]);
            rest = &rest[length..];
            continue;
        }

        if let Some(after) = ["NaN", "-Infinity", "Infinity"]
            .iter()
            .find_map(|token| rest.strip_prefix(token))
        {
            output.push_str("null");
            rest = after;
            continue;
        }

        in_string = character == '"';
        output.push(character);
        rest = &rest[character.len_utf8()..];
    }

    Cow::Owned(output)
}

#[cfg(test)]
mod tests {
    use super::replace_special_numbers;

    #[test]
    fn replaces_special_numbers_outside_strings_only() {
        assert_eq!(
            replace_special_numbers(r#"{"a":NaN,"b":-Infinity,"c":[Infinity,-1]}"#),
            r#"{"a":null,"b":null,"c":[null,-1]}"#
        );
        let untouched = r#"{"NaN":"漫 \" NaN \\","b":"Infinity"}"#;
        assert_eq!(replace_special_numbers(untouched), untouched);
    }
}
