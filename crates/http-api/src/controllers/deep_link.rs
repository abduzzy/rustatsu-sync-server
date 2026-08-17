use axum::{
    extract::{Query, State},
    response::Html,
};
use serde::Deserialize;

use crate::{error::Error, state::SharedAppState};

#[derive(Deserialize)]
pub struct ResetPasswordQuery {
    pub token: String,
}

// The token is URL-safe base64, but it's echoed into text/html; escape it
// defensively so a future token format can't inject markup into the page.
fn escape_html(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

#[tracing::instrument(name = "request::deep_link_reset_password", skip_all)]
pub async fn reset_password(
    State(app_state): State<SharedAppState>,
    Query(query): Query<ResetPasswordQuery>,
) -> Result<Html<String>, Error> {
    let token = escape_html(&query.token);
    let deep_link = format!(
        "kotatsu://reset-password?base_url={}&token={}",
        app_state.config.application.get_base_url(),
        token
    );

    let page = format!(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>Reset password</title>
</head>
<body style="font-family:-apple-system,'Segoe UI',Roboto,Arial,sans-serif;">
<main>
    <p>If the Kotatsu app doesn't open, <a href="{0}">open it here</a>.</p>
    <p>No app on this device? <a href="../reset-password#{1}">Reset your password in the browser</a>.</p>
</main>
<script>
    // Last, so the page can be read if no app opens.
    window.location.href = "{0}";
</script>
</body>
</html>
        "#,
        deep_link, token
    );

    Ok(Html(page))
}
