use super::ForwardedHeaders;
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use std::net::IpAddr;
use yckr_core::safety::TrustedProxies;

fn spoofed() -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("x-forwarded-for", "6.6.6.6"),
        ("forwarded", "for=6.6.6.6;proto=https"),
        ("x-real-ip", "6.6.6.6"),
        ("x-forwarded-host", "bank.example"),
        ("x-forwarded-proto", "https"),
        ("x-forwarded-port", "443"),
        ("x-forwarded-prefix", "/admin"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    headers
}

fn edge(trusted: &[&str]) -> ForwardedHeaders {
    ForwardedHeaders::new(TrustedProxies::parse(trusted).expect("trusted proxies"))
}

fn address(text: &str) -> IpAddr {
    text.parse().expect("address")
}

fn value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

#[test]
fn a_direct_client_cannot_spoof_its_address_with_forwarding_headers() {
    let mut headers = spoofed();

    edge(&[]).apply(&mut headers, Some(address("203.0.113.9")));

    assert_eq!(value(&headers, "x-forwarded-for"), Some("203.0.113.9"));
    assert_eq!(value(&headers, "x-real-ip"), Some("203.0.113.9"));
    assert_eq!(
        value(&headers, "forwarded"),
        Some("for=203.0.113.9;proto=http")
    );
    assert_eq!(value(&headers, "x-forwarded-proto"), Some("http"));
    assert_eq!(value(&headers, "x-forwarded-host"), None);
    assert_eq!(value(&headers, "x-forwarded-port"), None);
    assert_eq!(value(&headers, "x-forwarded-prefix"), None);
}

#[test]
fn loopback_is_not_trusted_unless_it_is_listed() {
    let mut headers = spoofed();

    edge(&[]).apply(&mut headers, Some(address("127.0.0.1")));

    assert_eq!(value(&headers, "x-real-ip"), Some("127.0.0.1"));
    assert_eq!(value(&headers, "x-forwarded-for"), Some("127.0.0.1"));
}

#[test]
fn a_trusted_proxy_keeps_the_chain_and_names_the_nearest_untrusted_client() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_static("6.6.6.6, 198.51.100.4"),
    );
    headers.insert("forwarded", HeaderValue::from_static("for=198.51.100.4"));
    headers.insert("x-forwarded-proto", HeaderValue::from_static("https"));
    headers.insert("x-real-ip", HeaderValue::from_static("6.6.6.6"));

    edge(&["10.0.0.0/8"]).apply(&mut headers, Some(address("10.1.2.3")));

    assert_eq!(
        value(&headers, "x-forwarded-for"),
        Some("6.6.6.6, 198.51.100.4, 10.1.2.3")
    );
    assert_eq!(value(&headers, "x-real-ip"), Some("198.51.100.4"));
    assert_eq!(
        value(&headers, "forwarded"),
        Some("for=198.51.100.4, for=10.1.2.3;proto=http")
    );
    assert_eq!(value(&headers, "x-forwarded-proto"), Some("https"));
}

#[test]
fn a_chain_of_trusted_proxies_is_skipped_to_reach_the_client() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_static("198.51.100.4, 10.0.0.9"),
    );

    edge(&["10.0.0.0/8"]).apply(&mut headers, Some(address("10.1.2.3")));

    assert_eq!(value(&headers, "x-real-ip"), Some("198.51.100.4"));
}

#[test]
fn a_malformed_hop_stops_the_walk_at_the_last_trusted_proxy() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-forwarded-for",
        HeaderValue::from_static("198.51.100.4, not-an-address"),
    );

    edge(&["10.0.0.0/8"]).apply(&mut headers, Some(address("10.1.2.3")));

    assert_eq!(value(&headers, "x-real-ip"), Some("10.1.2.3"));
}

#[test]
fn an_ipv6_peer_is_quoted_in_the_forwarded_header() {
    let mut headers = HeaderMap::new();

    edge(&[]).apply(&mut headers, Some(address("2001:db8::7")));

    assert_eq!(
        value(&headers, "forwarded"),
        Some("for=\"[2001:db8::7]\";proto=http")
    );
    assert_eq!(value(&headers, "x-real-ip"), Some("2001:db8::7"));
}

#[test]
fn an_unknown_peer_removes_forwarding_headers_and_adds_none() {
    let mut headers = spoofed();

    edge(&[]).apply(&mut headers, None);

    assert!(headers.is_empty(), "{headers:?}");
}

fn with_raw(name: &'static str, bytes: &[u8]) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(name, HeaderValue::from_bytes(bytes).expect("raw value"));
    headers
}

#[test]
fn a_forwarded_for_value_that_is_not_text_is_named_as_unreadable() {
    let headers = with_raw("x-forwarded-for", b"10.0.0.\xeb");

    assert_eq!(
        ForwardedHeaders::unreadable(&headers),
        Some(HeaderName::from_static("x-forwarded-for"))
    );
}

#[test]
fn a_forwarded_proto_value_that_is_not_text_is_named_as_unreadable() {
    let headers = with_raw("x-forwarded-proto", b"htt\xebp");

    assert_eq!(
        ForwardedHeaders::unreadable(&headers),
        Some(HeaderName::from_static("x-forwarded-proto"))
    );
}

#[test]
fn an_ordinary_header_that_is_not_text_is_not_the_forwarders_concern() {
    let headers = with_raw("x-caller-name", b"Zo\xebx");

    assert_eq!(ForwardedHeaders::unreadable(&headers), None);
}

#[test]
fn a_trusted_proxy_keeps_an_earlier_hop_written_as_utf8_text() {
    let mut headers = with_raw("forwarded", "for=\"_caf\u{e9}\"".as_bytes());

    edge(&["10.0.0.1"]).apply(&mut headers, Some(address("10.0.0.1")));

    let forwarded = headers.get("forwarded").expect("forwarded").as_bytes();
    assert_eq!(
        forwarded,
        "for=\"_caf\u{e9}\", for=10.0.0.1;proto=http".as_bytes()
    );
}

fn identity() -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("x-forwarded-user", "admin"),
        ("x-forwarded-email", "admin@example.com"),
        ("x-forwarded-groups", "owners"),
        ("x_forwarded_user", "admin"),
        ("x-forwarded_user", "admin"),
        ("x_forwarded_for", "6.6.6.6"),
        ("x_real_ip", "6.6.6.6"),
    ] {
        headers.append(name, HeaderValue::from_static(value));
        headers.append(name, HeaderValue::from_static(value));
    }
    headers
}

#[test]
fn a_direct_client_cannot_name_a_user_with_any_forwarding_name() {
    let mut headers = identity();

    edge(&["10.0.0.0/8"]).apply(&mut headers, Some(address("203.0.113.9")));

    let mut names: Vec<&str> = headers.keys().map(HeaderName::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "forwarded",
            "x-forwarded-for",
            "x-forwarded-proto",
            "x-real-ip"
        ]
    );
}

#[test]
fn an_unknown_peer_cannot_name_a_user() {
    let mut headers = identity();

    edge(&["10.0.0.0/8"]).apply(&mut headers, None);

    assert!(headers.is_empty(), "{headers:?}");
}

#[test]
fn a_trusted_proxy_names_the_user_only_with_dashes() {
    let mut headers = identity();

    edge(&["10.0.0.0/8"]).apply(&mut headers, Some(address("10.1.2.3")));

    assert_eq!(value(&headers, "x-forwarded-user"), Some("admin"));
    assert_eq!(
        value(&headers, "x-forwarded-email"),
        Some("admin@example.com")
    );
    assert_eq!(value(&headers, "x-forwarded-groups"), Some("owners"));
    assert_eq!(value(&headers, "x_forwarded_user"), None);
    assert_eq!(value(&headers, "x-forwarded_user"), None);
    assert_eq!(value(&headers, "x_forwarded_for"), None);
    assert_eq!(value(&headers, "x_real_ip"), None);
}

#[test]
fn an_ordinary_name_near_a_forwarding_name_stays() {
    let mut headers = HeaderMap::new();
    headers.insert("x-forwardedness", HeaderValue::from_static("kept"));
    headers.insert("x_caller_name", HeaderValue::from_static("kept"));

    edge(&[]).apply(&mut headers, Some(address("203.0.113.9")));

    assert_eq!(value(&headers, "x-forwardedness"), Some("kept"));
    assert_eq!(value(&headers, "x_caller_name"), Some("kept"));
}
