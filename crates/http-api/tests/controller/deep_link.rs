use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;

use crate::common::TestState;

#[tokio::test]
async fn should_be_ok() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/deeplink/reset-password?token=token")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(body.contains("kotatsu://reset-password?base_url="));
    assert!(body.contains(r##"href="../reset-password#token""##));
}

#[tokio::test]
async fn should_serve_the_web_pages_for_password_reset() {
    let test_state = TestState::new(false).await;

    for uri in ["/forgot-password", "/reset-password"] {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = test_state.generate_response(request).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
    }
}

#[tokio::test]
async fn should_be_error_bad_request_when_token_is_missing() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .uri("/deeplink/reset-password")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
