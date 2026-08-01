use axum::{
    body::Body,
    http::{self, Request},
};

use crate::common::TestState;

#[tokio::test]
async fn should_include_allow_origin_header_for_allowed_origin() {
    // A simple request carrying an allowed `Origin` must get the CORS
    // `Access-Control-Allow-Origin` header echoed back.
    let test_state = TestState::new(false).await;

    let origin = test_state.app_state.config.cors.allowed_origins[0].clone();

    let request = Request::builder()
        .method("GET")
        .uri("/")
        .header(http::header::ORIGIN, &origin)
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    let allow_origin = response
        .headers()
        .get(http::header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .expect("allowed origin must be echoed back");
    assert_eq!(allow_origin.to_str().unwrap(), origin);
}

#[tokio::test]
async fn should_not_include_allow_origin_header_for_unknown_origin() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .method("GET")
        .uri("/")
        .header(http::header::ORIGIN, "http://unknown.example.com")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert!(
        response
            .headers()
            .get(http::header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "a disallowed origin must not receive CORS headers"
    );
}

#[tokio::test]
async fn should_accept_preflight_request_from_allowed_origin() {
    let test_state = TestState::new(false).await;

    let origin = test_state.app_state.config.cors.allowed_origins[0].clone();

    let request = Request::builder()
        .method("OPTIONS")
        .uri("/auth")
        .header(http::header::ORIGIN, &origin)
        .header(http::header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            http::header::ACCESS_CONTROL_REQUEST_HEADERS,
            "content-type, authorization",
        )
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert!(
        response.status().is_success(),
        "preflight must be answered with a 2xx, got {}",
        response.status()
    );
    assert_eq!(
        response
            .headers()
            .get(http::header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .expect("preflight must include the allow-origin header")
            .to_str()
            .unwrap(),
        origin
    );
}
