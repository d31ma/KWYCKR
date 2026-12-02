#![allow(clippy::expect_used)]
use super::{BindRefusal, ListenerRetry};
use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

struct RetryCase;

impl RetryCase {
    const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const SERVER: &'static str = "test server";
    const RELEASE_AFTER: Duration = Duration::from_millis(400);

    fn held_port() -> (std::net::TcpListener, u16) {
        let held = std::net::TcpListener::bind((Self::LOOPBACK, 0)).expect("hold a port");
        let port = held.local_addr().expect("held address").port();
        (held, port)
    }

    fn all_waits() -> Duration {
        ListenerRetry::WAIT * (ListenerRetry::ATTEMPTS - 1)
    }
}

#[tokio::test]
async fn a_port_that_stays_busy_is_refused_after_every_attempt() {
    let (_held, port) = RetryCase::held_port();
    let started = Instant::now();
    let refused = ListenerRetry::bind(RetryCase::LOOPBACK, port, RetryCase::SERVER)
        .await
        .expect_err("a busy port is refused");
    assert!(BindRefusal::is(&refused), "{refused}");
    assert!(
        started.elapsed() >= RetryCase::all_waits(),
        "{:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn a_port_that_frees_up_within_the_retries_is_bound() {
    let (held, port) = RetryCase::held_port();
    let release = std::thread::spawn(move || {
        std::thread::sleep(RetryCase::RELEASE_AFTER);
        drop(held);
    });
    let (_listener, address) = ListenerRetry::bind(RetryCase::LOOPBACK, port, RetryCase::SERVER)
        .await
        .expect("the port is bound once it is free");
    release.join().expect("release thread");
    assert_eq!(address.port(), port);
}

#[tokio::test]
async fn port_zero_binds_at_once_without_retries() {
    let started = Instant::now();
    let (_listener, address) = ListenerRetry::bind(RetryCase::LOOPBACK, 0, RetryCase::SERVER)
        .await
        .expect("an ephemeral port");
    assert_ne!(address.port(), 0);
    assert!(
        started.elapsed() < ListenerRetry::WAIT,
        "{:?}",
        started.elapsed()
    );
}
