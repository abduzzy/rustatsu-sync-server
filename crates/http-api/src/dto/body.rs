use std::error::Error;

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
    http::header::CONTENT_LENGTH,
};
use serde::de::DeserializeOwned;
use serde_json::error::Category;

/// How axum wraps errors from reading JSON.
type JsonError = serde_path_to_error::Error<serde_json::Error>;

/// Like [`Json`], but logs why a body was refused. Otherwise a failed sync only
/// shows up as a status, and nobody can tell a lost connection from bad data.
pub struct JsonBody<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for JsonBody<T> {
    type Rejection = JsonRejection;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_length = request
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());

        match Json::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => {
                tracing::warn!(
                    content_length,
                    status = rejection.status().as_u16(),
                    "request body refused: {}",
                    reason(&rejection)
                );
                Err(rejection)
            }
        }
    }
}

/// Never quotes the body: messages about bad JSON can contain titles or passwords.
fn reason(rejection: &JsonRejection) -> String {
    let mut source: Option<&(dyn Error + 'static)> = Some(rejection);
    let mut last = rejection.to_string();
    while let Some(error) = source {
        if let Some(error) = error.downcast_ref::<JsonError>() {
            let json = error.inner();
            let problem = match json.classify() {
                Category::Eof => "the JSON ends too early",
                Category::Data => "a field is missing or has the wrong type",
                Category::Syntax | Category::Io => "it isn't valid JSON",
            };
            return format!(
                "{problem}, at {} (line {}, column {})",
                error.path(),
                json.line(),
                json.column()
            );
        }
        last = error.to_string();
        source = error.source();
    }

    match rejection {
        JsonRejection::BytesRejection(_) => format!("it could not be read completely: {last}"),
        JsonRejection::JsonDataError(_) | JsonRejection::JsonSyntaxError(_) => {
            "it isn't the expected JSON".to_string()
        }
        _ => last,
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[allow(dead_code)]
    struct Login {
        password: String,
        age: u8,
    }

    async fn reason_for(body: Body) -> (u16, String) {
        let request = Request::builder()
            .header("content-type", "application/json")
            .body(body)
            .unwrap();
        let rejection = Json::<Login>::from_request(request, &()).await.unwrap_err();
        (rejection.status().as_u16(), reason(&rejection))
    }

    #[tokio::test]
    async fn explains_the_problem_without_quoting_the_body() {
        for (body, status, expected) in [
            (r#"{"password": "secret", "age""#, 400, "ends too early"),
            (r#"{"password": "secret" secret}"#, 400, "isn't valid JSON"),
            (
                r#"{"password": "x", "age": "secret"}"#,
                422,
                "wrong type, at age",
            ),
        ] {
            let (actual, reason) = reason_for(Body::from(body)).await;
            assert_eq!(actual, status);
            assert!(reason.contains(expected), "{reason}");
            assert!(!reason.contains("secret"), "{reason}");
        }
    }

    #[tokio::test]
    async fn names_a_lost_connection() {
        let broken = broken_body();
        let (status, reason) = reason_for(broken).await;
        assert_eq!(status, 400);
        assert_eq!(reason, "it could not be read completely: connection lost");
    }

    fn broken_body() -> Body {
        struct Broken;
        impl axum::body::HttpBody for Broken {
            type Data = axum::body::Bytes;
            type Error = std::io::Error;
            fn poll_frame(
                self: std::pin::Pin<&mut Self>,
                _: &mut std::task::Context<'_>,
            ) -> std::task::Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>>
            {
                std::task::Poll::Ready(Some(Err(std::io::Error::other("connection lost"))))
            }
        }
        Body::new(Broken)
    }
}
