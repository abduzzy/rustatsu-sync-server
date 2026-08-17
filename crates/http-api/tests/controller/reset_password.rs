use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use chrono::{Duration, Utc};
use serde_json::json;

use crate::common::{TestState, reset_token_expires_at, reset_token_hash};

#[tokio::test]
async fn can_reset_user_password() {
    let mut test_state = TestState::new(true).await;

    // create dummy user
    let (user, _) = test_state.generate_jwt_with_user().await;

    // get reset password token first
    let token = test_state
        .app_state
        .password_reset_service
        .request_reset(
            &user.email,
            &test_state.app_state.config.application.get_base_url(),
        )
        .await
        .unwrap()
        .unwrap();

    // makesure user password reset token is exist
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

    let payload = json!({
        "reset_token": token,
        "password": "password"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::OK);

    // makesure user password reset token was null (reset)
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
async fn should_be_error_not_found_when_token_is_expired() {
    let mut test_state = TestState::new(true).await;

    // create dummy user
    let (user, _) = test_state.generate_jwt_with_user().await;

    let expires_at = Utc::now() - Duration::days(10);
    sqlx::query(
        r#"
        UPDATE users
        SET 
            password_reset_token_hash = $1,
            password_reset_token_expires_at = $2
        WHERE id = $3;
    "#,
    )
    .bind("4UONXgznKfufO09SEr7GSVmSxGmfr1-JudkwuRMMsuc")
    .bind(expires_at.timestamp())
    .bind(user.id)
    .execute(&test_state.app_state.pool)
    .await
    .unwrap();

    // makesure user password reset token is exist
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

    let payload = json!({
        "reset_token": "7XAyt90RIfGl0PkYvTwT7qagmD93SSdWedVkz_ytJYk",
        "password": "password"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_not_found_when_token_is_missing() {
    let mut test_state = TestState::new(true).await;

    // create dummy user
    let (user, _) = test_state.generate_jwt_with_user().await;

    // get reset password token first
    let _ = test_state
        .app_state
        .password_reset_service
        .request_reset(
            &user.email,
            &test_state.app_state.config.application.get_base_url(),
        )
        .await
        .unwrap()
        .unwrap();

    // makesure user password reset token is exist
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

    let payload = json!({
        "reset_token": "7XAyt90RIfGl0PkYvTwT7qagmD93SSdWedVkz_ytJYk",
        "password": "password"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_not_found_when_token_hash_matches_but_is_expired() {
    // The index-based lookup must find the user by token hash, and then the
    // expiry check must still reject an expired token.
    let mut test_state = TestState::new(true).await;

    // create dummy user
    let (user, _) = test_state.generate_jwt_with_user().await;

    // get real reset password token
    let token = test_state
        .app_state
        .password_reset_service
        .request_reset(
            &user.email,
            &test_state.app_state.config.application.get_base_url(),
        )
        .await
        .unwrap()
        .unwrap();

    // expire the token while keeping the hash intact
    let expired_at = Utc::now() - Duration::days(10);
    sqlx::query(
        r#"
        UPDATE users
        SET password_reset_token_expires_at = $1
        WHERE id = $2;
    "#,
    )
    .bind(expired_at.timestamp())
    .bind(user.id)
    .execute(&test_state.app_state.pool)
    .await
    .unwrap();

    let payload = json!({
        "reset_token": token,
        "password": "password"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // the user must still exist with an intact (expired) token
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
async fn should_be_error_bad_request_when_request_is_invalid() {
    let test_state = TestState::new(false).await;

    // --------------------------------------------------------------------------
    let payload = json!({
        "password": "passwo"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // --------------------------------------------------------------------------
    let payload = json!({
        "reset_token": "reset-token",
        "password": "password-should-be-very-long-enough-to-trigger-error-validation"
    });
    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn should_be_error_bad_request_when_request_body_is_empty() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .method("POST")
        .uri("/reset-password")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn should_log_in_with_new_password_that_has_spaces_around_it() {
    let mut test_state = TestState::new(true).await;
    let (user, _) = test_state.generate_jwt_with_user().await;
    let token = test_state
        .app_state
        .password_reset_service
        .request_reset(&user.email, "http://localhost")
        .await
        .unwrap()
        .unwrap();

    let password = " new password ";
    let (status, _) = test_state
        .post_json(
            "/reset-password",
            None,
            &json!({"reset_token": token, "password": password}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = test_state
        .post_json(
            "/auth",
            None,
            &json!({"email": user.email, "password": password}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    // The used link no longer works, and the message is fit for the user.
    let (status, body) = test_state
        .post_json(
            "/reset-password",
            None,
            &json!({"reset_token": token, "password": password}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, "The reset link is invalid or has expired");

    test_state.cleanup().await;
}
