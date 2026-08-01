use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};

/// Per-IP fixed-window rate limiter for the auth / password-reset
/// routes. Limits mirror the legacy Kotatsu sync server (`RateLimit.kt`).
#[derive(Clone)]
pub struct FixedWindowLimiter {
    limit: u32,
    window: Duration,
    state: Arc<Mutex<HashMap<SocketAddr, Window>>>,
}

struct Window {
    start: Instant,
    count: u32,
}

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            state: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Returns `true` when the request from `addr` is within the limit.
    fn allow(&self, addr: SocketAddr) -> bool {
        let now = Instant::now();
        let mut state = match self.state.lock() {
            Ok(state) => state,
            // never reject traffic because of a poisoned lock
            Err(_) => return true,
        };

        let window = state.entry(addr).or_insert_with(|| Window {
            start: now,
            count: 0,
        });

        if now.duration_since(window.start) >= self.window {
            *window = Window {
                start: now,
                count: 1,
            };
            return true;
        }

        window.count += 1;
        window.count <= self.limit
    }
}

#[tracing::instrument(name = "middleware::rate_limit", skip_all)]
pub async fn rate_limit_middleware(
    State(limiter): State<Arc<FixedWindowLimiter>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    if limiter.allow(addr) {
        next.run(request).await
    } else {
        StatusCode::TOO_MANY_REQUESTS.into_response()
    }
}
