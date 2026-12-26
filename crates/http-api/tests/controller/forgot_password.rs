use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use serde_json::json;

use rustatsu_core::config::Config;
use rustatsu_http_api::finish_background_tasks;
use std::time::Duration;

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

#[tokio::test]
async fn should_allow_retry_when_mail_cannot_be_sent() {
    // Reserve a free port, then close it so that connecting fails.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut test_state = TestState::new_with_config(true, smtp_config(port)).await;
    let (user, _) = test_state.generate_jwt_with_user().await;

    // Same answer as for an unknown email.
    let (status, _) = test_state
        .post_json("/forgot-password", None, &json!({"email": user.email}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let mut cleared = false;
    for _ in 0..100 {
        cleared = reset_token_hash(&test_state.app_state.pool, user.id)
            .await
            .is_none();
        if cleared {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(cleared, "an undelivered token must not block a retry");

    test_state.cleanup().await;
}

#[tokio::test]
async fn shutdown_should_wait_for_mail_being_sent() {
    // A mail server that accepts the connection but answers only when told to.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut test_state = TestState::new_with_config(true, smtp_config(port)).await;
    let (user, _) = test_state.generate_jwt_with_user().await;
    let tasks = test_state.app_state.background_tasks.clone();

    let (status, _) = test_state
        .post_json("/forgot-password", None, &json!({"email": user.email}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (connection, _) = listener.accept().await.unwrap();

    // Still sending: a mail server that hangs must not block shutdown forever.
    assert!(!finish_background_tasks(&tasks, Duration::from_millis(100)).await);
    assert!(
        reset_token_hash(&test_state.app_state.pool, user.id)
            .await
            .is_some()
    );

    // The mail server hangs up, so sending fails and the token is cleared
    // before shutdown continues.
    drop(connection);
    drop(listener);
    assert!(finish_background_tasks(&tasks, Duration::from_secs(8)).await);
    assert_eq!(
        reset_token_hash(&test_state.app_state.pool, user.id).await,
        None
    );

    test_state.cleanup().await;
}

fn smtp_config(port: u16) -> Config {
    let mut config = TestState::create_config();
    config.mailer.provider = "smtp".to_string();
    config.mailer.host = "127.0.0.1".to_string();
    config.mailer.port = port;
    config.mailer.from = "noreply@example.com".to_string();
    config.mailer.use_tls = false;
    config
}
