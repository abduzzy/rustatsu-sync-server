use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::Context;
use axum::{
    extract::{ConnectInfo, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use ipnet::IpNet;

const X_FORWARDED_FOR: &str = "x-forwarded-for";

/// Reverse proxies whose `X-Forwarded-For` header is believed.
#[derive(Clone, Default)]
pub struct TrustedProxies(Arc<Vec<IpNet>>);

impl TrustedProxies {
    /// Accepts single addresses (`10.0.0.1`) and CIDR ranges (`10.0.0.0/8`).
    pub fn parse(values: &[String]) -> Result<Self, anyhow::Error> {
        values
            .iter()
            .map(|value| {
                value
                    .parse::<IpNet>()
                    .or_else(|_| value.parse::<IpAddr>().map(IpNet::from))
                    .with_context(|| format!("invalid trusted proxy: {value}"))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|networks| Self(Arc::new(networks)))
    }

    fn contains(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|network| network.contains(&ip))
    }

    /// The nearest address that isn't a trusted proxy. The header is read from
    /// the right, because clients can put anything on the left.
    fn client_ip(&self, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
        let mut client = peer.to_canonical();

        let hops = headers
            .get_all(X_FORWARDED_FOR)
            .iter()
            .rev()
            .flat_map(|value| value.to_str().unwrap_or("").rsplit(','));
        for hop in hops {
            if !self.contains(client) {
                break;
            }
            let Some(ip) = parse_hop(hop.trim()) else {
                break;
            };
            client = ip.to_canonical();
        }

        client
    }
}

/// Some proxies append the port to the address.
fn parse_hop(hop: &str) -> Option<IpAddr> {
    hop.parse::<IpAddr>()
        .ok()
        .or_else(|| hop.parse::<SocketAddr>().ok().map(|addr| addr.ip()))
}

/// One IPv6 customer usually controls a whole /64, so count it as one client.
fn rate_limit_key(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => {
            let network = u128::from(v6) & (u128::MAX << 64);
            IpAddr::V6(Ipv6Addr::from(network))
        }
    }
}

/// Per-client fixed-window rate limiter. Limits mirror the legacy Kotatsu
/// sync server (`RateLimit.kt`).
pub struct FixedWindowLimiter {
    limit: u32,
    window: Duration,
    trusted_proxies: TrustedProxies,
    state: Mutex<LimiterState>,
}

struct LimiterState {
    clients: HashMap<IpAddr, Window>,
    next_cleanup: Instant,
}

struct Window {
    start: Instant,
    count: u32,
}

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration, trusted_proxies: TrustedProxies) -> Self {
        Self {
            limit,
            window,
            trusted_proxies,
            state: Mutex::new(LimiterState {
                clients: HashMap::new(),
                next_cleanup: Instant::now() + window,
            }),
        }
    }

    /// Returns `true` when the request from `ip` is within the limit.
    fn allow(&self, ip: IpAddr, now: Instant) -> bool {
        let mut state = match self.state.lock() {
            Ok(state) => state,
            // never reject traffic because of a poisoned lock
            Err(_) => return true,
        };

        // Forget idle clients once per window so the map can't grow forever.
        if now >= state.next_cleanup {
            state
                .clients
                .retain(|_, client| now.duration_since(client.start) < self.window);
            state.next_cleanup = now + self.window;
        }

        let client = state.clients.entry(rate_limit_key(ip)).or_insert(Window {
            start: now,
            count: 0,
        });
        if now.duration_since(client.start) >= self.window {
            *client = Window {
                start: now,
                count: 0,
            };
        }

        client.count = client.count.saturating_add(1);
        client.count <= self.limit
    }
}

#[tracing::instrument(name = "middleware::rate_limit", skip_all)]
pub async fn rate_limit_middleware(
    State(limiter): State<Arc<FixedWindowLimiter>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let ip = limiter
        .trusted_proxies
        .client_ip(addr.ip(), request.headers());

    if limiter.allow(ip, Instant::now()) {
        next.run(request).await
    } else {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests. Please try again later",
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Duration = Duration::from_secs(60);

    fn ip(value: &str) -> IpAddr {
        value.parse().unwrap()
    }

    fn client(proxies: &[&str], peer: &str, forwarded: &[&str]) -> IpAddr {
        let proxies: Vec<String> = proxies.iter().map(|p| p.to_string()).collect();
        let mut headers = HeaderMap::new();
        for value in forwarded {
            headers.append(X_FORWARDED_FOR, value.parse().unwrap());
        }
        TrustedProxies::parse(&proxies)
            .unwrap()
            .client_ip(ip(peer), &headers)
    }

    #[test]
    fn limits_each_client_and_resets_after_window() {
        let limiter = FixedWindowLimiter::new(2, WINDOW, TrustedProxies::default());
        let now = Instant::now();

        assert!(limiter.allow(ip("1.1.1.1"), now));
        assert!(limiter.allow(ip("1.1.1.1"), now));
        assert!(!limiter.allow(ip("1.1.1.1"), now));
        assert!(limiter.allow(ip("2.2.2.2"), now));
        assert!(limiter.allow(ip("1.1.1.1"), now + WINDOW));
    }

    #[test]
    fn counts_an_ipv6_network_as_one_client() {
        let limiter = FixedWindowLimiter::new(1, WINDOW, TrustedProxies::default());
        let now = Instant::now();

        assert!(limiter.allow(ip("2001:db8:0:1::1"), now));
        assert!(!limiter.allow(ip("2001:db8:0:1::2"), now));
        assert!(limiter.allow(ip("2001:db8:0:2::1"), now));
    }

    #[test]
    fn forgets_idle_clients() {
        let limiter = FixedWindowLimiter::new(1, WINDOW, TrustedProxies::default());
        let now = Instant::now();

        limiter.allow(ip("1.1.1.1"), now);
        limiter.allow(ip("2.2.2.2"), now + WINDOW * 2);

        assert_eq!(limiter.state.lock().unwrap().clients.len(), 1);
    }

    #[test]
    fn ignores_forwarded_header_from_untrusted_peer() {
        assert_eq!(client(&[], "9.9.9.9", &["1.1.1.1"]), ip("9.9.9.9"));
        assert_eq!(
            client(&["10.0.0.0/8"], "9.9.9.9", &["1.1.1.1"]),
            ip("9.9.9.9")
        );
    }

    #[test]
    fn uses_nearest_untrusted_address_behind_proxies() {
        // The leftmost value is forged by the client.
        assert_eq!(
            client(
                &["10.0.0.0/8", "192.168.1.1"],
                "10.0.0.1",
                &["7.7.7.7, 1.1.1.1, 192.168.1.1"]
            ),
            ip("1.1.1.1")
        );
        assert_eq!(
            client(&["10.0.0.1"], "10.0.0.1", &["7.7.7.7", "1.1.1.1"]),
            ip("1.1.1.1")
        );
        assert_eq!(
            client(&["10.0.0.1"], "::ffff:10.0.0.1", &["1.1.1.1:5000"]),
            ip("1.1.1.1")
        );
    }

    #[test]
    fn falls_back_to_proxy_when_header_is_missing_or_invalid() {
        assert_eq!(client(&["10.0.0.1"], "10.0.0.1", &[]), ip("10.0.0.1"));
        assert_eq!(
            client(&["10.0.0.1"], "10.0.0.1", &["1.1.1.1, nonsense"]),
            ip("10.0.0.1")
        );
    }

    #[test]
    fn rejects_invalid_proxy_setting() {
        assert!(TrustedProxies::parse(&["proxy.example".to_string()]).is_err());
    }
}
