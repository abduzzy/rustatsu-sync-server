//! Notices when the app sends fields this server doesn't know, which means the
//! app has changed. The fields are ignored so that sync keeps working.

use std::{
    collections::BTreeSet,
    sync::{Mutex, PoisonError},
};

use axum::http::HeaderMap;
use serde::{Deserialize, Deserializer};
use serde_ignored::Path;

const APP_VERSION_HEADER: &str = "x-app-version";

/// The app sends all of these in every upload, `null` when not in use.
const SHARED_FIELDS: [&str; 3] = ["history", "categories", "favourites"];

// Names come from clients, so limit what they can put in memory and the log.
const MAX_REPORTED: usize = 100;
const MAX_NAME_CHARS: usize = 100;

static REPORTED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// `T`, plus the names of the fields that were ignored while reading it.
pub struct WithUnknownFields<T> {
    value: T,
    unknown: BTreeSet<String>,
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for WithUnknownFields<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut unknown = BTreeSet::new();
        let value = serde_ignored::deserialize(deserializer, |path| {
            if unknown.len() < MAX_REPORTED {
                let name = field_name(&path);
                if !SHARED_FIELDS.contains(&name.as_str()) {
                    unknown.insert(name);
                }
            }
        })?;

        Ok(Self { value, unknown })
    }
}

impl<T> WithUnknownFields<T> {
    /// Logs each unknown field once until the server restarts. Only names are
    /// logged, never values.
    pub fn report(self, headers: &HeaderMap) -> T {
        if !self.unknown.is_empty() {
            let app_version = headers
                .get(APP_VERSION_HEADER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<u32>().ok());
            for field in not_reported_yet(&REPORTED, self.unknown) {
                tracing::warn!(
                    field,
                    app_version,
                    "unknown field in sync upload, ignored: {field}"
                );
            }
        }

        self.value
    }
}

/// Like `history[].manga.title`: the same for every row.
fn field_name(path: &Path) -> String {
    fn write(path: &Path, name: &mut String) {
        match path {
            Path::Root => {}
            Path::Seq { parent, .. } => {
                write(parent, name);
                name.push_str("[]");
            }
            Path::Map { parent, key } => {
                write(parent, name);
                if !name.is_empty() {
                    name.push('.');
                }
                name.push_str(key);
            }
            Path::Some { parent }
            | Path::NewtypeStruct { parent }
            | Path::NewtypeVariant { parent } => write(parent, name),
        }
    }

    let mut name = String::new();
    write(path, &mut name);
    name.chars().take(MAX_NAME_CHARS).collect()
}

fn not_reported_yet(reported: &Mutex<BTreeSet<String>>, fields: BTreeSet<String>) -> Vec<String> {
    let mut reported = reported.lock().unwrap_or_else(PoisonError::into_inner);
    fields
        .into_iter()
        .filter(|field| reported.len() < MAX_REPORTED && reported.insert(field.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::request::UserHistoryRequest;

    fn unknown(json: &str) -> Vec<String> {
        serde_json::from_str::<WithUnknownFields<UserHistoryRequest>>(json)
            .unwrap()
            .unknown
            .into_iter()
            .collect()
    }

    #[test]
    fn names_unknown_fields_once_for_all_rows() {
        let row = r#"{"manga_id": 1, "created_at": 1, "updated_at": 1, "chapter_id": 1,
            "page": 0, "scroll": 0, "percent": 0, "chapters": 1, "deleted_at": 0, "mood": "x",
            "manga": {"manga_id": 1, "title": "t", "url": "", "public_url": "", "rating": 0,
                "cover_url": "", "source": "", "subtitle": {"a": 1},
                "tags": [{"tag_id": 1, "title": "", "key": "", "source": "", "color": 1}]}}"#;

        assert_eq!(
            unknown(&format!(
                r#"{{"history": [{row}, {row}], "timestamp": 1, "device": "x"}}"#
            )),
            [
                "device",
                "history[].manga.subtitle",
                "history[].manga.tags[].color",
                "history[].mood"
            ]
        );
    }

    #[test]
    fn accepts_what_the_app_sends_today() {
        assert!(
            unknown(r#"{"history": [], "categories": null, "favourites": null, "timestamp": 1}"#)
                .is_empty()
        );
    }

    #[test]
    fn reports_each_field_once_and_stops_at_the_limit() {
        let reported = Mutex::default();
        let field = || BTreeSet::from(["a".to_string()]);
        assert_eq!(not_reported_yet(&reported, field()), ["a"]);
        assert!(not_reported_yet(&reported, field()).is_empty());

        let many = (0..500).map(|n| n.to_string()).collect();
        assert_eq!(not_reported_yet(&reported, many).len(), MAX_REPORTED - 1);
    }
}
