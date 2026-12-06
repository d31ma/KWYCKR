#![allow(clippy::expect_used)]
use super::{BindRefusal, ServerListener};
use crate::Failure;
use crate::KwyckrCode;
use std::net::{IpAddr, Ipv4Addr};
use yckr_core::failure::diagnostic;

struct RefusalCase;

impl RefusalCase {
    const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const RENDEZVOUS: &'static str =
        "The rendezvous folder cannot be used: No such file or directory (os error 2)";
    const CONTROL: &'static str =
        "kwyckr serve --control takes only stdio; 192.0.2.1:9 is not supported.";
    const OTHER_CODE: u16 = 1303;

    fn failure(code: u16, message: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(code),
            String::from(message),
            None,
            None,
        ))
    }
}

#[tokio::test]
async fn a_server_listener_bind_failure_is_a_bind_refusal() {
    let held = std::net::TcpListener::bind((RefusalCase::LOOPBACK, 0)).expect("hold a port");
    let port = held.local_addr().expect("held address").port();
    let refused = ServerListener::bind(RefusalCase::LOOPBACK, port, "test server")
        .await
        .expect_err("the held port is refused");
    assert!(BindRefusal::is(&refused), "{refused}");
}

#[test]
fn the_rendezvous_folder_failure_is_not_a_bind_refusal() {
    let failure = RefusalCase::failure(BindRefusal::CODE, RefusalCase::RENDEZVOUS);
    assert!(!BindRefusal::is(&failure));
}

#[test]
fn the_control_value_failure_is_not_a_bind_refusal() {
    let failure = RefusalCase::failure(BindRefusal::CODE, RefusalCase::CONTROL);
    assert!(!BindRefusal::is(&failure));
}

#[test]
fn the_bind_text_under_another_code_is_not_a_bind_refusal() {
    let text = format!("{}server to 127.0.0.1:1: in use", BindRefusal::TEXT);
    let failure = RefusalCase::failure(RefusalCase::OTHER_CODE, &text);
    assert!(!BindRefusal::is(&failure));
}
