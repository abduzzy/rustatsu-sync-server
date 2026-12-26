use std::{net::SocketAddr, time::Duration};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{self, Request, StatusCode},
};
use http_body_util::BodyExt;
use rustatsu_http_api::{controllers::auth::AuthResponse, routes::init_router};
use serde::Serialize;
use serde_json::json;
use tower::ServiceExt;

use crate::common::TestState;

#[derive(Serialize)]
struct PartialAuthRequest {
    email: String,
}

#[derive(Serialize)]
struct AuthRequest {
    email: String,
    password: String,
}

#[tokio::test]
async fn should_be_error_when_body_is_missing() {
    let test_state = TestState::new(false).await;

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::empty())
        .unwrap();

    let response = test_state.generate_response(request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn should_be_error_when_body_is_invalid() {
    let test_state = TestState::new(false).await;

    // -----------------------------------------------------------------------
    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(PartialAuthRequest {
                email: "test@localhost".to_string()
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // -----------------------------------------------------------------------
    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: "a".to_string(),
                password: "pass".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // -----------------------------------------------------------------------
    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: "this-email-length-should-be-over-100-characters-to-trigger-validation-error-and-this-should-be-very-long-enough@localhost"
                    .to_string(),
                password: "this-password-length-should-be-over-32-characters-to-trigger-error"
                    .to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn should_be_error_when_has_incorrect_type() {
    let mut test_state = TestState::new(true).await;

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: "test@localhost".to_string(),
                password: "password".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_when_credential_is_invalid() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: user.email,
                password: "incorrect-password".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // The app shows this text to the user.
    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(response_body, "Wrong email or password");

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_ok_when_user_is_exist() {
    let mut test_state = TestState::new(true).await;

    let (user, _) = test_state.generate_jwt_with_user().await;

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 1);

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: user.email,
                password: "password".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(!response_body.is_empty());

    let _: AuthResponse = serde_json::from_slice(&response_body).unwrap();

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 1);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_create_user_when_user_is_missing() {
    let mut test_state = TestState::new(true).await;

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 0);

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: "test@localhost".to_string(),
                password: "password".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 1);

    test_state.cleanup().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_be_conflict_when_two_registrations_race_on_the_same_email() {
    // Two concurrent registrations with the same email must result in
    // exactly one success and one 409 Conflict (unique-constraint violation).
    let mut test_state = TestState::new(true).await;

    let body = serde_json::to_vec(&json!({
        "email": "race@email.com",
        "password": "password"
    }))
    .unwrap();

    // Hold back every insert, so that both requests find no account first.
    // Otherwise a slow computer may run them one after the other, and the
    // second is then an ordinary login.
    let mut hold = test_state.app_state.pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE users IN EXCLUSIVE MODE")
        .execute(&mut *hold)
        .await
        .unwrap();

    let app_state_1 = test_state.app_state.clone();
    let app_state_2 = test_state.app_state.clone();

    let task_1 = tokio::spawn({
        let body = body.clone();
        async move {
            let app = init_router(app_state_1);
            let mut request = Request::builder()
                .method("POST")
                .uri("/auth")
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap();
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 8080))));
            app.oneshot(request).await.unwrap()
        }
    });

    let task_2 = tokio::spawn({
        let body = body.clone();
        async move {
            let app = init_router(app_state_2);
            let mut request = Request::builder()
                .method("POST")
                .uri("/auth")
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap();
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 8080))));
            app.oneshot(request).await.unwrap()
        }
    });

    let both_are_waiting = async {
        loop {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_locks WHERE NOT granted AND relation = 'users'::regclass",
            )
            .fetch_one(&test_state.app_state.pool)
            .await
            .unwrap();
            if waiting == 2 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), both_are_waiting)
        .await
        .expect("both registrations must reach the insert");
    hold.commit().await.unwrap();

    let (response_1, response_2) = (task_1.await.unwrap(), task_2.await.unwrap());

    let mut statuses = [response_1.status(), response_2.status()];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::OK, StatusCode::CONFLICT],
        "one registration must succeed and the other must conflict"
    );

    let user_count: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(user_count, 1, "only one user may be created");

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_be_error_when_user_is_missing_and_registration_is_disabled() {
    let mut config = TestState::create_config();
    config.application.allow_registration = false;

    let mut test_state = TestState::new_with_config(true, config).await;

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 0);

    let request = Request::builder()
        .method("POST")
        .uri("/auth")
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&json!(AuthRequest {
                email: "test@localhost".to_string(),
                password: "password".to_string(),
            }))
            .unwrap(),
        ))
        .unwrap();

    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response_body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(response_body, "Wrong email or password");

    let result = sqlx::query_scalar::<_, i64>(r#"SELECT count(*) FROM users"#)
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(result, 0);

    test_state.cleanup().await;
}
