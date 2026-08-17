use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;

use crate::common::TestState;

fn html_request(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::ACCEPT, "text/html")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn should_serve_spa_shell_at_root() {
    let test_state = TestState::new(false).await;

    let response = test_state
        .generate_response(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
}

#[tokio::test]
async fn should_serve_spa_shell_for_unknown_html_routes() {
    for uri in ["/history", "/favourites", "/login", "/does-not-exist"] {
        let test_state = TestState::new(false).await;

        let response = test_state.generate_response(html_request(uri)).await;

        assert_eq!(response.status(), StatusCode::OK, "GET {uri}");
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .expect("SPA shell must set content type");
        assert_eq!(content_type, "text/html; charset=utf-8", "GET {uri}");

        let response_body = response.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(response_body.to_vec()).unwrap();
        assert!(body.contains("<!DOCTYPE html"), "GET {uri}");
    }
}

#[tokio::test]
async fn should_serve_spa_shell_for_manga_detail_navigation() {
    // `/manga/{id}` is a registered API route; a browser navigating directly
    // must still receive the SPA shell (JSON is preserved for API clients).
    let test_state = TestState::new(false).await;

    let response = test_state
        .generate_response(html_request("/manga/99999"))
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .expect("SPA shell must set content type");
    assert_eq!(content_type, "text/html; charset=utf-8");
}

#[tokio::test]
async fn should_keep_api_404_for_non_html_requests() {
    let test_state = TestState::new(false).await;

    let response = test_state
        .generate_response(
            Request::builder()
                .uri("/random-route-should-be-404")
                .body(Body::empty())
                .unwrap(),
        )
        .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn should_not_serve_spa_shell_for_api_manga_requests() {
    // The SPA-shell gate must not change the manga API for non-HTML clients:
    // the request must go through the regular handler (no HTML shell).
    let test_state = TestState::new(false).await;

    let response = test_state
        .generate_response(
            Request::builder()
                .uri("/manga/99999")
                .header(header::ACCEPT, "application/json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;

    assert_ne!(response.status(), StatusCode::OK);
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(
        !content_type.contains("text/html"),
        "manga API must stay JSON, got {content_type}"
    );
}

#[tokio::test]
async fn should_404_when_asset_missing() {
    let test_state = TestState::new(false).await;

    let response = test_state
        .generate_response(
            Request::builder()
                .uri("/assets/missing-file-123.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
