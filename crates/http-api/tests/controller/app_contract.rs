//! What the Android app relies on, from `sync/data` in Kotatsu-Redo.

use std::collections::BTreeSet;

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::common::TestState;

/// The app's own preset addresses end in a slash, which gives `//auth`.
#[tokio::test]
async fn should_accept_a_server_address_ending_in_a_slash() {
    let mut test_state = TestState::new(true).await;
    let (user, token) = test_state.generate_jwt_with_user().await;

    let login = json!({"email": user.email, "password": "password"});
    let (status, _) = test_state.post_json("//auth", None, &login).await;
    assert_eq!(status, StatusCode::OK);

    let empty = json!({"history": [], "categories": null, "favourites": null, "timestamp": 1});
    let (status, _) = test_state
        .post_json("//resource/history", Some(&token), &empty)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let reset = json!({"reset_token": "unknown", "password": "password"});
    let (status, body) = test_state.post_json("//reset-password", None, &reset).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.is_empty(), "this must be the endpoint's own 404");

    test_state.cleanup().await;
}

fn keys(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

/// The app rejects the whole response if a field is missing or unknown to it.
#[tokio::test]
async fn should_answer_with_exactly_the_fields_the_app_knows() {
    let mut test_state = TestState::new(true).await;
    let (_, token) = test_state.generate_jwt_with_user().await;

    let manga = json!({
        "manga_id": 1, "title": "t", "alt_title": null, "url": "u", "public_url": "p",
        "rating": -1.0, "content_rating": null, "cover_url": "", "large_cover_url": null,
        "state": null, "author": null, "source": "S", "nsfw": true,
        "tags": [{"tag_id": 1, "title": "t", "key": "k", "source": "S", "pinned": false}]
    });
    let history = json!({
        "history": [{
            "manga_id": 1, "created_at": 1, "updated_at": 2, "chapter_id": 3, "page": 40_000,
            "scroll": 0.5, "percent": -1.0, "deleted_at": 0, "chapters": 1, "manga": manga
        }],
        "categories": null, "favourites": null, "timestamp": 1
    });
    let favourites = json!({
        "history": null,
        "categories": [{
            "category_id": 1, "created_at": 1, "sort_key": 0, "title": "c", "order": "NEWEST",
            "track": true, "show_in_lib": true, "deleted_at": 0
        }],
        "favourites": [{
            "manga_id": 1, "manga": manga, "category_id": 1, "sort_key": 0, "pinned": false,
            "created_at": 1, "deleted_at": 0
        }],
        "timestamp": 1
    });

    for (uri, payload, lists) in [
        ("/resource/history", history, vec!["history"]),
        (
            "/resource/favourites",
            favourites,
            vec!["categories", "favourites"],
        ),
    ] {
        let (status, body) = test_state.post_json(uri, Some(&token), &payload).await;
        assert!(status.is_success(), "{uri}: {status} {body}");

        // An empty upload is answered with everything stored.
        let mut empty = payload.clone();
        for list in &lists {
            empty[*list] = json!([]);
        }
        let (status, body) = test_state.post_json(uri, Some(&token), &empty).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        let body: Value = serde_json::from_str(&body).unwrap();

        let mut expected: BTreeSet<&str> = lists.iter().copied().collect();
        expected.insert("timestamp");
        assert_eq!(keys(&body), expected);
        for list in lists {
            let (sent, received) = (&payload[list][0], &body[list][0]);
            assert_eq!(keys(received), keys(sent), "{list}");
            if list != "categories" {
                assert_eq!(keys(&received["manga"]), keys(&sent["manga"]));
                assert_eq!(
                    keys(&received["manga"]["tags"][0]),
                    keys(&sent["manga"]["tags"][0])
                );
            }
        }
    }

    test_state.cleanup().await;
}
