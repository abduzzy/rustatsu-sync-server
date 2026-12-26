use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use rustatsu_core::application::library::model::{FavouriteScope, LibraryFilter};
use serde::Deserialize;

use crate::{
    dto::api_v1::{CategoryList, FavouriteList, HistoryList, Reading, Stats},
    error::Error,
    model::User,
    state::SharedAppState,
};

/// More than the web app asks for, but not enough to be a burden.
const MAX_MONTHS: usize = 120;

fn yes() -> bool {
    true
}

fn first() -> i64 {
    1
}

#[derive(Deserialize)]
pub struct HistoryQuery {
    #[serde(default = "first")]
    page: i64,
    #[serde(default)]
    q: String,
    #[serde(default)]
    tag: String,
    #[serde(default = "yes")]
    nsfw: bool,
}

#[derive(Deserialize)]
pub struct FavouritesQuery {
    #[serde(default = "first")]
    page: i64,
    #[serde(default)]
    q: String,
    category: Option<i64>,
    #[serde(default)]
    unread: bool,
    #[serde(default = "yes")]
    nsfw: bool,
}

#[derive(Deserialize)]
pub struct OverviewQuery {
    #[serde(default = "yes")]
    nsfw: bool,
}

#[derive(Deserialize)]
pub struct StatsQuery {
    #[serde(default = "yes")]
    nsfw: bool,
    /// When each month starts, in Unix epoch milliseconds, separated by commas.
    #[serde(default)]
    months: String,
}

#[tracing::instrument(name = "request::list_library_history", skip_all)]
pub async fn history(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<HistoryList>, Error> {
    let filter = LibraryFilter {
        search: query.q,
        show_nsfw: query.nsfw,
    };
    let page = app_state
        .library_service
        .history(user.id, filter, query.tag, query.page)
        .await?;

    Ok(Json(page.into()))
}

#[tracing::instrument(name = "request::list_library_favourites", skip_all)]
pub async fn favourites(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Query(query): Query<FavouritesQuery>,
) -> Result<Json<FavouriteList>, Error> {
    let filter = LibraryFilter {
        search: query.q,
        show_nsfw: query.nsfw,
    };
    let scope = FavouriteScope {
        category_id: query.category,
        unread: query.unread,
    };
    let page = app_state
        .library_service
        .favourites(user.id, scope, filter, query.page)
        .await?;

    Ok(Json(page.into()))
}

#[tracing::instrument(name = "request::list_library_categories", skip_all)]
pub async fn categories(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Query(query): Query<OverviewQuery>,
) -> Result<Json<CategoryList>, Error> {
    let categories = app_state
        .library_service
        .categories(user.id, query.nsfw)
        .await?;

    Ok(Json(categories.into()))
}

#[tracing::instrument(name = "request::library_manga", skip_all, fields(manga_id = %manga_id))]
pub async fn manga(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Path(manga_id): Path<i64>,
) -> Result<Json<Reading>, Error> {
    let reading = app_state
        .library_service
        .manga_reading(user.id, manga_id)
        .await?;

    Ok(Json(reading.into()))
}

#[tracing::instrument(name = "request::library_stats", skip_all)]
pub async fn stats(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Query(query): Query<StatsQuery>,
) -> Result<Response, Error> {
    let months: Result<Vec<i64>, _> = query
        .months
        .split(',')
        .filter(|start| !start.is_empty())
        .map(str::parse)
        .collect();
    let Some(months) = months.ok().filter(|months| months.len() <= MAX_MONTHS) else {
        let message = format!("`months` must be at most {MAX_MONTHS} numbers");
        return Ok((StatusCode::BAD_REQUEST, message).into_response());
    };

    let stats = app_state
        .library_service
        .stats(user.id, query.nsfw, months)
        .await?;

    Ok(Json(Stats::from(stats)).into_response())
}

#[tracing::instrument(name = "request::remove_history", skip_all, fields(manga_id = %manga_id))]
pub async fn remove_history(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Path(manga_id): Path<i64>,
) -> Result<StatusCode, Error> {
    app_state
        .library_service
        .remove_history(user.id, manga_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[tracing::instrument(name = "request::remove_favourite", skip_all, fields(category_id = %category_id, manga_id = %manga_id))]
pub async fn remove_favourite(
    Extension(user): Extension<Arc<User>>,
    State(app_state): State<SharedAppState>,
    Path((category_id, manga_id)): Path<(i64, i64)>,
) -> Result<StatusCode, Error> {
    app_state
        .library_service
        .remove_favourite(user.id, category_id, manga_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
