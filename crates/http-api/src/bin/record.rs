use std::{
    path::PathBuf,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::get,
    serve,
};
use rustatsu_core::config::Config;
use rustatsu_http_api::telemetry::{get_subscriber, init_subscriber};
use tokio::{net::TcpListener, signal};
use tracing::{error, info};
use tracing_panic::panic_hook;

const MAX_BODY_SIZE: usize = 200 * 1024 * 1024;

#[derive(Clone)]
struct RecordState {
    dir: PathBuf,
    counter: Arc<AtomicU64>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let subscriber = get_subscriber("rustatsu-record".into(), "info".into(), std::io::stdout);
    init_subscriber(subscriber);
    std::panic::set_hook(Box::new(panic_hook));

    let dir = output_dir();

    if let Err(e) = tokio::fs::create_dir_all(&dir).await {
        error!(error.msg = %e, dir = %dir.display(), "failed to create capture directory");
        return ExitCode::FAILURE;
    }

    let config = match Config::new() {
        Ok(config) => config,
        Err(e) => {
            error!(error.msg = %e, error.error_chain = ?e, "failed to read configuration");
            return ExitCode::FAILURE;
        }
    };

    let address = config.application.get_address();
    let state = Arc::new(RecordState {
        dir,
        counter: Arc::new(AtomicU64::new(0)),
    });

    let listener = match TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(e) => {
            error!(error.msg = %e, address = %address, "failed to bind listener");
            return ExitCode::FAILURE;
        }
    };

    info!(address = %address, dir = %state.dir.display(), "starting rustatsu-record capture server");

    match serve(listener, router(state).into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            error!(error.msg = %e, error.error_chain = ?e, "server error");
            ExitCode::FAILURE
        }
    }
}

fn router(state: Arc<RecordState>) -> Router {
    let favourites_route = Router::new()
        .route("/", get(index_favourites).post(capture_favourites))
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE));

    let history_route = Router::new()
        .route("/", get(index_history).post(capture_history))
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE));

    Router::new()
        .nest("/resource/favourites", favourites_route)
        .nest("/resource/history", history_route)
        .with_state(state)
}

async fn index_favourites() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "categories": [],
        "favourites": [],
        "timestamp": 0,
    }))
}

async fn index_history() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "history": [],
        "timestamp": 0,
    }))
}

async fn capture_favourites(
    State(state): State<Arc<RecordState>>,
    body: Bytes,
) -> impl IntoResponse {
    match save_request(&state, "favourites", &body).await {
        Ok(path) => {
            info!(path = %path.display(), "captured favourites request");
            StatusCode::OK
        }
        Err(e) => {
            error!(error.msg = %e, "failed to save favourites request");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

async fn capture_history(State(state): State<Arc<RecordState>>, body: Bytes) -> impl IntoResponse {
    match save_request(&state, "history", &body).await {
        Ok(path) => {
            info!(path = %path.display(), "captured history request");
            StatusCode::OK
        }
        Err(e) => {
            error!(error.msg = %e, "failed to save history request");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

async fn save_request(
    state: &RecordState,
    endpoint: &str,
    body: &Bytes,
) -> std::io::Result<PathBuf> {
    let contents = match serde_json::from_slice::<serde_json::Value>(body) {
        Ok(value) => serde_json::to_vec_pretty(&value).unwrap_or_else(|_| body.to_vec()),
        Err(_) => body.to_vec(),
    };

    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let counter = state.counter.fetch_add(1, Ordering::Relaxed);
    let filename = format!("{endpoint}_{millis}_{counter}.json");
    let path = state.dir.join(filename);

    tokio::fs::write(&path, contents).await?;
    Ok(path)
}

fn output_dir() -> PathBuf {
    let mut dir = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--dir" {
            dir = args.next();
        }
    }

    dir.or_else(|| std::env::var("RUSTATSU_RECORD_DIR").ok())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("captured"))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C"),
        _ = terminate => info!("Received SIGTERM"),
    }

    info!("Shutdown signal received, starting graceful shutdown...");
}
