use axum::{
    body::Body,
    http::{
        Request, StatusCode,
        header::{AUTHORIZATION, CONTENT_DISPOSITION},
    },
};
use http_body_util::BodyExt;
use rustatsu_core::application::user::model::UserInput;
use serde_json::{Value, json};

use crate::common::TestState;

/// Rounded by JavaScript to ...992.
const BIG_ID: i64 = 9_007_199_254_740_993;

async fn send(
    state: &TestState,
    method: &str,
    uri: &str,
    token: &str,
    body: Vec<u8>,
) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body))
        .unwrap();
    let response = state.generate_response(request).await;
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (status, bytes.to_vec())
}

async fn get(state: &TestState, uri: &str, token: &str) -> Value {
    let (status, body) = send(state, "GET", uri, token, vec![]).await;
    assert_eq!(status, StatusCode::OK, "{uri}");
    serde_json::from_slice(&body).unwrap()
}

async fn other_user(state: &TestState) -> String {
    state
        .app_state
        .auth_service
        .login_or_create(UserInput {
            email: "other@email.com".to_string(),
            password: "password".into(),
            nickname: None,
        })
        .await
        .unwrap()
        .1
}

fn manga(id: i64) -> Value {
    json!({
        "manga_id": id, "title": format!("Manga {id}"), "alt_title": null, "url": "/m",
        "public_url": "https://example.com/m", "rating": 0.5, "nsfw": false,
        "content_rating": null, "cover_url": "https://example.com/c.jpg",
        "large_cover_url": null, "state": null, "author": null, "source": "TEST",
        "tags": [{"tag_id": BIG_ID, "title": "Tag", "key": "tag", "source": "TEST", "pinned": false}]
    })
}

fn history(rows: &[(i64, i64, f32)]) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|(id, updated_at, percent)| {
            json!({
                "manga_id": id, "manga": manga(*id), "created_at": 1, "updated_at": updated_at,
                "chapter_id": BIG_ID, "page": 3, "scroll": 0.0, "percent": percent,
                "chapters": 10, "deleted_at": 0
            })
        })
        .collect();
    json!({"history": rows, "timestamp": 1})
}

fn favourites(rows: &[(i64, i64)]) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|(category_id, id)| {
            json!({
                "manga_id": id, "manga": manga(*id), "category_id": category_id,
                "sort_key": 0, "created_at": 1, "deleted_at": 0, "pinned": false
            })
        })
        .collect();
    let category = |id: i64, title: &str, sort_key: i32, deleted_at: i64| {
        json!({
            "category_id": id, "created_at": id, "sort_key": sort_key, "track": true,
            "show_in_lib": true, "deleted_at": deleted_at, "title": title, "order": "NEWEST"
        })
    };
    json!({
        "categories": [
            category(1, "Second", 2, 0),
            category(2, "First", 1, 0),
            category(3, "Deleted", 0, 5)
        ],
        "favourites": rows,
        "timestamp": 1
    })
}

async fn sync(state: &TestState, token: &str) {
    for (uri, payload) in [
        (
            "/resource/history",
            history(&[(1, 10, 1.0), (BIG_ID, 20, -1.0)]),
        ),
        (
            "/resource/favourites",
            favourites(&[(1, BIG_ID), (2, BIG_ID), (2, 1), (3, 1)]),
        ),
    ] {
        let (status, body) = state.post_json(uri, Some(token), &payload).await;
        assert!(status.is_success(), "{status} {body}");
    }
}

#[tokio::test]
async fn should_require_login() {
    let test_state = TestState::new(false).await;

    for (method, uri) in [
        ("GET", "/api/v1/history"),
        ("DELETE", "/api/v1/history/1"),
        ("GET", "/api/v1/favourites"),
        ("DELETE", "/api/v1/favourites/1/1"),
        ("GET", "/api/v1/backup"),
        ("POST", "/api/v1/backup/preview"),
        ("POST", "/api/v1/backup/import"),
    ] {
        let (status, _) = send(&test_state, method, uri, "invalid", vec![]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
}

#[tokio::test]
async fn should_list_live_rows_with_exact_ids() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    sync(&test_state, &token).await;

    let body = get(&test_state, "/api/v1/history", &token).await;
    let rows = body["history"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["manga"]["id"], BIG_ID.to_string());
    assert_eq!(rows[0]["progress"], Value::Null);
    assert_eq!(rows[1]["progress"], 1.0);

    let body = get(&test_state, "/api/v1/favourites", &token).await;
    let titles: Vec<&str> = body["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|category| category["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["First", "Second"]);
    // The one in the deleted category isn't shown.
    assert_eq!(body["favourites"].as_array().unwrap().len(), 3);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_keep_web_removals_after_an_old_phone_syncs() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    let other = other_user(&test_state).await;
    sync(&test_state, &token).await;
    sync(&test_state, &other).await;

    let uris = [
        format!("/api/v1/history/{BIG_ID}"),
        format!("/api/v1/favourites/2/{BIG_ID}"),
    ];
    for uri in &uris {
        let (status, _) = send(&test_state, "DELETE", uri, &token, vec![]).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = send(&test_state, "DELETE", uri, &token, vec![]).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    // The phone still has both rows and uploads them as live.
    sync(&test_state, &token).await;

    let counts = async |token: &str| {
        let history = get(&test_state, "/api/v1/history", token).await;
        let favourites = get(&test_state, "/api/v1/favourites", token).await;
        (
            history["history"].as_array().unwrap().len(),
            favourites["favourites"].as_array().unwrap().len(),
        )
    };
    assert_eq!(counts(&token).await, (1, 2));
    assert_eq!(counts(&other).await, (2, 3), "other readers are unaffected");

    // The phone is told about the removal.
    let (status, body) = test_state
        .post_json(
            "/resource/history",
            Some(&token),
            &history(&[(1, 10, 1.0), (BIG_ID, 20, -1.0)]),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let body: Value = serde_json::from_str(&body).unwrap();
    let removed = body["history"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["manga_id"] == BIG_ID)
        .unwrap();
    assert!(removed["deleted_at"].as_i64().unwrap() > 0);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_restore_removed_items_from_an_exported_backup() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    sync(&test_state, &token).await;
    let library = async |token: &str| {
        (
            get(&test_state, "/api/v1/history", token).await,
            get(&test_state, "/api/v1/favourites", token).await,
        )
    };
    let before = library(&token).await;

    let request = Request::builder()
        .uri("/api/v1/backup")
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = test_state.generate_response(request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let name = response.headers()[CONTENT_DISPOSITION].to_str().unwrap();
    assert!(name.starts_with("attachment; filename=\"kotatsu_") && name.ends_with(".bk.zip\""));
    let file = response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();

    for uri in ["/api/v1/history/1", "/api/v1/favourites/2/1"] {
        send(&test_state, "DELETE", uri, &token, vec![]).await;
    }
    let removed = library(&token).await;

    let (status, preview) = send(
        &test_state,
        "POST",
        "/api/v1/backup/preview",
        &token,
        file.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(library(&token).await, removed, "a preview changes nothing");

    let import = async |token: &str| {
        let (status, body) = send(
            &test_state,
            "POST",
            "/api/v1/backup/import",
            token,
            file.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        serde_json::from_slice::<Value>(&body).unwrap()
    };
    let result = import(&token).await;
    assert_eq!(result, serde_json::from_slice::<Value>(&preview).unwrap());
    assert_eq!(result["history"]["restored"], 1);
    assert_eq!(result["favourites"]["restored"], 1);
    assert_eq!(result["favourites"]["unchanged"], 2);
    assert_eq!(library(&token).await, before);

    // A second import has nothing left to do.
    let again = import(&token).await;
    assert_eq!(again["history"]["unchanged"], 2);
    assert_eq!(again["favourites"]["unchanged"], 3);

    // The same file fills an empty account.
    let other = other_user(&test_state).await;
    let result = import(&other).await;
    assert_eq!(result["categories"]["added"], 2);
    assert_eq!(library(&other).await, before);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_explain_why_a_file_is_rejected() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;

    for uri in ["/api/v1/backup/preview", "/api/v1/backup/import"] {
        let (status, body) = send(&test_state, "POST", uri, &token, b"text".to_vec()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body, b"This file isn't a Kotatsu backup");

        let too_large = vec![0; 50 * 1024 * 1024 + 1];
        let (status, _) = send(&test_state, "POST", uri, &token, too_large).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    test_state.cleanup().await;
}
