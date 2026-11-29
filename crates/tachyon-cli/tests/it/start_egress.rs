#![allow(clippy::expect_used)]

use crate::probe_project::ProbeProject;
use crate::running_ty::RunningTy;
use crate::windows_egress::WindowsEgress;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

struct EgressProbe;

impl EgressProbe {
    const REACHED: &'static str = "reached-the-undeclared-loopback-service";
    const NODE_ENV: &'static str = "NODE_ENV";

    fn undeclared_service() -> (u16, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("service");
        let port = listener.local_addr().expect("address").port();
        let connections = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&connections);
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                counted.fetch_add(1, Ordering::SeqCst);
                Self::answer_reached(stream);
            }
        });
        (port, connections)
    }

    fn answer_reached(mut stream: TcpStream) {
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            Self::REACHED.len(),
            Self::REACHED
        );
        let _written = stream.write_all(answer.as_bytes());
    }

    fn answer_through(
        arguments: &[&str],
        environment: &[(&str, Option<&str>)],
        root: &std::path::Path,
        target_port: u16,
    ) -> String {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.args(arguments).arg(root).args(["--port", "0"]);
        WindowsEgress::proxied_where_unconfinable(&mut command);
        let mut running = RunningTy::spawn_with(&mut command, environment);
        Self::ask(running.ready_port(), target_port)
    }

    fn ask(port: u16, target_port: u16) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        let _timeout = stream.set_read_timeout(Some(Duration::from_mins(1)));
        let request = format!(
            "GET /probe?target=http://127.0.0.1:{target_port}/ HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).expect("write");
        let mut answer = String::new();
        let _read = stream.read_to_string(&mut answer);
        answer
    }

    fn assert_guarded(arguments: &[&str], environment: &[(&str, Option<&str>)], bundled: bool) {
        let root = if bundled {
            ProbeProject::bundled()
        } else {
            ProbeProject::create()
        };
        let (target_port, connections) = Self::undeclared_service();
        let answer = Self::answer_through(arguments, environment, root.path(), target_port);
        assert!(answer.starts_with("HTTP/1.1 200 OK"), "{answer}");
        assert!(!answer.contains(Self::REACHED), "{answer}");
        assert_eq!(connections.load(Ordering::SeqCst), 0, "{answer}");
    }
}

#[test]
fn a_ty_start_handler_cannot_reach_an_undeclared_host() {
    EgressProbe::assert_guarded(&["start"], &[], true);
}

#[test]
fn a_ty_serve_handler_cannot_reach_an_undeclared_host_as_today() {
    EgressProbe::assert_guarded(&["serve", "--no-watch"], &[], false);
}

#[test]
fn a_production_ty_serve_handler_cannot_reach_an_undeclared_host() {
    EgressProbe::assert_guarded(
        &["serve"],
        &[(EgressProbe::NODE_ENV, Some("production"))],
        true,
    );
}

#[test]
fn a_ty_serve_handler_without_node_env_cannot_reach_an_undeclared_host() {
    EgressProbe::assert_guarded(
        &["serve", "--no-watch"],
        &[(EgressProbe::NODE_ENV, None)],
        false,
    );
}
