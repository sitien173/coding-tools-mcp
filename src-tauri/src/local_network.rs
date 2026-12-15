use std::net::SocketAddr;

use axum::http::HeaderMap;

pub const PROXY_FORWARDED_HEADERS: &[&str] = &[
    "cf-connecting-ip",
    "cf-ray",
    "x-forwarded-for",
    "x-forwarded-host",
    "x-forwarded-proto",
    "x-real-ip",
    "forwarded",
    "via",
    "true-client-ip",
];

pub fn has_proxy_forwarded_headers(headers: &HeaderMap) -> bool {
    PROXY_FORWARDED_HEADERS
        .iter()
        .any(|name| headers.contains_key(*name))
}

pub struct PeerConnectAddr(pub Option<SocketAddr>);

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for PeerConnectAddr {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let addr = parts
            .extensions
            .get::<axum::extract::ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0);
        Ok(Self(addr))
    }
}

pub fn bind_addr(port: u16, allow_lan_access: bool) -> SocketAddr {
    let host = if allow_lan_access {
        [0, 0, 0, 0]
    } else {
        [127, 0, 0, 1]
    };
    SocketAddr::from((host, port))
}

pub fn bind_host(allow_lan_access: bool) -> &'static str {
    if allow_lan_access {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_access_is_the_default() {
        assert_eq!(
            bind_addr(28766, false),
            SocketAddr::from(([127, 0, 0, 1], 28766))
        );
    }

    #[test]
    fn lan_access_binds_all_interfaces() {
        assert_eq!(
            bind_addr(28766, true),
            SocketAddr::from(([0, 0, 0, 0], 28766))
        );
    }
}
