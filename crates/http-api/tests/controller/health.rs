use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::common::TestState;

async fn status(test_state: &TestState) -> StatusCode {
    let request = Request::builder()
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    test_state.generate_response(request).await.status()
}

#[tokio::test]
async fn should_follow_the_database() {
    let mut test_state = TestState::new(true).await;
    assert_eq!(status(&test_state).await, StatusCode::OK);

    test_state.app_state.pool.close().await;
    assert_eq!(status(&test_state).await, StatusCode::SERVICE_UNAVAILABLE);

    test_state.cleanup().await;
}
