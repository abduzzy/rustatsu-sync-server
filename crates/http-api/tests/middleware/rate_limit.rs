use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use rustatsu_http_api::routes::init_router;
use std::net::SocketAddr;
use tower::ServiceExt;

use crate::common::TestState;

/// Sends `/auth` requests, each from a new connection (a new port), and
/// returns the last status. The limit is 5 per minute.
async fn send_logins(trusted_proxies: &[&str], forwarded_for: &[&str]) -> StatusCode {
    let mut config = TestState::create_config();
    config.application.trusted_proxies = trusted_proxies.iter().map(|p| p.to_string()).collect();
    let test_state = TestState::new_with_config(false, config).await;
    let router = init_router(test_state.app_state.clone());

    let mut status = StatusCode::OK;
    for (index, forwarded_for) in forwarded_for.iter().enumerate() {
        let request = Request::builder()
            .method("POST")
            .uri("/auth")
            .header("x-forwarded-for", *forwarded_for)
            .extension(ConnectInfo(SocketAddr::from((
                [10, 0, 0, 1],
                40_000 + index as u16,
            ))))
            .body(Body::empty())
            .unwrap();
        status = router.clone().oneshot(request).await.unwrap().status();
    }

    status
}

#[tokio::test]
async fn should_limit_one_client_across_connections() {
    // The header is ignored, because no proxy is trusted.
    let status = send_logins(
        &[],
        &[
            "1.0.0.1", "1.0.0.2", "1.0.0.3", "1.0.0.4", "1.0.0.5", "1.0.0.6",
        ],
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn should_limit_clients_separately_behind_trusted_proxy() {
    let status = send_logins(
        &["10.0.0.0/8"],
        &[
            "1.0.0.1", "1.0.0.2", "1.0.0.3", "1.0.0.4", "1.0.0.5", "1.0.0.6",
        ],
    )
    .await;
    assert_ne!(status, StatusCode::TOO_MANY_REQUESTS);

    let status = send_logins(&["10.0.0.0/8"], &["1.0.0.1"; 6]).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}
