use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::time::{Duration, Instant};

struct ResilientPreview {
    process: RunningProcess,
    address: String,
}

impl ResilientPreview {
    const WAIT: Duration = Duration::from_mins(1);
    const READY_AT: &'static str = "preview ready at ";
    const CONFIG: &'static str = "server/application.json";
    const COMPONENT: &'static str = "client/components/test/view1/view.html";
    const BROKEN_CONFIG: &'static str = "{ \"tac\": {} }\n";
    const GOOD_CONFIG: &'static str = "{}\n";
    const FIRST_VIEW: &'static str = "<main aria-label=\"Resilient\"><h1>First</h1></main>";
    const SECOND_VIEW: &'static str = "<main aria-label=\"Resilient\"><h1>Second</h1></main>";
    const BROKEN_VIEW: &'static str = "<main><logic :else>orphan</logic></main>";
    const BROKEN_PLACE: &'static str = "client/components/test/view1/view.html:1:7";
    const DIAGNOSTICS: &'static str = "/.tachyon/diagnostics";
    const NO_DIAGNOSTICS: &'static str = "[]";
    const CONFIG_CODE: &'static str = "YC2010";
    const PAGE: &'static str = "/";
    const HTML: &'static str = "text/html";
    const JSON: &'static str = "application/json";
    const FIRST: &'static str = "First";
    const SECOND: &'static str = "Second";
    const ERROR_TITLE: &'static str = "cannot start this project";
    const UNAVAILABLE: u16 = 503;

    fn project(config: &str) -> Result<FrontendProject, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        project.write(Self::COMPONENT, Self::FIRST_VIEW)?;
        project.write(Self::CONFIG, config)?;
        Ok(project)
    }

    fn start(project: &FrontendProject) -> Result<Self, Box<dyn Error>> {
        let command = project.kwyckr(
            "preview",
            &["--port", "0", "--no-self-restart", "--allow-untested"],
        )?;
        let mut process = RunningProcess::start(command)?;
        let line = process.ready(Self::READY_AT)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok(Self { process, address })
    }

    fn page(&self) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::get(&self.address, Self::PAGE, Self::HTML)
    }

    fn page_text(&self) -> String {
        self.page().map(|answer| answer.body).unwrap_or_default()
    }

    fn diagnostics(&self) -> String {
        HttpAnswer::get(&self.address, Self::DIAGNOSTICS, Self::JSON)
            .map(|answer| answer.body)
            .unwrap_or_default()
    }

    fn wait_for_page(&self, expected: &str) -> Result<String, Box<dyn Error>> {
        Self::wait_until(|| self.page_text(), |body| body.contains(expected))
    }

    fn wait_for_diagnostics(&self, expected: &str) -> Result<String, Box<dyn Error>> {
        Self::wait_until(|| self.diagnostics(), |body| body.contains(expected))
    }

    fn wait_for_no_diagnostics(&self) -> Result<String, Box<dyn Error>> {
        Self::wait_until(
            || self.diagnostics(),
            |body| body.trim() == Self::NO_DIAGNOSTICS,
        )
    }

    fn wait_until(
        read: impl Fn() -> String,
        done: impl Fn(&str) -> bool,
    ) -> Result<String, Box<dyn Error>> {
        let deadline = Instant::now() + Self::WAIT;
        let mut last = read();
        while !done(&last) {
            if Instant::now() >= deadline {
                return Err(format!("the preview never gave the expected answer: {last}").into());
            }
            std::thread::sleep(Duration::from_millis(250));
            last = read();
        }
        Ok(last)
    }

    fn is_running(&mut self) -> Result<bool, Box<dyn Error>> {
        Ok(self
            .process
            .exit_within(Duration::from_millis(100))?
            .is_none())
    }
}

#[test]
fn a_broken_config_after_start_keeps_the_last_good_site_and_shows_the_problem() -> TestResult {
    let project = ResilientPreview::project(ResilientPreview::GOOD_CONFIG)?;
    let mut preview = ResilientPreview::start(&project)?;
    preview.wait_for_page(ResilientPreview::FIRST)?;

    project.write(ResilientPreview::CONFIG, ResilientPreview::BROKEN_CONFIG)?;
    let shown = preview.wait_for_diagnostics("\"code\":\"YC2010\"")?;
    assert!(shown.contains("configure Yon only"), "{shown}");
    preview
        .process
        .wait_for(ResilientPreview::CONFIG_CODE, ResilientPreview::WAIT)?;
    assert!(
        preview.page_text().contains(ResilientPreview::FIRST),
        "the last good site is gone"
    );

    project.write(ResilientPreview::CONFIG, ResilientPreview::GOOD_CONFIG)?;
    preview.wait_for_no_diagnostics()?;
    project.write(ResilientPreview::COMPONENT, ResilientPreview::BROKEN_VIEW)?;
    let refused = preview.wait_for_diagnostics("\"code\":\"KW")?;
    assert!(
        refused.contains(ResilientPreview::BROKEN_PLACE),
        "{refused}"
    );
    preview
        .process
        .wait_for(ResilientPreview::BROKEN_PLACE, ResilientPreview::WAIT)?;
    assert!(
        preview.page_text().contains(ResilientPreview::FIRST),
        "a failed build replaced the site"
    );

    project.write(ResilientPreview::COMPONENT, ResilientPreview::SECOND_VIEW)?;
    preview.wait_for_page(ResilientPreview::SECOND)?;
    preview.wait_for_no_diagnostics()?;
    assert!(preview.is_running()?);
    Ok(())
}

#[test]
fn a_broken_project_at_start_serves_an_error_page_until_it_is_fixed() -> TestResult {
    let project = ResilientPreview::project(ResilientPreview::BROKEN_CONFIG)?;
    let mut preview = ResilientPreview::start(&project)?;
    let page = preview.wait_for_page(ResilientPreview::ERROR_TITLE)?;
    let answer = preview.page()?;
    assert_eq!(
        answer.status,
        ResilientPreview::UNAVAILABLE,
        "{}",
        answer.body
    );
    assert!(page.contains(ResilientPreview::CONFIG_CODE), "{page}");
    assert!(page.contains("/.tachyon/live-reload.js"), "{page}");
    assert!(page.contains("prefers-color-scheme: dark"), "{page}");
    assert!(page.contains("white-space: pre-wrap"), "{page}");
    let shown = preview.diagnostics();
    assert!(shown.contains("\"code\":\"YC"), "{shown}");
    assert!(preview.is_running()?);

    project.write(ResilientPreview::CONFIG, ResilientPreview::GOOD_CONFIG)?;
    preview.wait_for_page(ResilientPreview::FIRST)?;
    assert!(preview.is_running()?);
    Ok(())
}
