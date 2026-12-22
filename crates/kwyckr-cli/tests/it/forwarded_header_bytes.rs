use crate::fake_backend::FakeBackend;
use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::time::Duration;

struct RawAnswer {
    status: u16,
    body: Vec<u8>,
}

struct ForwardedHeaderBytes {
    _backend: RunningProcess,
    frontend: RunningProcess,
    address: String,
}

impl ForwardedHeaderBytes {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED: &'static str = ", linked to kyckr ";
    const REFUSED_CODE: &'static [u8] = b"KW1378";
    const BAD_BYTE: u8 = 0xEB;
    const READ_SECONDS: u64 = 30;

    fn start(project: &FrontendProject) -> Result<Self, Box<dyn Error>> {
        let mut backend = RunningProcess::start(project.kyckr(&[])?)?;
        backend.ready(Self::BACKEND_READY)?;
        let mut frontend =
            RunningProcess::start(project.kwyckr("serve", &["--port", "0", "--no-watch"])?)?;
        let line = frontend.ready(Self::LINKED)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok(Self {
            _backend: backend,
            frontend,
            address,
        })
    }

    fn header(name: &str, value_start: &str) -> Vec<u8> {
        let mut line = format!("{name}: {value_start}").into_bytes();
        line.push(Self::BAD_BYTE);
        line.extend_from_slice(b"x\r\n");
        line
    }

    fn send(&mut self, extra: &[u8]) -> Result<RawAnswer, Box<dyn Error>> {
        let mut stream = TcpStream::connect(&self.address)?;
        stream.set_read_timeout(Some(Duration::from_secs(Self::READ_SECONDS)))?;
        let mut request = format!(
            "GET {} HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n",
            FakeBackend::ECHO_PATH
        )
        .into_bytes();
        request.extend_from_slice(extra);
        request.extend_from_slice(b"\r\n");
        stream.write_all(&request)?;
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer)?;
        Self::parse(&answer)
    }

    fn parse(answer: &[u8]) -> Result<RawAnswer, Box<dyn Error>> {
        let text = String::from_utf8_lossy(answer);
        let status = text
            .split_whitespace()
            .nth(1)
            .ok_or("no status line")?
            .parse()?;
        let split = answer
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .ok_or("no end of head")?;
        let body = answer.get(split + 4..).unwrap_or_default().to_vec();
        Ok(RawAnswer { status, body })
    }

    fn holds(haystack: &[u8], needle: &[u8]) -> bool {
        haystack
            .windows(needle.len())
            .any(|window| window == needle)
    }

    fn stop(mut self) -> Result<Vec<String>, Box<dyn Error>> {
        self.frontend.stop()?;
        Ok(self.frontend.all_lines())
    }

    fn refused(name: &str, value_start: &str) -> TestResult {
        let project = FrontendProject::new()?;
        let mut server = Self::start(&project)?;
        let answer = server.send(&Self::header(name, value_start))?;
        let lines = server.stop()?;
        let body = String::from_utf8_lossy(&answer.body).into_owned();
        assert_eq!(answer.status, 400, "{body}");
        assert!(Self::holds(&answer.body, Self::REFUSED_CODE), "{body}");
        assert!(body.to_lowercase().contains(&name.to_lowercase()), "{body}");
        assert!(!Self::holds(lines.join("\n").as_bytes(), &[Self::BAD_BYTE]));
        assert!(
            !lines.iter().any(|line| line.contains('\u{FFFD}')),
            "{lines:?}"
        );
        Ok(())
    }
}

#[test]
fn a_forwarded_for_value_that_is_not_text_is_refused_with_400() -> TestResult {
    ForwardedHeaderBytes::refused("X-Forwarded-For", "10.0.0.")
}

#[test]
fn a_forwarded_value_that_is_not_text_is_refused_with_400() -> TestResult {
    ForwardedHeaderBytes::refused("Forwarded", "for=10.0.0.")
}

#[test]
fn a_forwarded_proto_value_that_is_not_text_is_refused_with_400() -> TestResult {
    ForwardedHeaderBytes::refused("X-Forwarded-Proto", "http")
}

#[test]
fn an_ordinary_header_reaches_the_backend_byte_for_byte() -> TestResult {
    let project = FrontendProject::new()?;
    let mut server = ForwardedHeaderBytes::start(&project)?;
    let sent = ForwardedHeaderBytes::header("X-Caller-Name", "Zo");
    let answer = server.send(&sent)?;
    server.stop()?;
    let expected = ForwardedHeaderBytes::header("x-caller-name", "Zo");
    let body = String::from_utf8_lossy(&answer.body).into_owned();
    assert_eq!(answer.status, 200, "{body}");
    assert!(
        ForwardedHeaderBytes::holds(&answer.body, &expected[..expected.len() - 2]),
        "{body}"
    );
    Ok(())
}

#[test]
fn a_repeated_forwarded_for_with_one_bad_value_is_refused_with_400() -> TestResult {
    let project = FrontendProject::new()?;
    let mut server = ForwardedHeaderBytes::start(&project)?;
    let mut extra = b"X-Forwarded-For: 10.0.0.1\r\n".to_vec();
    extra.extend_from_slice(&ForwardedHeaderBytes::header("X-Forwarded-For", "10.0.0."));
    let answer = server.send(&extra)?;
    server.stop()?;
    let body = String::from_utf8_lossy(&answer.body).into_owned();
    assert_eq!(answer.status, 400, "{body}");
    assert!(
        ForwardedHeaderBytes::holds(&answer.body, ForwardedHeaderBytes::REFUSED_CODE),
        "{body}"
    );
    Ok(())
}

#[test]
fn a_header_name_that_is_not_a_token_is_refused_before_anything_is_forwarded() -> TestResult {
    let project = FrontendProject::new()?;
    let mut server = ForwardedHeaderBytes::start(&project)?;
    let mut extra = b"X-Cal".to_vec();
    extra.push(ForwardedHeaderBytes::BAD_BYTE);
    extra.extend_from_slice(b"ler: a\r\n");
    let answer = server.send(&extra)?;
    server.stop()?;
    assert_eq!(answer.status, 400);
    assert!(!ForwardedHeaderBytes::holds(
        &answer.body,
        b"x-yckr-backend-secret"
    ));
    Ok(())
}
