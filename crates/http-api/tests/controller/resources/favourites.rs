use std::fs::File;

use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use http_body_util::BodyExt;
use rustatsu_http_api::dto::{request::UserFavouriteRequest, response::UserFavouriteResponse};
use serde_json::json;

use crate::common::TestState;

#[tokio::test]
async fn should_be_error_when_accessed_list_user_favourites_without_auth() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/resource/favourites")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_be_ok_when_accessed_list_user_favourites_with_auth() {
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .uri("/resource/favourites")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserFavouriteResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.favourites.len(), 0);
    assert_eq!(result.categories.len(), 0);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_accessed_list_user_favourites_with_auth_and_user_have_data() {
    let example_file = File::open("tests/assets/user_favourites.json").unwrap();
    let user_favourite: UserFavouriteRequest = serde_json::from_reader(example_file).unwrap();
    assert_eq!(user_favourite.favourites.len(), 24);
    assert_eq!(user_favourite.categories.len(), 2);

    let mut test_state = TestState::new(true).await;

    let (user, token) = test_state.generate_jwt_with_user().await;

    test_state
        .app_state
        .favourite_sync_service
        .insert(user.id, user_favourite.into())
        .await
        .expect("failed to insert dummy user favourite data");

    let request = Request::builder()
        .uri("/resource/favourites")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserFavouriteResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.favourites.len(), 24);
    assert_eq!(result.categories.len(), 2);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_when_update_user_favourites_without_auth() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_be_error_when_update_user_favourites_without_data() {
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_update_user_favourites_with_data() {
    let example_file = File::open("tests/assets/user_favourites.json").unwrap();
    let user_favourite: UserFavouriteRequest = serde_json::from_reader(example_file).unwrap();
    assert_eq!(user_favourite.favourites.len(), 24);
    assert_eq!(user_favourite.categories.len(), 2);

    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::from(serde_json::to_string(&user_favourite).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserFavouriteResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.favourites.len(), user_favourite.favourites.len());
    assert_eq!(result.categories.len(), user_favourite.categories.len());

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_when_update_user_favourites_body_is_too_large() {
    // The 200 MB `DefaultBodyLimit` on the write route must reject oversized
    // payloads with 413 before any deserialization.
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let oversized_body = vec![b'x'; 200 * 1024 * 1024 + 1];
    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .header(
            http::header::CONTENT_LENGTH,
            oversized_body.len().to_string(),
        )
        .body(Body::from(oversized_body))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_and_rollback_when_update_user_favourites_with_invalid_foreign_key() {
    // A failing sync (FK violation on favourites) must roll back every row
    // written earlier in the same transaction (the manga must not survive).
    let mut test_state = TestState::new(true).await;

    let (user, token) = test_state.generate_jwt_with_user().await;

    let manga_id = 9_999_999_999i64;
    let payload = json!({
        "categories": [],
        "favourites": [
            {
                "manga_id": manga_id,
                "manga": {
                    "manga_id": manga_id,
                    "title": "rollback-manga",
                    "alt_title": null,
                    "url": "https://google.com",
                    "public_url": "https://google.com/public-url",
                    "rating": 5.0,
                    "nsfw": false,
                    "content_rating": null,
                    "cover_url": "https://google.com/cover-url",
                    "large_cover_url": null,
                    "state": null,
                    "author": null,
                    "source": "source",
                    "tags": []
                },
                "category_id": 999,
                "sort_key": 0,
                "created_at": 0,
                "deleted_at": 0,
                "pinned": false
            }
        ],
        "timestamp": 123456
    });
    let request = Request::builder()
        .method("POST")
        .uri("/resource/favourites")
        .header(http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let manga_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mangas WHERE id = $1;")
        .bind(manga_id)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(
        manga_count, 0,
        "no partial manga rows may survive a failed sync"
    );

    let favourites_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM favourites WHERE user_id = $1;")
            .bind(user.id)
            .fetch_one(&test_state.app_state.pool)
            .await
            .unwrap();
    assert_eq!(favourites_count, 0);

    let timestamp: Option<i64> =
        sqlx::query_scalar("SELECT favourites_sync_timestamp FROM users WHERE id = $1;")
            .bind(user.id)
            .fetch_one(&test_state.app_state.pool)
            .await
            .unwrap();
    assert_eq!(
        timestamp, None,
        "sync timestamp must not be updated on failure"
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_shorten_overlong_text_instead_of_failing_the_sync() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;

    // Multi-byte text: database columns count characters, not bytes.
    let long = "漫".repeat(2_000);
    let payload = serde_json::json!({
        "categories": [{
            "category_id": 1, "created_at": 1, "sort_key": 0, "track": true,
            "show_in_lib": true, "deleted_at": 0, "title": long, "order": long
        }],
        "favourites": [{
            "manga_id": 1, "category_id": 1, "sort_key": 0, "created_at": 1,
            "deleted_at": 0, "pinned": false,
            "manga": {
                "manga_id": 1, "title": long, "alt_title": long, "url": long,
                "public_url": long, "rating": 1.0, "nsfw": false,
                "content_rating": long, "cover_url": long, "large_cover_url": long,
                "state": long, "author": long, "source": long,
                "tags": [{"tag_id": 1, "title": long, "key": long, "source": long, "pinned": false}]
            }
        }],
        "timestamp": 1
    });

    let (status, body) = test_state
        .post_json("/resource/favourites", Some(&token), &payload)
        .await;
    // Shortening alone isn't a difference the phone needs to hear about.
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let request = Request::builder()
        .uri("/resource/favourites")
        .header(axum::http::header::AUTHORIZATION, format!("bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let length = |value: &serde_json::Value| value.as_str().unwrap().chars().count();
    assert_eq!(length(&body["categories"][0]["title"]), 255);
    assert_eq!(
        length(&body["favourites"][0]["manga"]["tags"][0]["key"]),
        120
    );

    test_state.cleanup().await;
}
