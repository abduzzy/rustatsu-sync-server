use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{Cursor, Read, Write},
};

use anyhow::Context;
use serde::{Serialize, de::DeserializeOwned};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::json::{
    CategoryRow, FavouriteRow, HistoryRow, IndexRow, MangaRow, TagRow, replace_special_numbers,
};
use crate::domain::{
    backup::{model::BackupData, port::BackupFile},
    category::model::Category,
    error::DomainError,
    favourite::model::Favourite,
    history::model::History,
    manga::model::Manga,
    manga_tag::model::MangaTag,
    tag::model::Tag,
};

const MAX_UNZIPPED_BYTES: u64 = 200 * 1024 * 1024;

const INDEX: &str = "index";
const HISTORY: &str = "history";
const CATEGORIES: &str = "categories";
const FAVOURITES: &str = "favourites";
const UNSUPPORTED: [&str; 7] = [
    "settings",
    "reader_grid",
    "bookmarks",
    "sources",
    "scrobbling",
    "statistics",
    "saved_filters",
];

// Written to `index`. The app only reads the date.
const APP_ID: &str = "io.github.kotatsuredo.kotatsu";
const APP_VERSION: i64 = 1093;

const RATING_UNKNOWN: f32 = -1.0;
const PROGRESS_UNKNOWN: f32 = -1.0;
const DEFAULT_ORDER: &str = "NEWEST";

/// The app's `.bk.zip` format.
pub struct ZipBackupFile {
    max_unzipped_bytes: u64,
}

impl Default for ZipBackupFile {
    fn default() -> Self {
        Self {
            max_unzipped_bytes: MAX_UNZIPPED_BYTES,
        }
    }
}

fn invalid(message: impl Into<String>) -> DomainError {
    DomainError::InvalidBackup(message.into())
}

impl BackupFile for ZipBackupFile {
    fn encode(&self, data: BackupData) -> Result<Vec<u8>, DomainError> {
        let mut tags: HashMap<i64, Vec<TagRow>> = HashMap::new();
        for MangaTag { manga_id, tag } in data.manga_tags {
            tags.entry(manga_id).or_default().push(TagRow {
                id: tag.id,
                title: tag.title,
                key: tag.key,
                source: tag.source,
                pinned: Some(tag.pinned),
            });
        }
        let manga: HashMap<i64, MangaRow> = data
            .manga
            .into_iter()
            .map(|manga| {
                let tags = tags.remove(&manga.id).unwrap_or_default();
                (manga.id, manga_to_row(manga, tags))
            })
            .collect();

        let index = [IndexRow {
            app_id: Some(APP_ID.to_string()),
            app_version: Some(APP_VERSION),
            created_at: data.created_at,
        }];
        let history: Vec<_> = data
            .history
            .iter()
            .filter_map(|item| {
                Some(HistoryRow {
                    manga_id: item.manga_id,
                    created_at: item.created_at,
                    updated_at: item.updated_at,
                    chapter_id: item.chapter_id,
                    page: item.page.into(),
                    scroll: Some(item.scroll),
                    percent: Some(item.percent),
                    chapters: Some(item.chapters),
                    manga: manga.get(&item.manga_id)?,
                })
            })
            .collect();
        let categories = data
            .categories
            .into_iter()
            .map(|category| {
                Ok(CategoryRow {
                    category_id: i32::try_from(category.id)
                        .context("category id doesn't fit the backup format")?,
                    created_at: category.created_at,
                    sort_key: category.sort_key,
                    title: category.title,
                    order: Some(category.order),
                    track: Some(category.track),
                    show_in_lib: Some(category.show_in_lib),
                })
            })
            .collect::<Result<Vec<_>, anyhow::Error>>()?;
        let favourites: Vec<_> = data
            .favourites
            .iter()
            .filter_map(|item| {
                Some(FavouriteRow {
                    manga_id: item.manga_id,
                    category_id: item.category_id,
                    sort_key: Some(item.sort_key),
                    pinned: Some(item.pinned),
                    created_at: item.created_at,
                    manga: manga.get(&item.manga_id)?,
                })
            })
            .collect();

        // The app restores entries in file order: categories must come
        // before the favourites in them.
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        write_entry(&mut zip, INDEX, &index)?;
        write_entry(&mut zip, HISTORY, &history)?;
        write_entry(&mut zip, CATEGORIES, &categories)?;
        write_entry(&mut zip, FAVOURITES, &favourites)?;

        Ok(zip
            .finish()
            .context("failed to finish the backup")?
            .into_inner())
    }

    fn decode(&self, user_id: i64, file: &[u8]) -> Result<BackupData, DomainError> {
        let not_a_backup = || invalid("This file isn't a Kotatsu backup");
        let mut archive = ZipArchive::new(Cursor::new(file)).map_err(|_| not_a_backup())?;

        let mut sections: HashMap<&'static str, String> = HashMap::new();
        let mut skipped_sections = Vec::new();
        let mut remaining = self.max_unzipped_bytes;
        for position in 0..archive.len() {
            let entry = archive
                .by_index(position)
                .map_err(|_| invalid("The backup is damaged"))?;
            // The app ignores case too.
            let name = entry
                .name()
                .map_err(|_| invalid("The backup is damaged"))?
                .to_lowercase();

            if let Some(name) = UNSUPPORTED.iter().find(|section| **section == name) {
                // An empty section is "[]".
                if entry.size() > 2 {
                    skipped_sections.push(name.to_string());
                }
                continue;
            }
            let Some(name) = [INDEX, HISTORY, CATEGORIES, FAVOURITES]
                .into_iter()
                .find(|section| *section == name)
            else {
                continue;
            };

            // Count what is really read: the sizes in the file can lie.
            let mut content = Vec::new();
            let read = entry
                .take(remaining + 1)
                .read_to_end(&mut content)
                .map_err(|_| invalid(format!("The \"{name}\" part of the backup is damaged")))?
                as u64;
            remaining = remaining
                .checked_sub(read)
                .ok_or_else(|| invalid("The backup is too large when unzipped"))?;
            let content = String::from_utf8(content)
                .map_err(|_| invalid(format!("The \"{name}\" part of the backup is damaged")))?;

            if sections.insert(name, content).is_some() {
                return Err(invalid(format!("The backup has two \"{name}\" parts")));
            }
        }

        // The date is only shown, so a bad index doesn't matter.
        let created_at = sections
            .remove(INDEX)
            .and_then(|json| parse::<IndexRow>(INDEX, &json).ok())
            .and_then(|rows| rows.into_iter().next())
            .and_then(|index| index.created_at);
        if sections.is_empty() {
            return Err(not_a_backup());
        }

        let mut library = Library::default();
        let mut history = Vec::new();
        for row in read_section::<HistoryRow<MangaRow>>(&mut sections, HISTORY)? {
            library.add(HISTORY, row.manga_id, row.manga)?;
            history.push(History {
                manga_id: row.manga_id,
                created_at: row.created_at,
                updated_at: row.updated_at,
                chapter_id: row.chapter_id,
                page: i16::try_from(row.page.max(0)).unwrap_or(i16::MAX),
                scroll: row.scroll.unwrap_or(0.0),
                percent: row.percent.unwrap_or(PROGRESS_UNKNOWN),
                chapters: row.chapters.unwrap_or(0),
                deleted_at: 0,
                user_id,
            });
        }
        let categories = read_section::<CategoryRow>(&mut sections, CATEGORIES)?
            .into_iter()
            .map(|row| Category {
                id: row.category_id.into(),
                created_at: row.created_at,
                sort_key: row.sort_key,
                title: row.title,
                order: row.order.unwrap_or_else(|| DEFAULT_ORDER.to_string()),
                user_id,
                track: row.track.unwrap_or(true),
                show_in_lib: row.show_in_lib.unwrap_or(true),
                deleted_at: 0,
            })
            .collect();
        let mut favourites = Vec::new();
        for row in read_section::<FavouriteRow<MangaRow>>(&mut sections, FAVOURITES)? {
            library.add(FAVOURITES, row.manga_id, row.manga)?;
            favourites.push(Favourite {
                manga_id: row.manga_id,
                category_id: row.category_id,
                user_id,
                sort_key: row.sort_key.unwrap_or(0),
                created_at: row.created_at,
                deleted_at: 0,
                pinned: row.pinned.unwrap_or(false),
            });
        }

        Ok(BackupData {
            created_at,
            history,
            categories,
            favourites,
            manga: library.manga.into_values().collect(),
            manga_tags: library.manga_tags,
            skipped_sections,
        })
    }
}

/// Manga are repeated in every row of a backup; keep each one once.
#[derive(Default)]
struct Library {
    manga: BTreeMap<i64, Manga>,
    manga_tags: Vec<MangaTag>,
}

impl Library {
    fn add(&mut self, section: &str, manga_id: i64, row: MangaRow) -> Result<(), DomainError> {
        if row.id != manga_id {
            return Err(invalid(format!(
                "The \"{section}\" part of the backup has mismatched manga"
            )));
        }
        if self.manga.contains_key(&row.id) {
            return Ok(());
        }

        let mut seen = HashSet::new();
        for tag in row.tags.unwrap_or_default() {
            if seen.insert(tag.id) {
                self.manga_tags.push(MangaTag {
                    manga_id,
                    tag: Tag {
                        id: tag.id,
                        title: tag.title,
                        key: tag.key,
                        source: tag.source,
                        pinned: tag.pinned.unwrap_or(false),
                    },
                });
            }
        }
        self.manga.insert(
            row.id,
            Manga {
                id: row.id,
                title: row.title,
                alt_title: row.alt_title,
                url: row.url,
                public_url: row.public_url,
                rating: row.rating.unwrap_or(RATING_UNKNOWN),
                content_rating: row.content_rating,
                nsfw: row.nsfw.unwrap_or(false),
                cover_url: row.cover_url,
                large_cover_url: row.large_cover_url,
                state: row.state,
                author: row.author,
                source: row.source,
            },
        );

        Ok(())
    }
}

fn manga_to_row(manga: Manga, tags: Vec<TagRow>) -> MangaRow {
    MangaRow {
        id: manga.id,
        title: manga.title,
        alt_title: manga.alt_title,
        url: manga.url,
        public_url: manga.public_url,
        rating: Some(manga.rating),
        nsfw: Some(manga.nsfw),
        content_rating: manga.content_rating,
        cover_url: manga.cover_url,
        large_cover_url: manga.large_cover_url,
        state: manga.state,
        author: manga.author,
        source: manga.source,
        tags: Some(tags),
    }
}

fn write_entry<T: Serialize>(
    zip: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    rows: &[T],
) -> Result<(), anyhow::Error> {
    zip.start_file(name, SimpleFileOptions::default())
        .and_then(|()| Ok(zip.write_all(&serde_json::to_vec(rows).map_err(std::io::Error::from)?)?))
        .with_context(|| format!("failed to write {name}"))
}

/// A missing section is empty.
fn read_section<T: DeserializeOwned>(
    sections: &mut HashMap<&'static str, String>,
    name: &'static str,
) -> Result<Vec<T>, DomainError> {
    match sections.remove(name) {
        Some(json) => parse(name, &json),
        None => Ok(Vec::new()),
    }
}

fn parse<T: DeserializeOwned>(name: &str, json: &str) -> Result<Vec<T>, DomainError> {
    serde_json::from_str(&replace_special_numbers(json)).map_err(|error| {
        tracing::warn!("invalid backup section {name}: {error}");
        invalid(format!("The \"{name}\" part of the backup can't be read"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip(entries: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in entries {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn message(file: &[u8]) -> String {
        match ZipBackupFile::default().decode(1, file) {
            Err(DomainError::InvalidBackup(message)) => message,
            Err(error) => panic!("unexpected error: {error}"),
            Ok(_) => panic!("expected an error"),
        }
    }

    const HISTORY_ROW: &str = r#"[{
        "manga_id": 9007199254740993, "created_at": 1, "updated_at": 2, "chapter_id": -5,
        "page": 70000, "scroll": NaN, "future_field": 1,
        "manga": {"id": 9007199254740993, "title": "NaN", "url": "u", "public_url": "p",
                  "cover_url": "c", "source": "s"}
    }]"#;

    #[test]
    fn fills_in_missing_and_special_values() {
        let data = ZipBackupFile::default()
            .decode(
                1,
                &zip(&[
                    ("History", HISTORY_ROW),
                    ("settings", "[{}]"),
                    ("bookmarks", "[]"),
                ]),
            )
            .unwrap();

        let history = &data.history[0];
        assert_eq!(history.manga_id, 9007199254740993);
        assert_eq!(history.page, i16::MAX);
        assert_eq!((history.scroll, history.percent), (0.0, -1.0));
        assert_eq!(data.manga[0].title, "NaN");
        assert_eq!(data.manga[0].rating, -1.0);
        assert_eq!(data.created_at, None);
        assert_eq!(data.skipped_sections, ["settings"]);
    }

    #[test]
    fn keeps_everything_when_written_and_read_again() {
        let file = ZipBackupFile::default();
        let mut data = file.decode(1, &zip(&[("history", HISTORY_ROW)])).unwrap();
        data.created_at = Some(42);
        data.categories.push(Category {
            id: 3,
            created_at: 4,
            sort_key: 5,
            title: "漫画 \"x\"".to_string(),
            order: "RATING".to_string(),
            user_id: 1,
            track: false,
            show_in_lib: false,
            deleted_at: 0,
        });

        let again = file.decode(1, &file.encode(data).unwrap()).unwrap();

        assert_eq!(again.created_at, Some(42));
        assert_eq!(again.history[0].chapter_id, -5);
        assert_eq!(again.manga.len(), 1);
        let category = &again.categories[0];
        assert_eq!((category.id, category.title.as_str()), (3, "漫画 \"x\""));
        assert!(!category.track && !category.show_in_lib);
    }

    #[test]
    fn rejects_files_it_cannot_trust() {
        assert_eq!(message(b"hello"), "This file isn't a Kotatsu backup");
        assert_eq!(
            message(&zip(&[("photo.jpg", "x")])),
            "This file isn't a Kotatsu backup"
        );
        assert_eq!(
            message(&zip(&[("history", "[]"), ("favourites", "[{\"a\":1}]")])),
            "The \"favourites\" part of the backup can't be read"
        );
        assert_eq!(
            message(&zip(&[("history", "[]"), ("HISTORY", "[]")])),
            "The backup has two \"history\" parts"
        );
        assert_eq!(
            message(&zip(&[(
                "history",
                &HISTORY_ROW.replacen("9007199254740993", "1", 1)
            )])),
            "The \"history\" part of the backup has mismatched manga"
        );
    }

    #[test]
    fn limits_the_unzipped_size() {
        let file = ZipBackupFile {
            max_unzipped_bytes: 1_000,
        };
        let padded = |length: usize| zip(&[("history", &format!("[{}]", " ".repeat(length)))]);

        assert!(file.decode(1, &padded(998)).is_ok());
        assert!(file.decode(1, &padded(999)).is_err());
    }
}
