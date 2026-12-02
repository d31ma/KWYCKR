use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::net::TcpListener;
use std::time::{Duration, Instant};

struct BindCase;

impl BindCase {
    const READY_AT: &'static str = "ready at ";
    const BIND_TEXT: &'static str = "Cannot bind the ";
    const BIND_CODE: &'static str = "TY1302";
    const CONFIG: &'static str = "server/application.json";
    const BROKEN_CONFIG: &'static str = "{ \"tac\": {} }\n";
    const GOOD_CONFIG: &'static str = "{}\n";
    const PAGE_TEXT: &'static str = "Ready";
    const HTML: &'static str = "text/html";
    const EXIT_SECONDS: u64 = 30;
    const FIX_SECONDS: u64 = 120;
    const RELEASE_AFTER: Duration = Duration::from_millis(400);

    fn held_port() -> Result<(TcpListener, u16), Box<dyn Error>> {
        let held = TcpListener::bind("127.0.0.1:0")?;
        let port = held.local_addr()?.port();
        Ok((held, port))
    }

    fn preview(project: &FrontendProject, port: u16) -> Result<RunningProcess, Box<dyn Error>> {
        let port = port.to_string();
        RunningProcess::start(project.kwyckr("preview", &["--port", &port, "--no-self-restart"])?)
    }

    fn holds(lines: &[String], text: &str) -> bool {
        lines.iter().any(|line| line.contains(text))
    }

    fn page_answers(address: &str) -> bool {
        HttpAnswer::get(address, "/", Self::HTML)
            .is_ok_and(|answer| answer.body.contains(Self::PAGE_TEXT))
    }

    fn answers_within(address: &str, limit: Duration) -> bool {
        let started = Instant::now();
        while started.elapsed() < limit {
            if Self::page_answers(address) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        false
    }
}

#[test]
fn a_port_that_stays_busy_ends_preview_with_the_bind_error_and_no_problems_page() -> TestResult {
    let project = FrontendProject::new()?;
    let (_held, port) = BindCase::held_port()?;
    let mut preview = BindCase::preview(&project, port)?;
    let exited = preview
        .exit_within(Duration::from_secs(BindCase::EXIT_SECONDS))?
        .ok_or("preview did not exit on a busy port")?;
    let lines = preview.collect_for(Duration::from_millis(200));
    assert_eq!(exited.code(), Some(1), "{lines:?}");
    assert!(BindCase::holds(&lines, BindCase::BIND_TEXT), "{lines:?}");
    assert!(BindCase::holds(&lines, BindCase::BIND_CODE), "{lines:?}");
    assert!(!BindCase::holds(&lines, BindCase::READY_AT), "{lines:?}");
    Ok(())
}

#[test]
fn a_port_that_frees_up_soon_lets_preview_start_normally() -> TestResult {
    let project = FrontendProject::new()?;
    let (held, port) = BindCase::held_port()?;
    let release = std::thread::spawn(move || {
        std::thread::sleep(BindCase::RELEASE_AFTER);
        drop(held);
    });
    let mut preview = BindCase::preview(&project, port)?;
    let line = preview.ready(BindCase::READY_AT)?;
    release.join().map_err(|_| "release thread")?;
    let address = HttpAnswer::address_after(&line, BindCase::READY_AT)?;
    let page = HttpAnswer::get(&address, "/", BindCase::HTML)?;
    let exited = preview.stop()?;
    assert!(address.ends_with(&format!(":{port}")), "{address}");
    assert_eq!(page.status, 200, "{}", page.body);
    assert!(exited.success(), "{exited}");
    Ok(())
}

#[test]
fn with_port_zero_a_project_fixed_after_start_answers_at_the_first_ready_address() -> TestResult {
    let project = FrontendProject::new()?;
    project.write(BindCase::CONFIG, BindCase::BROKEN_CONFIG)?;
    let mut preview = BindCase::preview(&project, 0)?;
    let line = preview.ready(BindCase::READY_AT)?;
    let address = HttpAnswer::address_after(&line, BindCase::READY_AT)?;
    assert!(
        !BindCase::page_answers(&address),
        "the broken project served its page"
    );
    project.write(BindCase::CONFIG, BindCase::GOOD_CONFIG)?;
    let answered = BindCase::answers_within(&address, Duration::from_secs(BindCase::FIX_SECONDS));
    let exited = preview.stop()?;
    assert!(
        answered,
        "{address} never served the fixed page: {:?}",
        preview.all_lines()
    );
    assert!(exited.success(), "{exited}");
    Ok(())
}
