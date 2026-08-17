use axum::{body::Body, http::Request, http::StatusCode};
use chrono::{Duration, Utc};
use secrecy::ExposeSecret;

use crate::common::TestState;

#[tokio::test]
async fn should_throw_error_when_request_does_not_contain_header_authorization() {
    let test_state = TestState::new(false).await;

    let request = Request::builder().uri("/me").body(Body::empty()).unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_auth_header_value_is_empty() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/me")
        .header(axum::http::header::AUTHORIZATION, "")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_auth_header_is_invalid() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/me")
        .header(axum::http::header::AUTHORIZATION, "random-string")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_auth_header_does_not_contain_bearer() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/me")
        .header(
            axum::http::header::AUTHORIZATION,
            "not-bearer random-string",
        )
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_jwt_token_is_invalid() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/me")
        .header(axum::http::header::AUTHORIZATION, "bearer random-string")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_bearer_value_is_empty() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/me")
        .header(axum::http::header::AUTHORIZATION, "bearer")
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_throw_error_when_user_is_missing() {
    // `JwtAuthToken` is infrastructure and private to rustatsu-core, so forge a
    // structurally-valid token (same claims as `security::encode_auth_token`)
    // using the configured secret, issuer and audience.
    let mut test_state = TestState::new(true).await;

    let now = Utc::now();
    let claims = serde_json::json!({
        "user_id": 1000i64,
        "aud": test_state.app_state.config.jwt.aud.expose_secret(),
        "iss": test_state.app_state.config.jwt.iss.expose_secret(),
        "exp": (now + Duration::hours(24)).timestamp(),
        "iat": now.timestamp(),
    });

    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(
            test_state
                .app_state
                .config
                .jwt
                .secret
                .expose_secret()
                .as_bytes(),
        )
        .unwrap(),
    )
    .unwrap();

    let request = Request::builder()
        .uri("/me")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_throw_error_when_jwt_token_is_expired() {
    // An expired token (valid signature, past `exp`) is a client-auth
    // failure -> 401, not a server error.
    let test_state = TestState::new(false).await;

    let now = Utc::now();
    let claims = serde_json::json!({
        "user_id": 1000i64,
        "aud": test_state.app_state.config.jwt.aud.expose_secret(),
        "iss": test_state.app_state.config.jwt.iss.expose_secret(),
        "exp": (now - Duration::hours(24)).timestamp(),
        "iat": (now - Duration::hours(48)).timestamp(),
    });

    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &claims,
        &jsonwebtoken::EncodingKey::from_secret(
            test_state
                .app_state
                .config
                .jwt
                .secret
                .expose_secret()
                .as_bytes(),
        )
        .unwrap(),
    )
    .unwrap();

    let request = Request::builder()
        .uri("/me")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn should_be_ok_when_user_is_exist() {
    let mut test_state = TestState::new(true).await;

    let (_, token) = test_state.generate_jwt_with_user().await;
    let request = Request::builder()
        .uri("/me")
        .header(
            axum::http::header::AUTHORIZATION,
            format!("bearer {}", token),
        )
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    test_state.cleanup().await;
}
