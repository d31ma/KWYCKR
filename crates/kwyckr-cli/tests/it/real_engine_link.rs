use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::path::Path;
use std::time::Duration;

struct RealEngineLink;

impl RealEngineLink {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED_AT_START: &'static str = ", linked to kyckr ";
    const NOT_ANSWERING: &'static str = "yckr: backend not answering status";
    const SWITCHED: &'static str = "yckr: switched to kyckr ";
    const JSON: &'static str = "application/json";
    const ITEMS: &'static str = "/items";
    const ITEMS_BODY: &'static str = "\"ok\"";
    const WATCH_SECONDS: u64 = 30;

    fn backend(project: &FrontendProject, engine: &Path) -> Result<RunningProcess, Box<dyn Error>> {
        let mut backend = RunningProcess::start(project.real_kyckr(engine, &[])?)?;
        backend.ready(Self::BACKEND_READY)?;
        Ok(backend)
    }

    fn frontend(project: &FrontendProject) -> Result<(RunningProcess, String), Box<dyn Error>> {
        let mut frontend =
            RunningProcess::start(project.kwyckr("serve", &["--port", "0", "--no-watch"])?)?;
        let line = frontend.ready(Self::LINKED_AT_START)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok((frontend, address))
    }

    fn watch_for(process: &mut RunningProcess, text: &str) -> Result<String, Box<dyn Error>> {
        process.wait_for(text, Duration::from_secs(Self::WATCH_SECONDS))
    }

    fn items(address: &str) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::get(address, Self::ITEMS, Self::JSON)
    }
}

#[test]
fn a_real_kyckr_found_by_its_record_answers_a_backend_route_through_kwyckr() -> TestResult {
    let Some(engine) = FrontendProject::real_engine(
        "a_real_kyckr_found_by_its_record_answers_a_backend_route_through_kwyckr",
    )?
    else {
        return Ok(());
    };
    let project = FrontendProject::new()?;
    let _backend = RealEngineLink::backend(&project, &engine)?;
    let (mut frontend, address) = RealEngineLink::frontend(&project)?;
    let items = RealEngineLink::items(&address)?;
    let status = frontend.stop()?;
    assert_eq!(items.status, 200, "{}", items.body);
    assert!(
        items.body.contains(RealEngineLink::ITEMS_BODY),
        "{}",
        items.body
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_answers_503_while_a_real_kyckr_is_down_and_recovers_when_it_starts_again() -> TestResult {
    let Some(engine) = FrontendProject::real_engine(
        "kwyckr_answers_503_while_a_real_kyckr_is_down_and_recovers_when_it_starts_again",
    )?
    else {
        return Ok(());
    };
    let project = FrontendProject::new()?;
    let mut first = RealEngineLink::backend(&project, &engine)?;
    let (mut frontend, address) = RealEngineLink::frontend(&project)?;
    let first_status = first.stop()?;
    RealEngineLink::watch_for(&mut frontend, RealEngineLink::NOT_ANSWERING)?;
    let down_items = RealEngineLink::items(&address)?;
    let _second = RealEngineLink::backend(&project, &engine)?;
    RealEngineLink::watch_for(&mut frontend, RealEngineLink::SWITCHED)?;
    let up_items = RealEngineLink::items(&address)?;
    let status = frontend.stop()?;
    assert!(first_status.success(), "{first_status}");
    assert_eq!(down_items.status, 503, "{}", down_items.body);
    assert_eq!(up_items.status, 200, "{}", up_items.body);
    assert!(status.success(), "{status}");
    Ok(())
}
