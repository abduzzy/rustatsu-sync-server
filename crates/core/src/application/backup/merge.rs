//! Decides what an import changes. The rules are in `docs/backup-format.md`.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::application::{
    backup::model::{ImportSummary, SectionSummary},
    category::model::CategoryDto,
    error::ApplicationError,
    manga::model::MangaDto,
    tag::model::TagDto,
};
use crate::domain::{
    backup::model::{BackupData, ImportChanges},
    category::model::Category,
    error::DomainError,
    favourite::model::Favourite,
    history::model::History,
    manga::model::Manga,
    manga_tag::model::MangaTag,
    tag::model::Tag,
};

/// Gap left before IDs of new categories, so they don't clash with one just
/// created on a phone that hasn't synced yet.
const CATEGORY_ID_GAP: i64 = 1_000;

/// What the server has now, deleted rows included.
pub struct Stored {
    pub history: Vec<History>,
    pub categories: Vec<Category>,
    pub favourites: Vec<Favourite>,
}

pub fn merge(
    user_id: i64,
    stored: &Stored,
    backup: BackupData,
) -> Result<(ImportChanges, ImportSummary), ApplicationError> {
    let mut summary = ImportSummary {
        created_at: backup.created_at,
        skipped_sections: backup.skipped_sections,
        ..Default::default()
    };

    let history = merge_history(&stored.history, backup.history, &mut summary.history);
    let (categories, category_ids) = merge_categories(
        user_id,
        &stored.categories,
        backup.categories,
        &mut summary.categories,
    )?;
    let favourites = merge_favourites(
        &stored.favourites,
        backup.favourites,
        &category_ids,
        &mut summary,
    );

    let needed: HashSet<i64> = history
        .iter()
        .map(|item| item.manga_id)
        .chain(favourites.iter().map(|item| item.manga_id))
        .collect();
    // Through the DTOs, which shorten text to its column size.
    let manga = backup
        .manga
        .into_iter()
        .filter(|manga| needed.contains(&manga.id))
        .map(|manga| Manga::from(MangaDto::from(manga)))
        .collect();
    let manga_tags = backup
        .manga_tags
        .into_iter()
        .filter(|manga_tag| needed.contains(&manga_tag.manga_id))
        .map(|MangaTag { manga_id, tag }| MangaTag {
            manga_id,
            tag: Tag::from(TagDto::from(tag)),
        })
        .collect();

    Ok((
        ImportChanges {
            history,
            categories,
            favourites,
            manga,
            manga_tags,
        },
        summary,
    ))
}

fn merge_history(
    stored: &[History],
    backup: Vec<History>,
    summary: &mut SectionSummary,
) -> Vec<History> {
    let stored: HashMap<i64, &History> = stored.iter().map(|item| (item.manga_id, item)).collect();

    let mut newest: BTreeMap<i64, History> = BTreeMap::new();
    for item in backup {
        match newest.get(&item.manga_id) {
            Some(other) if other.updated_at >= item.updated_at => {}
            _ => {
                newest.insert(item.manga_id, item);
            }
        }
    }

    newest
        .into_values()
        .filter(|item| {
            let counter = match stored.get(&item.manga_id) {
                None => &mut summary.added,
                Some(existing) if existing.deleted_at != 0 => &mut summary.restored,
                Some(existing) if item.updated_at > existing.updated_at => &mut summary.updated,
                Some(_) => {
                    summary.unchanged += 1;
                    return false;
                }
            };
            *counter += 1;
            true
        })
        .collect()
}

/// Returns the rows to write, and the server's ID for each usable category ID
/// in the backup.
fn merge_categories(
    user_id: i64,
    stored: &[Category],
    backup: Vec<Category>,
    summary: &mut SectionSummary,
) -> Result<(Vec<Category>, HashMap<i64, i64>), ApplicationError> {
    let stored_by_id: HashMap<i64, &Category> = stored.iter().map(|item| (item.id, item)).collect();
    let mut next_id = stored
        .iter()
        .chain(&backup)
        .map(|item| item.id)
        .max()
        .unwrap_or(0)
        + CATEGORY_ID_GAP;

    // A backup without categories can still point to the server's own.
    let mut ids: HashMap<i64, i64> = stored
        .iter()
        .filter(|item| item.deleted_at == 0)
        .map(|item| (item.id, item.id))
        .collect();
    let mut seen = HashSet::new();
    let mut settled = HashSet::new();
    let mut changes = Vec::new();

    for category in backup {
        let backup_id = category.id;
        if !seen.insert(backup_id) {
            continue;
        }
        let mut category = CategoryDto::from(category).to_category(user_id);

        // The creation time tells a renamed category from a different one
        // that happens to have the same ID.
        let same_id = stored_by_id.get(&backup_id).copied();
        let existing = same_id
            .filter(|item| item.title == category.title || item.created_at == category.created_at)
            .or_else(|| {
                stored
                    .iter()
                    .filter(|item| item.title == category.title)
                    .min_by_key(|item| (item.deleted_at != 0, item.id))
            });

        match existing {
            Some(item) => category.id = item.id,
            None if same_id.is_some() => {
                category.id = next_id;
                next_id += 1;
            }
            None => {}
        }
        // The app reads category IDs as 32-bit numbers.
        if i32::try_from(category.id).is_err() {
            return Err(DomainError::InvalidBackup(
                "The backup has a category that can't be numbered".to_string(),
            )
            .into());
        }
        ids.insert(backup_id, category.id);

        // Two categories in the backup can match the same one here.
        if !settled.insert(category.id) {
            continue;
        }
        match existing {
            None => summary.added += 1,
            Some(item) if item.deleted_at != 0 => summary.restored += 1,
            Some(_) => {
                summary.unchanged += 1;
                continue;
            }
        }
        changes.push(category);
    }

    Ok((changes, ids))
}

fn merge_favourites(
    stored: &[Favourite],
    backup: Vec<Favourite>,
    category_ids: &HashMap<i64, i64>,
    summary: &mut ImportSummary,
) -> Vec<Favourite> {
    let deleted: HashMap<(i64, i64), bool> = stored
        .iter()
        .map(|item| ((item.category_id, item.manga_id), item.deleted_at != 0))
        .collect();
    let mut seen = HashSet::new();

    backup
        .into_iter()
        .filter_map(|mut item| {
            let Some(category_id) = category_ids.get(&item.category_id) else {
                summary.favourites_without_category += 1;
                return None;
            };
            item.category_id = *category_id;

            let key = (item.category_id, item.manga_id);
            if !seen.insert(key) {
                return None;
            }
            match deleted.get(&key) {
                None => summary.favourites.added += 1,
                Some(true) => summary.favourites.restored += 1,
                Some(false) => {
                    summary.favourites.unchanged += 1;
                    return None;
                }
            }
            Some(item)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const USER: i64 = 1;

    fn history(manga_id: i64, updated_at: i64, deleted_at: i64) -> History {
        History {
            manga_id,
            created_at: 1,
            updated_at,
            chapter_id: 1,
            page: 0,
            scroll: 0.0,
            percent: 0.5,
            chapters: 1,
            deleted_at,
            user_id: USER,
        }
    }

    fn category(id: i64, title: &str, created_at: i64, deleted_at: i64) -> Category {
        Category {
            id,
            created_at,
            sort_key: 0,
            title: title.to_string(),
            order: "NEWEST".to_string(),
            user_id: USER,
            track: true,
            show_in_lib: true,
            deleted_at,
        }
    }

    fn favourite(category_id: i64, manga_id: i64, deleted_at: i64) -> Favourite {
        Favourite {
            manga_id,
            category_id,
            user_id: USER,
            sort_key: 0,
            created_at: 1,
            deleted_at,
            pinned: false,
        }
    }

    fn run(
        stored: Stored,
        history: Vec<History>,
        categories: Vec<Category>,
        favourites: Vec<Favourite>,
    ) -> (ImportChanges, ImportSummary) {
        merge(
            USER,
            &stored,
            BackupData {
                created_at: None,
                history,
                categories,
                favourites,
                manga: vec![],
                manga_tags: vec![],
                skipped_sections: vec![],
            },
        )
        .unwrap()
    }

    fn counts(added: usize, updated: usize, restored: usize, unchanged: usize) -> SectionSummary {
        SectionSummary {
            added,
            updated,
            restored,
            unchanged,
        }
    }

    #[test]
    fn newer_history_wins_and_deleted_history_returns() {
        let stored = Stored {
            history: vec![history(1, 10, 0), history(2, 10, 0), history(3, 10, 99)],
            categories: vec![],
            favourites: vec![],
        };
        let (changes, summary) = run(
            stored,
            vec![
                history(1, 9, 0),
                history(2, 11, 0),
                history(3, 5, 0),
                // Repeated in the file: the newest counts.
                history(4, 1, 0),
                history(4, 2, 0),
            ],
            vec![],
            vec![],
        );

        assert_eq!(summary.history, counts(1, 1, 1, 1));
        let ids: Vec<_> = changes
            .history
            .iter()
            .map(|h| (h.manga_id, h.updated_at))
            .collect();
        assert_eq!(ids, [(2, 11), (3, 5), (4, 2)]);
    }

    #[test]
    fn matches_categories_and_moves_their_favourites() {
        let stored = Stored {
            history: vec![],
            categories: vec![
                category(1, "Reading", 100, 0),
                category(2, "Renamed since", 200, 0),
                category(3, "Other", 300, 0),
                category(4, "Deleted", 400, 99),
                category(5, "By title", 500, 0),
            ],
            favourites: vec![favourite(1, 1, 0), favourite(1, 2, 99)],
        };
        let (changes, summary) = run(
            stored,
            vec![],
            vec![
                category(1, "Reading", 1, 0),    // same ID and title
                category(2, "Old name", 200, 0), // same ID and creation time
                category(3, "Clash", 9, 0),      // same ID, different category
                category(4, "Deleted", 400, 0),  // comes back
                category(9, "By title", 9, 0),   // other ID, same title
                category(10, "New", 9, 0),
            ],
            vec![
                favourite(1, 1, 0),
                favourite(1, 2, 0),
                favourite(3, 7, 0),
                favourite(9, 7, 0),
                favourite(10, 7, 0),
                favourite(77, 7, 0),
            ],
        );

        assert_eq!(summary.categories, counts(2, 0, 1, 3));
        let categories: Vec<_> = changes
            .categories
            .iter()
            .map(|c| (c.id, c.title.as_str()))
            .collect();
        assert_eq!(categories, [(1010, "Clash"), (4, "Deleted"), (10, "New")]);

        assert_eq!(summary.favourites, counts(3, 0, 1, 1));
        assert_eq!(summary.favourites_without_category, 1);
        let favourites: Vec<_> = changes
            .favourites
            .iter()
            .map(|f| (f.category_id, f.manga_id))
            .collect();
        assert_eq!(favourites, [(1, 2), (1010, 7), (5, 7), (10, 7)]);
    }

    #[test]
    fn uses_server_categories_when_the_backup_has_none() {
        let stored = Stored {
            history: vec![],
            categories: vec![category(1, "Live", 1, 0), category(2, "Deleted", 1, 99)],
            favourites: vec![],
        };
        let (changes, summary) = run(
            stored,
            vec![],
            vec![],
            vec![favourite(1, 1, 0), favourite(2, 1, 0)],
        );

        assert_eq!(changes.favourites.len(), 1);
        assert_eq!(summary.favourites_without_category, 1);
    }
}
