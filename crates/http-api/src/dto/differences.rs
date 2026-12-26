use std::{
    collections::{BTreeMap, HashMap},
    fmt,
    hash::Hash,
};

use rustatsu_core::application::text::is_stored_form;

/// How many rows differ between an upload and the stored data, by field name.
/// It decides between `204` and `200`, and goes to the log, so it holds names
/// and counts only, never the user's data.
#[derive(Default)]
pub(crate) struct Differences(BTreeMap<String, usize>);

impl Differences {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn check(&mut self, field: &str, same: bool) {
        if !same {
            self.add(field, 1);
        }
    }

    fn add(&mut self, field: &str, count: usize) {
        *self.0.entry(field.to_string()).or_default() += count;
    }

    /// Match rows by key, then compare each pair.
    pub(crate) fn compare_lists<Stored, Sent, Key: Eq + Hash>(
        &mut self,
        name: &str,
        (stored, stored_key): (&[Stored], fn(&Stored) -> Key),
        (sent, sent_key): (&[Sent], fn(&Sent) -> Key),
        compare: fn(&Stored, &Sent, &mut Self),
    ) {
        let mut only_stored: HashMap<Key, &Stored> =
            stored.iter().map(|row| (stored_key(row), row)).collect();
        let mut not_matched = 0;
        for row in sent {
            match only_stored.remove(&sent_key(row)) {
                Some(stored_row) => compare(stored_row, row, self),
                // Not stored, or sent twice.
                None => not_matched += 1,
            }
        }
        if !only_stored.is_empty() {
            self.add(&format!("{name} only on server"), only_stored.len());
        }
        if not_matched > 0 {
            self.add(&format!("{name} only in upload"), not_matched);
        }
    }
}

impl fmt::Display for Differences {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, (field, count)) in self.0.iter().enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(f, "{separator}{field}: {count}")?;
        }
        Ok(())
    }
}

pub(crate) fn is_stored_option(stored: &Option<String>, sent: Option<&str>, max: usize) -> bool {
    match (stored, sent) {
        (Some(stored), Some(sent)) => is_stored_form(stored, sent, max),
        (None, None) => true,
        _ => false,
    }
}
