use axum::{
    Json,
    extract::{Path, Query, State},
};
use rustatsu_core::application::manga::model::ListMangaQuery;
use serde_aux::field_attributes::deserialize_number_from_string;
use validator::Validate;

use crate::{
    dto::response::{MangaResponse, list_manga_resource_to_list_manga_response},
    error::Error,
    state::SharedAppState,
};

#[tracing::instrument(name = "request::list_manga", skip_all, fields(limit = %pagination.limit, offset = %pagination.offset))]
pub async fn index(
    State(app_state): State<SharedAppState>,
    Query(pagination): Query<Pagination>,
) -> Result<Json<Vec<MangaResponse>>, Error> {
    pagination.validate().map_err(Error::Validation)?;

    let list_manga_resource = app_state
        .manga_query_service
        .list(ListMangaQuery {
            limit: pagination.limit,
            offset: pagination.offset,
        })
        .await?;
    let list_manga_response = list_manga_resource_to_list_manga_response(list_manga_resource);

    Ok(Json(list_manga_response))
}

#[tracing::instrument(name = "request::get_manga_by_id", skip_all, fields(manga_id = %path.id))]
pub async fn show(
    State(app_state): State<SharedAppState>,
    Path(path): Path<UrlPath>,
) -> Result<Json<MangaResponse>, Error> {
    let manga: MangaResponse = app_state
        .manga_query_service
        .get_by_id(path.id)
        .await?
        .ok_or(Error::ResourceNotFound(format!("manga {}", path.id)))?
        .into();

    Ok(Json(manga))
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
