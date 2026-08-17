use axum::{body::Body, extract::Request, http::StatusCode};
use http_body_util::BodyExt;

use crate::common::TestState;

#[tokio::test]
async fn should_serve_spa_index() {
    let test_state = TestState::new(false).await;

    let request = Request::builder().uri("/").body(Body::empty()).unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .expect("index response must have a content type");
    assert_eq!(content_type, "text/html; charset=utf-8");

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(response_body.to_vec()).unwrap();
    assert!(body.contains("<!DOCTYPE html"), "expected HTML document");
}

#[tokio::test]
async fn should_be_error_not_found_when_access_undefined_route() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/random-route-should-be-404")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn should_be_error_not_found_when_access_undefined_route_on_protected_routes() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/resources/random-route-404")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn should_be_ok_when_request_contains_invalid_utf8_user_agent_header() {
    // A request with a non-UTF8 user-agent header must not panic inside the
    // trace layer (the span hook falls back to "" instead of unwrap()).
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/")
        .header(
            axum::http::header::USER_AGENT,
            axum::http::HeaderValue::from_bytes(b"\xff\xfeinvalid").unwrap(),
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .expect("index response must have a content type");
    assert_eq!(content_type, "text/html; charset=utf-8");
    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(response_body.to_vec()).unwrap();
    assert!(body.contains("<!DOCTYPE html"), "expected HTML document");
}
