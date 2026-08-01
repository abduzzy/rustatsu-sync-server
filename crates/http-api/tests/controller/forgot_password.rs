use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use serde_json::json;

use crate::common::{TestState, reset_token_expires_at, reset_token_hash};

#[tokio::test]
async fn can_set_password_reset_token() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    let payload = json!({
        "email": user.email
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert!(
        reset_token_hash(&test_state.app_state.pool, user.id)
            .await
            .is_some()
    );
    assert!(
        reset_token_expires_at(&test_state.app_state.pool, user.id)
            .await
            .is_some()
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_do_nothing_when_request_again() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    let payload = json!({
        "email": user.email
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let first_token_hash = reset_token_hash(&test_state.app_state.pool, user.id).await;
    let first_token_expires_at = reset_token_expires_at(&test_state.app_state.pool, user.id).await;
    assert!(first_token_hash.is_some());
    assert!(first_token_expires_at.is_some());

    // --------------------------------------------------------------- request again
    let payload = json!({
        "email": user.email
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        first_token_hash
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        first_token_expires_at
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_user_is_missing() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    let payload = json!({
        "email": "test-random-email@email.com"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_bad_request_when_body_is_missing() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );
    assert_eq!(
        reset_token_expires_at(&test_state.app_state.pool, user.id).await,
        None
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_bad_request_when_body_invalid() {
    let test_state = TestState::new(false).await;

    // ------------------------------- NOT EMAIL
    let payload = json!({
        "email": "test-random-email"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // ------------------------------- email too long
    let payload = json!({
        "email": "this-email-length-should-be-over-100-characters-to-trigger-validation-error-and-this-should-be-very-long-enough@localhost"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/forgot-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
