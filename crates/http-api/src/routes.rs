use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::{DefaultBodyLimit, MatchedPath},
    http::{
        HeaderName, HeaderValue, Method, Request,
        header::{self, AUTHORIZATION, CONTENT_TYPE},
    },
    middleware,
    response::Response,
    routing::{delete, get, post},
};
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    normalize_path::NormalizePath,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::{
    Span,
    field::{self, display},
};

use crate::{
    middlewares::{
        jwt_auth_middleware,
        rate_limit::{FixedWindowLimiter, TrustedProxies},
        rate_limit_middleware,
    },
    state::AppState,
};

const REQUEST_ID_HEADER: &str = "x-request-id";

/// 200 MB. The app uploads its whole library every time, about 1.8 KB for each
/// manga, so a large one needs far more than an ordinary request.
const MAX_SYNC_BYTES: usize = 200 * 1024 * 1024;
/// 50 MB
const MAX_BACKUP_BYTES: usize = 50 * 1024 * 1024;

pub fn init_router(app_state: AppState) -> Router {
    let allowed_origins: Vec<HeaderValue> = app_state
        .config
        .cors
        .allowed_origins
        .iter()
        .map(|v| HeaderValue::from_str(v))
        .collect::<Result<Vec<HeaderValue>, _>>()
        .expect("Invalid CORS origin in config");

    let trusted_proxies = TrustedProxies::parse(&app_state.config.application.trusted_proxies)
        .expect("Invalid trusted proxy in config");
    let rate_limiter = |limit: u32, seconds: u64| {
        Arc::new(FixedWindowLimiter::new(
            limit,
            Duration::from_secs(seconds),
            trusted_proxies.clone(),
        ))
    };

    let state = Arc::new(app_state);

    let cors_layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION])
        .allow_origin(allowed_origins);

    let auth_middleware = middleware::from_fn_with_state(state.clone(), jwt_auth_middleware);

    let manga_route = Router::new()
        .route("/", get(crate::controllers::manga::index))
        .route("/{id}", get(crate::controllers::manga::show))
        .layer(middleware::from_fn_with_state(
            rate_limiter(100, 60),
            rate_limit_middleware,
        ));

    let resources_favourites_route = Router::new()
        .route("/", post(crate::controllers::resources::favourites::store))
        .layer(DefaultBodyLimit::max(MAX_SYNC_BYTES))
        .route("/", get(crate::controllers::resources::favourites::index));

    let resources_history_route = Router::new()
        .route("/", post(crate::controllers::resources::history::store))
        .layer(DefaultBodyLimit::max(MAX_SYNC_BYTES))
        .route("/", get(crate::controllers::resources::history::index));

    // Backups are heavy, so they get a lower limit of their own.
    let backup_route = Router::new()
        .route("/", get(crate::controllers::api_v1::backup::export))
        .route(
            "/preview",
            post(crate::controllers::api_v1::backup::preview),
        )
        .route("/import", post(crate::controllers::api_v1::backup::import))
        .layer(DefaultBodyLimit::max(MAX_BACKUP_BYTES))
        .layer(middleware::from_fn_with_state(
            rate_limiter(20, 60),
            rate_limit_middleware,
        ));

    let api_v1_route = Router::new()
        .route(
            "/history",
            get(crate::controllers::api_v1::library::history),
        )
        .route(
            "/history/{manga_id}",
            delete(crate::controllers::api_v1::library::remove_history),
        )
        .route(
            "/favourites",
            get(crate::controllers::api_v1::library::favourites),
        )
        .route(
            "/favourites/{category_id}/{manga_id}",
            delete(crate::controllers::api_v1::library::remove_favourite),
        )
        .route(
            "/categories",
            get(crate::controllers::api_v1::library::categories),
        )
        .route(
            "/manga/{manga_id}",
            get(crate::controllers::api_v1::library::manga),
        )
        .route("/stats", get(crate::controllers::api_v1::library::stats))
        // As strict as signing in, because it also checks a password.
        .route(
            "/password",
            post(crate::controllers::me::change_password).layer(middleware::from_fn_with_state(
                rate_limiter(5, 60),
                rate_limit_middleware,
            )),
        )
        .nest("/backup", backup_route);

    let me_route = Router::new().route("/", get(crate::controllers::me::index));

    let x_request_id_header = HeaderName::from_static(REQUEST_ID_HEADER);
    let request_id_middleware = ServiceBuilder::new()
        .layer(SetRequestIdLayer::new(
            x_request_id_header.clone(),
            MakeRequestUuid,
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<Body>| {
                    // Never panic on non-UTF8 header values.
                    let request_id = match request.headers().get(REQUEST_ID_HEADER) {
                        Some(val) => val.to_str().unwrap_or(""),
                        None => "",
                    };
                    let user_agent = match request.headers().get(header::USER_AGENT) {
                        Some(val) => val.to_str().unwrap_or(""),
                        None => "",
                    };

                    let matched_path = request
                        .extensions()
                        .get::<MatchedPath>()
                        .map(MatchedPath::as_str);

                    tracing::info_span!(
                        "http_request",
                        request_id,
                        method = ?request.method(),
                        // Without the query, which can hold a reset token.
                        uri = request.uri().path(),
                        path = matched_path,
                        version = ?request.version(),
                        user_agent,
                        status = field::Empty,
                        latency = field::Empty,
                    )
                })
                .on_response(|response: &Response, latency: Duration, span: &Span| {
                    span.record("status", display(response.status().as_u16()));

                    let latency_str = format!("{:?}", latency);
                    span.record("latency", display(latency_str));
                }),
        )
        .layer(PropagateRequestIdLayer::new(x_request_id_header));

    let auth_routes = Router::new()
        // auth routes
        .nest("/api/v1", api_v1_route)
        .nest("/me", me_route)
        .nest("/resource/favourites", resources_favourites_route)
        .nest("/resource/history", resources_history_route)
        .layer(auth_middleware)
        .layer(middleware::from_fn_with_state(
            rate_limiter(100, 60),
            rate_limit_middleware,
        ));

    let router = Router::new()
        .merge(auth_routes)
        // guest routes
        .nest("/manga", manga_route)
        .route("/health", get(crate::controllers::health::index))
        .route("/", get(crate::webui::index))
        .route("/assets/{*path}", get(crate::webui::assets))
        // Per-IP fixed-window rate limits mirroring the legacy
        // Kotatsu sync server (auth 5/min, forgot/reset 5/10min).
        .route(
            "/auth",
            post(crate::controllers::auth::store).layer(middleware::from_fn_with_state(
                rate_limiter(5, 60),
                rate_limit_middleware,
            )),
        )
        .route(
            "/forgot-password",
            post(crate::controllers::forgot_password::forgot_password)
                .layer(middleware::from_fn_with_state(
                    rate_limiter(5, 600),
                    rate_limit_middleware,
                ))
                // The web page at the same address.
                .get(crate::webui::index),
        )
        .route(
            "/reset-password",
            post(crate::controllers::reset_password::reset_password)
                .layer(middleware::from_fn_with_state(
                    rate_limiter(5, 600),
                    rate_limit_middleware,
                ))
                .get(crate::webui::index),
        )
        .route(
            "/deeplink/reset-password",
            get(crate::controllers::deep_link::reset_password),
        )
        .fallback(crate::webui::spa_fallback)
        .layer(CompressionLayer::new())
        .layer(request_id_middleware)
        .layer(cors_layer)
        .with_state(state);

    // The app joins paths to the server address as typed, so an address ending
    // in a slash gives `//auth`. This has to wrap the router: a layer inside it
    // would run after the route is chosen.
    Router::new().fallback_service(NormalizePath::trim_trailing_slash(router))
}
