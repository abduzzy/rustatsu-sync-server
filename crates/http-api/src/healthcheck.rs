//! `rustatsu-sync healthcheck`, for the container image: it has no shell or curl.

use std::{
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream},
    time::Duration,
};

use anyhow::{Context, bail};
use rustatsu_core::config::Config;

const TIMEOUT: Duration = Duration::from_secs(4);

pub fn run() -> Result<(), anyhow::Error> {
    let config = Config::new().context("Failed to read configuration.")?;
    let address = config
        .application
        .get_address()
        .parse::<SocketAddr>()
        .context("Invalid application address")?;

    check(reachable(address))
}

/// "Listen on every address" isn't an address to connect to.
fn reachable(mut address: SocketAddr) -> SocketAddr {
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    address
}

fn check(address: SocketAddr) -> Result<(), anyhow::Error> {
    let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.write_all(
        format!("GET /health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n").as_bytes(),
    )?;

    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let status = response.lines().next().unwrap_or_default();
    if status.split(' ').nth(1) != Some("200") {
        bail!("unhealthy: {status}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connects_to_this_machine_when_listening_everywhere() {
        for (listen, connect) in [
            ("0.0.0.0:8000", "127.0.0.1:8000"),
            ("[::]:8000", "[::1]:8000"),
            ("10.0.0.5:80", "10.0.0.5:80"),
        ] {
            assert_eq!(
                reachable(listen.parse().unwrap()),
                connect.parse::<SocketAddr>().unwrap()
            );
        }
    }
}
