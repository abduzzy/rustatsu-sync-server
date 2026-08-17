use crate::domain::{
    category::model::Category, favourite::model::Favourite, history::model::History,
    manga::model::Manga, manga_tag::model::MangaTag,
};

/// The library part of a Kotatsu backup. Holds live rows only.
pub struct BackupData {
    /// Unix epoch milliseconds; missing when the file doesn't say.
    pub created_at: Option<i64>,
    pub history: Vec<History>,
    pub categories: Vec<Category>,
    pub favourites: Vec<Favourite>,
    /// Every manga named by `history` and `favourites`, once each.
    pub manga: Vec<Manga>,
    pub manga_tags: Vec<MangaTag>,
    /// Non-empty sections of the file that this server can't store.
    pub skipped_sections: Vec<String>,
}

/// Rows an import has to write. Rows that wouldn't change are left out.
pub struct ImportChanges {
    pub history: Vec<History>,
    pub categories: Vec<Category>,
    pub favourites: Vec<Favourite>,
    pub manga: Vec<Manga>,
    pub manga_tags: Vec<MangaTag>,
}
