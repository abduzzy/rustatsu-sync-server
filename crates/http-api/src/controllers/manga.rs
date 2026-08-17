use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use rustatsu_core::application::manga::model::ListMangaQuery;
use serde_aux::field_attributes::deserialize_number_from_string;
use validator::Validate;

use crate::{
    dto::response::{MangaResponse, list_manga_resource_to_list_manga_response},
    error::Error,
    state::SharedAppState,
    webui,
};

#[tracing::instrument(name = "request::list_manga", skip_all, fields(limit = %pagination.limit, offset = %pagination.offset))]
pub async fn index(
    State(app_state): State<SharedAppState>,
    Query(pagination): Query<Pagination>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    if webui::accepts_html(&headers) {
        return Ok(webui::spa_response());
    }

    pagination.validate().map_err(Error::Validation)?;

    let list_manga_resource = app_state
        .manga_query_service
        .list(ListMangaQuery {
            limit: pagination.limit,
            offset: pagination.offset,
        })
        .await?;
    let list_manga_response = list_manga_resource_to_list_manga_response(list_manga_resource);

    Ok(Json(list_manga_response).into_response())
}

#[tracing::instrument(name = "request::get_manga_by_id", skip_all, fields(manga_id = %path.id))]
pub async fn show(
    State(app_state): State<SharedAppState>,
    Path(path): Path<UrlPath>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    // A browser navigating directly to /manga/{id} expects the SPA shell;
    // API clients (Accept: application/json) keep the JSON response.
    if webui::accepts_html(&headers) {
        return Ok(webui::spa_response());
    }

    let manga: MangaResponse = app_state
        .manga_query_service
        .get_by_id(path.id)
        .await?
        .ok_or(Error::ResourceNotFound(format!("manga {}", path.id)))?
        .into();

    Ok(Json(manga).into_response())
}

/// `offset`/`limit` are required and clamped to `>= 0` (limit capped at 100),
/// mirroring the legacy `/manga` endpoint that rejects missing or invalid
/// values.
#[derive(serde::Deserialize, serde::Serialize, Debug, Validate)]
pub struct Pagination {
    #[serde(deserialize_with = "deserialize_number_from_string")]
    #[validate(range(min = 0))]
    offset: i64,

    #[serde(deserialize_with = "deserialize_number_from_string")]
    #[validate(range(min = 0, max = 100))]
    limit: i64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct UrlPath {
    id: i64,
}
