use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use async_trait::async_trait;
use chrono::Utc;

use crate::application::{
    category::model::CategoryDto,
    error::ApplicationError,
    library::{
        model::{
            CategoryOverview, FavouriteScope, FavouritesPage, LibraryFilter, LibraryHistory,
            LibraryStats, MangaReading, PAGE_SIZE, Page, Slice,
        },
        port::LibraryService,
    },
};
use crate::domain::{
    category::port::CategoryRepository,
    library::{model::CategoryContent, port::LibraryRepository},
};

pub struct LibraryServiceImpl {
    pub library_repository: Arc<dyn LibraryRepository>,
    pub category_repository: Arc<dyn CategoryRepository>,
}

fn found(removed: bool) -> Result<(), ApplicationError> {
    if removed {
        Ok(())
    } else {
        Err(ApplicationError::ResourceNotFound(
            "This item was already removed".to_string(),
        ))
    }
}

/// A page that no longer exists, for example after removing its last row,
/// becomes the last one that does.
fn locate(page: i64, total: i64) -> (i64, Slice) {
    let last = ((total + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
    let page = page.clamp(1, last);
    let slice = Slice {
        limit: PAGE_SIZE,
        offset: (page - 1) * PAGE_SIZE,
    };
    (page, slice)
}

/// PostgreSQL refuses text with a NUL character.
fn without_nul(text: &str) -> String {
    text.replace('\0', "").trim().to_string()
}

fn cleaned(filter: LibraryFilter) -> LibraryFilter {
    LibraryFilter {
        search: without_nul(&filter.search),
        ..filter
    }
}

#[async_trait]
impl LibraryService for LibraryServiceImpl {
    async fn history(
        &self,
        user_id: i64,
        filter: LibraryFilter,
        tag: String,
        page: i64,
    ) -> Result<Page<LibraryHistory>, ApplicationError> {
        let tag = without_nul(&tag);
        let filter = cleaned(filter);
        let total = self
            .library_repository
            .count_history(user_id, &filter, &tag)
            .await?;
        let (page, slice) = locate(page, total);
        let items = self
            .library_repository
            .list_history(user_id, &filter, &tag, slice)
            .await?;

        Ok(Page { items, page, total })
    }

    async fn favourites(
        &self,
        user_id: i64,
        scope: FavouriteScope,
        filter: LibraryFilter,
        page: i64,
    ) -> Result<FavouritesPage, ApplicationError> {
        let filter = cleaned(filter);
        let count = self
            .library_repository
            .count_favourites(user_id, scope, &filter)
            .await?;
        let (page, slice) = locate(page, count.rows);
        let items = self
            .library_repository
            .list_favourites(user_id, scope, &filter, slice)
            .await?;

        Ok(FavouritesPage {
            favourites: Page {
                items,
                page,
                total: count.rows,
            },
            manga_count: count.manga,
        })
    }

    async fn categories(
        &self,
        user_id: i64,
        show_nsfw: bool,
    ) -> Result<Vec<CategoryOverview>, ApplicationError> {
        let mut contents: HashMap<i64, CategoryContent> = self
            .library_repository
            .category_contents(user_id, show_nsfw)
            .await?
            .into_iter()
            .map(|content| (content.category_id, content))
            .collect();
        // The names of categories with only hidden manga are hidden too.
        let mut hidden = HashSet::new();
        if !show_nsfw {
            hidden = self
                .library_repository
                .category_contents(user_id, true)
                .await?
                .into_iter()
                .map(|content| content.category_id)
                .filter(|id| !contents.contains_key(id))
                .collect();
        }
        let mut categories: Vec<CategoryDto> = self
            .category_repository
            .list_by_user_id(user_id)
            .await?
            .into_iter()
            .filter(|category| category.deleted_at == 0 && !hidden.contains(&category.id))
            .map(Into::into)
            .collect();
        categories.sort_by_key(|category| (category.sort_key, category.id));

        Ok(categories
            .into_iter()
            .map(|category| {
                let (count, covers) = contents
                    .remove(&category.id)
                    .map(|content| (content.count, content.covers))
                    .unwrap_or_default();
                CategoryOverview {
                    category,
                    count,
                    covers,
                }
            })
            .collect())
    }

    async fn stats(
        &self,
        user_id: i64,
        show_nsfw: bool,
        mut month_starts: Vec<i64>,
    ) -> Result<LibraryStats, ApplicationError> {
        month_starts.sort_unstable();
        let everything = LibraryFilter {
            search: String::new(),
            show_nsfw,
        };

        Ok(LibraryStats {
            history: self
                .library_repository
                .history_stats(user_id, show_nsfw, &month_starts)
                .await?,
            favourite_manga: self
                .library_repository
                .count_favourites(user_id, FavouriteScope::default(), &everything)
                .await?
                .manga,
            unread_favourites: self
                .library_repository
                .count_favourites(
                    user_id,
                    FavouriteScope {
                        category_id: None,
                        unread: true,
                    },
                    &everything,
                )
                .await?
                .manga,
            synced_at: self.library_repository.sync_times(user_id).await?,
        })
    }

    async fn manga_reading(
        &self,
        user_id: i64,
        manga_id: i64,
    ) -> Result<MangaReading, ApplicationError> {
        Ok(self
            .library_repository
            .manga_reading(user_id, manga_id)
            .await?)
    }

    async fn remove_history(&self, user_id: i64, manga_id: i64) -> Result<(), ApplicationError> {
        let now = Utc::now().timestamp_millis();
        found(
            self.library_repository
                .remove_history(user_id, manga_id, now)
                .await?,
        )
    }

    async fn remove_favourite(
        &self,
        user_id: i64,
        category_id: i64,
        manga_id: i64,
    ) -> Result<(), ApplicationError> {
        let now = Utc::now().timestamp_millis();
        found(
            self.library_repository
                .remove_favourite(user_id, category_id, manga_id, now)
                .await?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::locate;

    #[test]
    fn pages_stay_within_the_list() {
        let at = |page, total| {
            let (page, slice) = locate(page, total);
            (page, slice.offset)
        };
        assert_eq!(at(1, 0), (1, 0));
        assert_eq!(at(2, 60), (1, 0));
        assert_eq!(at(2, 61), (2, 60));
        assert_eq!(at(i64::MAX, 121), (3, 120));
        assert_eq!(at(i64::MIN, 121), (1, 0));
    }
}
