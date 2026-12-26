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
        ("GET", "/api/v1/categories"),
        ("GET", "/api/v1/manga/1"),
        ("GET", "/api/v1/stats"),
        ("POST", "/api/v1/password"),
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

    let body = get(&test_state, "/api/v1/categories", &token).await;
    let titles: Vec<&str> = body["categories"]
        .as_array()
        .unwrap()
        .iter()
        .map(|category| category["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["First", "Second"]);
    assert_eq!(body["categories"][0]["count"], 2);
    assert_eq!(body["categories"][0]["covers"].as_array().unwrap().len(), 2);

    let body = get(&test_state, "/api/v1/favourites", &token).await;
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

#[tokio::test]
async fn should_page_search_and_hide_nsfw() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;

    // 130 manga: every tenth is for adults, marked in either of the two ways.
    let mut upload = history(&(1..=130).map(|id| (id, id, 0.5)).collect::<Vec<_>>());
    for row in upload["history"].as_array_mut().unwrap() {
        let id = row["manga_id"].as_i64().unwrap();
        if id % 20 == 0 {
            row["manga"]["nsfw"] = json!(true);
        } else if id % 10 == 0 {
            row["manga"]["content_rating"] = json!("ADULT");
        }
    }
    upload["history"][6]["manga"]["author"] = json!("50% Ünique_Name");
    upload["history"][7]["manga"]["source"] = json!("MANGA_READER");
    let (status, _) = test_state
        .post_json("/resource/history", Some(&token), &upload)
        .await;
    assert!(status.is_success());

    let page = async |query: &str| {
        let body = get(&test_state, &format!("/api/v1/history?{query}"), &token).await;
        let ids: Vec<i64> = body["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["manga"]["id"].as_str().unwrap().parse().unwrap())
            .collect();
        (
            body["page"].as_i64().unwrap(),
            body["total"].as_i64().unwrap(),
            ids,
        )
    };

    // The pages together hold every row once, newest first.
    let mut all = Vec::new();
    for number in 1..=3 {
        let (current, total, ids) = page(&format!("page={number}")).await;
        assert_eq!((current, total), (number, 130));
        all.extend(ids);
    }
    assert_eq!(all, (1..=130).rev().collect::<Vec<_>>());
    let (current, _, ids) = page("page=99").await;
    assert_eq!((current, ids.len()), (3, 10), "too far shows the last page");

    let (_, total, ids) = page("nsfw=false").await;
    assert_eq!((total, ids.len()), (117, 60));
    assert!(ids.iter().all(|id| id % 10 != 0));

    assert_eq!(page("q=%20Manga%2013%20").await.2, [130, 13]);
    assert_eq!(page("q=manga%2013&nsfw=false").await.2, [13]);
    assert_eq!(page("q=manga%20reader").await.2, [8]);
    // `%` and `_` are ordinary characters.
    assert_eq!(page("q=50%25%20%C3%BCnique_").await.2, [7]);
    assert_eq!(page("q=%25").await.2, [7]);
    assert_eq!(page("q=%00").await.1, 130);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_page_favourites_by_category() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    // Category 2 comes before category 1.
    let mut rows: Vec<(i64, i64)> = (1..=59).map(|id| (2, id)).collect();
    rows.extend([(1, 1), (1, 2), (1, 100), (3, 3)]);
    let mut upload = favourites(&rows);
    upload["favourites"][0]["manga"]["nsfw"] = json!(true);
    upload["favourites"][59]["manga"]["nsfw"] = json!(true);
    let (status, _) = test_state
        .post_json("/resource/favourites", Some(&token), &upload)
        .await;
    assert!(status.is_success());

    let list = async |query: &str| {
        let body = get(&test_state, &format!("/api/v1/favourites?{query}"), &token).await;
        let categories: Vec<String> = body["favourites"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["category_id"].as_str().unwrap().to_string())
            .collect();
        (
            body["total"].as_i64().unwrap(),
            body["manga_count"].as_i64().unwrap(),
            categories,
        )
    };

    let (total, manga, first) = list("").await;
    assert_eq!((total, manga, first.len()), (62, 60, 60));
    assert_eq!((first[58].as_str(), first[59].as_str()), ("2", "1"));
    assert_eq!(list("page=2").await.2, ["1", "1"]);
    assert_eq!(list("category=1").await, (3, 3, vec!["1".to_string(); 3]));
    assert_eq!(list("category=1&nsfw=false").await.0, 2);
    assert_eq!(list("category=3").await.0, 0, "a deleted category");

    let body = get(&test_state, "/api/v1/categories?nsfw=false", &token).await;
    assert_eq!(body["categories"][0]["count"], 58);
    assert_eq!(body["categories"][0]["covers"].as_array().unwrap().len(), 3);
    assert_eq!(body["categories"].as_array().unwrap().len(), 2);

    // A category with only hidden manga is hidden; an empty one isn't.
    let mut upload = favourites(&[(1, 200)]);
    upload["favourites"][0]["manga"]["nsfw"] = json!(true);
    let other = other_user(&test_state).await;
    let (status, _) = test_state
        .post_json("/resource/favourites", Some(&other), &upload)
        .await;
    assert!(status.is_success());
    let body = get(&test_state, "/api/v1/categories?nsfw=false", &other).await;
    assert_eq!(body["categories"].as_array().unwrap().len(), 1);
    assert_eq!(body["categories"][0]["title"], "First");

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_describe_the_readers_own_manga() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    let other = other_user(&test_state).await;
    let mut upload = history(&[(1, 10, 0.5), (2, 20, -1.0)]);
    upload["history"][0]["manga"]["state"] = json!("ONGOING");
    // Another source's version of the same tag, plus one more.
    upload["history"][0]["manga"]["tags"] = json!([
        {"tag_id": 5, "title": "tag", "key": "t", "source": "OTHER", "pinned": false},
        {"tag_id": 6, "title": "Drama", "key": "d", "source": "OTHER", "pinned": false}
    ]);
    upload["history"][1]["chapters"] = json!(0);
    let mut saved = favourites(&[(1, 1), (2, 1), (3, 1), (1, BIG_ID)]);
    for index in 0..3 {
        saved["favourites"][index]["manga"]["state"] = json!("ONGOING");
    }
    for (uri, payload) in [
        ("/resource/history", &upload),
        ("/resource/favourites", &saved),
    ] {
        let (status, _) = test_state.post_json(uri, Some(&token), payload).await;
        assert!(status.is_success());
    }

    assert_eq!(
        get(&test_state, "/api/v1/manga/1", &token).await,
        json!({
            "history": {"first_read_at": 1, "last_read_at": 10, "progress": 0.5, "chapters": 10},
            "categories": [{"id": "2", "title": "First"}, {"id": "1", "title": "Second"}],
        })
    );
    let body = get(&test_state, "/api/v1/manga/2", &token).await;
    assert_eq!(body["history"]["progress"], Value::Null);
    assert_eq!(body["history"]["chapters"], Value::Null);
    let nothing = json!({"history": null, "categories": []});
    for (uri, token) in [("/api/v1/manga/1", &other), ("/api/v1/manga/99", &token)] {
        assert_eq!(get(&test_state, uri, token).await, nothing);
    }

    let ids = async |uri: &str, list: &str| {
        let body = get(&test_state, uri, &token).await;
        let rows = body[list].as_array().unwrap();
        assert_eq!(body["total"], rows.len());
        rows.iter()
            .map(|row| row["manga"]["id"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    let unread = "/api/v1/favourites?unread=true";
    assert_eq!(ids("/api/v1/history?tag=TAG", "history").await, ["2", "1"]);
    assert_eq!(ids("/api/v1/history?tag=drama", "history").await, ["1"]);
    assert_eq!(ids("/api/v1/history?tag=dram", "history").await.len(), 0);
    assert_eq!(ids(unread, "favourites").await, [BIG_ID.to_string()]);

    let stats = get(&test_state, "/api/v1/stats", &token).await;
    assert_eq!(stats["favourite_manga"], 2);
    assert_eq!(stats["unread_favourites"], 1);
    assert_eq!(stats["tags"][0]["count"], 2);
    assert_eq!(stats["tags"][1], json!({"name": "Drama", "count": 1}));

    let body = get(&test_state, "/api/v1/history", &token).await;
    assert_eq!(body["history"][1]["chapters"], 10);
    assert_eq!(body["history"][1]["manga"]["state"], "ONGOING");

    // Removed from the history, it counts as not started again.
    send(&test_state, "DELETE", "/api/v1/history/1", &token, vec![]).await;
    assert_eq!(ids(unread, "favourites").await.len(), 3);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_count_stats() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;
    let stats = get(&test_state, "/api/v1/stats", &token).await;
    assert_eq!(stats["history_synced_at"], Value::Null);
    assert_eq!(stats["favourites_synced_at"], Value::Null);

    // The same limits as rounding to whole percents: 0.4% is 0%, 99.5% is 100%.
    let mut upload = history(&[
        (1, 99, 0.004),
        (2, 100, 0.005),
        (3, 199, 0.994),
        (4, 200, 0.995),
        (5, 300, 1.0),
        (6, 301, -1.0),
        (7, 302, 0.0),
    ]);
    for (index, author) in [(0, " Ann "), (1, "Ann"), (2, "Bob"), (3, " ")] {
        upload["history"][index]["manga"]["author"] = json!(author);
    }
    upload["history"][6]["manga"]["nsfw"] = json!(true);
    upload["history"][6]["manga"]["source"] = json!("OTHER");
    let (status, _) = test_state
        .post_json("/resource/history", Some(&token), &upload)
        .await;
    assert!(status.is_success());

    let stats = get(&test_state, "/api/v1/stats?months=100,200,300", &token).await;
    assert_eq!(
        stats,
        json!({
            "favourite_manga": 0,
            "unread_favourites": 0,
            "history_synced_at": 1,
            "favourites_synced_at": null,
            "status": {"finished": 2, "reading": 2, "opened": 2, "unknown": 1},
            "months": [2, 1, 3],
            "sources": [{"name": "TEST", "count": 6}, {"name": "OTHER", "count": 1}],
            "authors": [{"name": "Ann", "count": 2}, {"name": "Bob", "count": 1}],
            "tags": [{"name": "Tag", "count": 7}],
        })
    );
    let stats = get(&test_state, "/api/v1/stats?nsfw=false", &token).await;
    assert_eq!(stats["status"]["opened"], 1);
    assert_eq!(stats["months"], json!([]));
    assert_eq!(stats["sources"].as_array().unwrap().len(), 1);

    // Each kind of sync has its own time.
    let mut upload = favourites(&[(1, 1)]);
    upload["timestamp"] = json!(5);
    let (status, _) = test_state
        .post_json("/resource/favourites", Some(&token), &upload)
        .await;
    assert!(status.is_success());
    let stats = get(&test_state, "/api/v1/stats", &token).await;
    assert_eq!(stats["history_synced_at"], 1);
    assert_eq!(stats["favourites_synced_at"], 5);
    assert_eq!(stats["unread_favourites"], 0);

    let uri = "/api/v1/stats?months=yesterday";
    let (status, _) = send(&test_state, "GET", uri, &token, vec![]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    test_state.cleanup().await;
}

#[tokio::test]
async fn should_change_the_password_only_with_the_current_one() {
    let mut test_state = TestState::new(true).await;
    let token = other_user(&test_state).await;
    let change = async |current: &str, new: &str| {
        test_state
            .post_json(
                "/api/v1/password",
                Some(&token),
                &json!({"current_password": current, "new_password": new}),
            )
            .await
    };
    let login = async |password: &str| {
        test_state
            .app_state
            .auth_service
            .login_or_create(UserInput {
                email: "other@email.com".to_string(),
                password: password.into(),
                nickname: None,
            })
            .await
            .is_ok()
    };

    let (status, body) = change("wrong password", "new password").await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "401 would sign the browser out"
    );
    assert_eq!(body, "The current password is wrong");
    for bad in ["short", &"a".repeat(33)] {
        assert_eq!(change("password", bad).await.0, StatusCode::BAD_REQUEST);
    }
    assert!(login("password").await, "nothing changed so far");

    assert_eq!(
        change("password", "new password").await.0,
        StatusCode::NO_CONTENT
    );
    assert!(login("new password").await);
    assert!(!login("password").await);

    test_state.cleanup().await;
}
