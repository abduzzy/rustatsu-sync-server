use axum::http::StatusCode;
use serde_json::json;

use crate::common::{TestState, reset_token_hash};

async fn count_users(test_state: &TestState) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users;")
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn should_use_the_same_account_whatever_the_case() {
    let mut test_state = TestState::new(true).await;
    let (user, _) = test_state.generate_jwt_with_user().await;

    let login = json!({"email": "Test@Email.com", "password": "password"});
    let (status, _) = test_state.post_json("/auth", None, &login).await;
    assert_eq!(status, StatusCode::OK);

    let wrong = json!({"email": "TEST@email.com", "password": "not the password"});
    let (status, _) = test_state.post_json("/auth", None, &wrong).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(count_users(&test_state).await, 1);

    let forgot = json!({"email": "TEST@EMAIL.COM"});
    let (status, _) = test_state
        .post_json("/forgot-password", None, &forgot)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(
        reset_token_hash(&test_state.app_state.pool, user.id)
            .await
            .is_some()
    );

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_store_new_emails_in_lower_case() {
    let mut test_state = TestState::new(true).await;

    let login = json!({"email": "New.Reader@Email.com", "password": "password"});
    let (status, _) = test_state.post_json("/auth", None, &login).await;
    assert_eq!(status, StatusCode::OK);

    let email: String = sqlx::query_scalar("SELECT email FROM users;")
        .fetch_one(&test_state.app_state.pool)
        .await
        .unwrap();
    assert_eq!(email, "new.reader@email.com");

    test_state.cleanup().await;
}

/// Older versions allowed these, and each may hold a library.
#[tokio::test]
async fn should_keep_existing_accounts_that_differ_by_case_apart() {
    let mut test_state = TestState::new(true).await;
    let (first, _) = test_state.generate_jwt_with_user().await;
    let second: i64 = sqlx::query_scalar(
        "INSERT INTO users (email, password)
         SELECT 'Test@email.com', password FROM users WHERE id = $1 RETURNING id;",
    )
    .bind(first.id)
    .fetch_one(&test_state.app_state.pool)
    .await
    .unwrap();

    for (email, id) in [
        ("test@email.com", first.id),
        ("Test@email.com", second),
        ("TEST@email.com", first.id),
    ] {
        let user = test_state
            .app_state
            .auth_service
            .login_or_create(rustatsu_core::application::user::model::UserInput {
                email: email.to_string(),
                password: "password".into(),
                nickname: None,
            })
            .await
            .unwrap()
            .0;
        assert_eq!(user.id, id, "{email}");
    }

    test_state.cleanup().await;
}
