use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::time::Duration;

struct ServedProject {
    process: RunningProcess,
    address: String,
}

impl ServedProject {
    const READY_AT: &'static str = "ready at ";
    const PORT: &'static str = "--port";
    const ANY_PORT: &'static str = "0";
    const NO_WATCH: &'static str = "--no-watch";
    const REBUILD_WAIT: std::time::Duration = std::time::Duration::from_mins(5);
    const REBUILD_PAUSE: std::time::Duration = std::time::Duration::from_millis(500);
    const HTML: &'static str = "text/html";
    const PAGE: &'static str = "/";
    const PAGE_SOURCE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/test/view1/view.html";
    const PUBLISHED: &'static str = "dist/web/index.html";
    const FRESH_VIEW: &'static str = "<main>Fresh preview behavior</main>";
    const FRESH: &'static str = "Fresh preview behavior";
    const UNPUBLISHED: &'static str = "Unpublished source";
    const UNPUBLISHED_PAGE: &'static str =
        "<main>Unpublished source must not replace production</main>";
    const UNCOMPILED_VIEW: &'static str =
        "<main>This source must not be compiled by serve --no-bundle</main>";
    const ALLOW_UNTESTED: &'static str = "--allow-untested";
    const UNREACHABLE_BACKEND: &'static str = "http://127.0.0.1:9";
    const KEY_MODE: u32 = 0o600;
    const EXIT_SECONDS: u64 = 600;
    const OK: u16 = 200;
    const GET: &'static str = "GET";

    fn start(
        project: &FrontendProject,
        subcommand: &str,
        arguments: &[&str],
    ) -> Result<Self, Box<dyn Error>> {
        Self::start_command(project.kwyckr(subcommand, arguments)?)
    }

    fn start_command(command: std::process::Command) -> Result<Self, Box<dyn Error>> {
        let mut process = RunningProcess::start(command)?;
        let line = process.ready(Self::READY_AT)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok(Self { process, address })
    }

    fn serve(project: &FrontendProject, extra: &[&str]) -> Result<Self, Box<dyn Error>> {
        let mut arguments = vec![Self::PORT, Self::ANY_PORT, Self::NO_WATCH];
        arguments.extend_from_slice(extra);
        Self::start(project, "serve", &arguments)
    }

    fn preview(project: &FrontendProject) -> Result<Self, Box<dyn Error>> {
        let command = project.kwyckr(
            "preview",
            &[
                Self::PORT,
                Self::ANY_PORT,
                "--no-self-restart",
                Self::ALLOW_UNTESTED,
            ],
        )?;
        Self::start_command(command)
    }

    fn production(project: &FrontendProject) -> Result<Self, Box<dyn Error>> {
        let key = project.key_file(FrontendProject::VALID_KEY, Self::KEY_MODE)?;
        let key_text = key.to_string_lossy().into_owned();
        Self::start(
            project,
            "start",
            &[
                Self::PORT,
                Self::ANY_PORT,
                "--backend",
                Self::UNREACHABLE_BACKEND,
                "--key-file",
                key_text.as_str(),
            ],
        )
    }

    fn bundle(project: &FrontendProject) -> TestResult {
        let mut process = RunningProcess::start(project.kwyckr("bundle", &[])?)?;
        let status = process
            .exit_within(Duration::from_secs(Self::EXIT_SECONDS))?
            .ok_or("kwyckr bundle did not exit")?;
        let lines = process.all_lines();
        assert!(status.success(), "{lines:?}");
        Ok(())
    }

    fn page(&self) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::get(&self.address, Self::PAGE, Self::HTML)
    }

    fn answer(&self, method: &str, path: &str) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::send(&self.address, method, path, Self::HTML)
    }

    fn published_after(project: &FrontendProject, earlier: &str) -> Result<String, Box<dyn Error>> {
        let started = std::time::Instant::now();
        let mut latest = Self::published(project)?;
        while latest == earlier && started.elapsed() < Self::REBUILD_WAIT {
            std::thread::sleep(Self::REBUILD_PAUSE);
            latest = Self::published(project)?;
        }
        Ok(latest)
    }

    fn published(project: &FrontendProject) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(
            project.root()?.join(Self::PUBLISHED),
        )?)
    }
}

#[test]
fn serve_no_bundle_uses_the_existing_web_bundle_without_recompiling_sources() -> TestResult {
    let project = FrontendProject::new()?;
    ServedProject::bundle(&project)?;
    let published = ServedProject::published(&project)?;
    project.write(ServedProject::PAGE_SOURCE, "<test-view2 />")?;
    project.write(
        "client/components/test/view2/view.html",
        ServedProject::UNCOMPILED_VIEW,
    )?;
    let mut served = ServedProject::serve(&project, &["--no-bundle"])?;
    let page = served.page()?;
    let status = served.process.stop()?;
    assert_eq!(page.status, ServedProject::OK, "{}", page.body);
    assert!(page.body.contains(&published), "{}", page.body);
    assert_eq!(ServedProject::published(&project)?, published);
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn serve_ignores_the_old_skip_bundle_variable_and_compiles_sources() -> TestResult {
    let project = FrontendProject::new()?;
    ServedProject::bundle(&project)?;
    let published = ServedProject::published(&project)?;
    project.write(ServedProject::PAGE_SOURCE, "<test-view2 />")?;
    project.write(
        "client/components/test/view2/view.html",
        ServedProject::UNCOMPILED_VIEW,
    )?;
    let arguments = [
        ServedProject::PORT,
        ServedProject::ANY_PORT,
        ServedProject::NO_WATCH,
    ];
    let mut command = project.kwyckr("serve", &arguments)?;
    command.env("YON_SKIP_BUNDLE", "1");
    let mut served = ServedProject::start_command(command)?;
    let rebuilt = ServedProject::published_after(&project, &published)?;
    let status = served.process.stop()?;
    assert_ne!(rebuilt, published);
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_development_server_answers_a_page_with_defensive_headers() -> TestResult {
    let project = FrontendProject::new()?;
    let mut served = ServedProject::serve(&project, &[])?;
    let page = served.page()?;
    let status = served.process.stop()?;
    assert_eq!(page.status, ServedProject::OK, "{}", page.body);
    assert!(
        page.head.contains("x-content-type-options: nosniff"),
        "{}",
        page.head
    );
    assert!(
        page.head.contains("content-security-policy:"),
        "{}",
        page.head
    );
    assert!(page.head.contains("'wasm-unsafe-eval'"), "{}", page.head);
    assert!(page.head.contains("'sha256-"), "{}", page.head);
    assert!(
        !page.body.contains("inline-speculation-rules"),
        "{}",
        page.body
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_development_server_answers_head_without_a_body() -> TestResult {
    let project = FrontendProject::new()?;
    let mut served = ServedProject::serve(&project, &[])?;
    let head = served.answer("HEAD", ServedProject::PAGE)?;
    let status = served.process.stop()?;
    assert_eq!(head.status, ServedProject::OK, "{}", head.head);
    assert!(head.body.is_empty(), "{}", head.body);
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_development_server_answers_a_missing_page_with_not_found() -> TestResult {
    let project = FrontendProject::new()?;
    let mut served = ServedProject::serve(&project, &[])?;
    let missing = served.answer(ServedProject::GET, "/missing")?;
    let status = served.process.stop()?;
    assert_eq!(missing.status, 404, "{}", missing.body);
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_development_server_serves_nothing_outside_its_output() -> TestResult {
    let project = FrontendProject::new()?;
    let mut served = ServedProject::serve(&project, &[])?;
    let traversal = served.answer(ServedProject::GET, "/../Cargo.toml")?;
    let status = served.process.stop()?;
    assert_ne!(traversal.status, ServedProject::OK, "{}", traversal.body);
    assert!(
        !traversal.body.contains("[workspace]"),
        "{}",
        traversal.body
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn serving_on_a_host_that_is_not_loopback_needs_explicit_permission() -> TestResult {
    let project = FrontendProject::new()?;
    let refused = project.kwyckr("dev", &["--host", "0.0.0.0"])?.output()?;
    let message = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success(), "{message}");
    assert!(message.contains("KW1301"), "{message}");
    Ok(())
}

#[test]
fn preview_builds_a_fresh_bundle_from_the_current_sources() -> TestResult {
    let project = FrontendProject::new()?;
    project.write(ServedProject::VIEW, ServedProject::FRESH_VIEW)?;
    let mut previewed = ServedProject::preview(&project)?;
    let page = previewed.page()?;
    let status = previewed.process.stop()?;
    assert!(page.body.contains(ServedProject::FRESH), "{}", page.body);
    assert!(project.root()?.join(ServedProject::PUBLISHED).is_file());
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn start_serves_the_published_bundle_and_not_the_changed_sources() -> TestResult {
    let project = FrontendProject::new()?;
    project.write(ServedProject::VIEW, ServedProject::FRESH_VIEW)?;
    let mut previewed = ServedProject::preview(&project)?;
    let preview_status = previewed.process.stop()?;
    project.write(ServedProject::PAGE_SOURCE, ServedProject::UNPUBLISHED_PAGE)?;
    let mut started = ServedProject::production(&project)?;
    let page = started.page()?;
    let status = started.process.stop()?;
    assert!(preview_status.success(), "{preview_status}");
    assert!(page.body.contains(ServedProject::FRESH), "{}", page.body);
    assert!(
        !page.body.contains(ServedProject::UNPUBLISHED),
        "{}",
        page.body
    );
    assert!(project.root()?.join(ServedProject::PUBLISHED).is_file());
    assert!(status.success(), "{status}");
    Ok(())
}
