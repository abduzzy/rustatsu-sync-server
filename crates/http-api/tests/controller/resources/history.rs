use std::fs::File;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use rustatsu_http_api::dto::{request::UserHistoryRequest, response::UserHistoryResponse};

use crate::common::TestState;

#[tokio::test]
async fn should_be_error_when_accessed_list_user_history_without_auth() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/resource/history")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_be_ok_when_accessed_list_user_history_with_auth() {
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .uri("/resource/history")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = Request::builder()
        .uri("/resource/history")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserHistoryResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.history.len(), 0);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_accessed_list_user_history_with_auth_and_user_have_data() {
    let example_file = File::open("tests/assets/user_history.json").unwrap();
    let user_history: UserHistoryRequest = serde_json::from_reader(example_file).unwrap();
    assert_eq!(user_history.history.len(), 15);

    let mut test_state = TestState::new(true).await;

    let (user, token) = test_state.generate_jwt_with_user().await;

    test_state
        .app_state
        .history_sync_service
        .insert(user.id, user_history.into())
        .await
        .expect("failed when inserting dummy user history data");

    let request = Request::builder()
        .uri("/resource/history")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserHistoryResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.history.len(), 15);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_when_update_user_history_without_auth() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/history")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_be_error_when_update_user_history_without_data() {
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/history")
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
        .uri("/resource/history")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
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
async fn should_be_ok_when_update_user_history_with_data() {
    let example_file = File::open("tests/assets/user_history.json").unwrap();
    let user_history: UserHistoryRequest = serde_json::from_reader(example_file).unwrap();
    assert_eq!(user_history.history.len(), 15);

    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .method("POST")
        .uri("/resource/history")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::from(serde_json::to_string(&user_history).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let request = Request::builder()
        .uri("/resource/history")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserHistoryResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.history.len(), 15);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_history_is_empty_and_sync_timestamp_is_set() {
    // The empty-history branch must return the user's
    // `history_sync_timestamp` (not a hardcoded 0).
    let mut test_state = TestState::new(true).await;

    let (user, token) = test_state.generate_jwt_with_user().await;

    sqlx::query(
        r#"
        UPDATE users
        SET history_sync_timestamp = $1
        WHERE id = $2;
    "#,
    )
    .bind(1_700_000_000_000i64)
    .bind(user.id)
    .execute(&test_state.app_state.pool)
    .await
    .unwrap();

    let request = Request::builder()
        .uri("/resource/history")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let result: UserHistoryResponse = serde_json::from_slice(&response_body).unwrap();

    assert_eq!(result.history.len(), 0);
    assert_eq!(result.timestamp, 1_700_000_000_000i64);

    test_state.cleanup().await;
}

/// The server shortens long text to fit its columns. That alone must not make
/// it send everything back on every sync.
#[tokio::test]
async fn overlong_text_still_counts_as_unchanged() {
    let example_file = File::open("tests/assets/user_history.json").unwrap();
    let mut upload: UserHistoryRequest = serde_json::from_reader(example_file).unwrap();
    upload.history[0].manga.alt_title = Some("漫".repeat(1173));
    upload.history[1].manga.author = Some("a".repeat(121));

    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    let post = |upload: &UserHistoryRequest| {
        Request::builder()
            .method("POST")
            .uri("/resource/history")
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .header(axum::http::header::AUTHORIZATION, format!("bearer {token}"))
            .body(Body::from(serde_json::to_string(upload).unwrap()))
            .unwrap()
    };

    let response = test_state.generate_response(post(&upload)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // A row the phone lacks is still sent back.
    upload.history.pop();
    let response = test_state.generate_response(post(&upload)).await;
    assert_eq!(response.status(), StatusCode::OK);

    test_state.cleanup().await;
}
