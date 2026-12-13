use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::path::Path;
use std::time::Duration;

struct BackendDown;

impl BackendDown {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED_AT_START: &'static str = ", linked to kyckr ";
    const NOT_ANSWERING: &'static str = "yckr: backend not answering status";
    const SWITCHED: &'static str = "yckr: switched to kyckr ";
    const NO_BACKEND_LINKED: &'static str = "No backend is linked to this frontend.\n";
    const PAGE_TYPE: &'static str = "content-type: text/html";
    const JSON: &'static str = "application/json";
    const HTML: &'static str = "text/html";
    const ITEMS: &'static str = "/items";
    const PAGE: &'static str = "/";
    const WATCH_SECONDS: u64 = 30;

    fn backend(project: &FrontendProject) -> Result<RunningProcess, Box<dyn Error>> {
        let mut backend = RunningProcess::start(project.kyckr(&[])?)?;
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

    fn page(address: &str) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::get(address, Self::PAGE, Self::HTML)
    }

    fn items(address: &str) -> Result<HttpAnswer, Box<dyn Error>> {
        HttpAnswer::get(address, Self::ITEMS, Self::JSON)
    }

    fn is_page(answer: &HttpAnswer) -> bool {
        answer.head.to_ascii_lowercase().contains(Self::PAGE_TYPE)
    }

    fn missing_body(root: &Path) -> String {
        format!(
            "{}The backend is not answering. Under yckr --kw --k it starts again by itself, so try again in a moment. If you started it yourself, start it again: yckr --k serve {}\n",
            Self::NO_BACKEND_LINKED,
            root.display()
        )
    }
}

#[test]
fn kwyckr_serve_keeps_pages_and_answers_503_while_its_backend_is_down() -> TestResult {
    let project = FrontendProject::new()?;
    let root = project.root()?;
    let mut first = BackendDown::backend(&project)?;
    let (mut frontend, address) = BackendDown::frontend(&project)?;
    let first_status = first.stop()?;
    BackendDown::watch_for(&mut frontend, BackendDown::NOT_ANSWERING)?;
    let down_page = BackendDown::page(&address)?;
    let down_items = BackendDown::items(&address)?;
    let _second = BackendDown::backend(&project)?;
    BackendDown::watch_for(&mut frontend, BackendDown::SWITCHED)?;
    let up_page = BackendDown::page(&address)?;
    let up_items = BackendDown::items(&address)?;
    let status = frontend.stop()?;
    assert!(first_status.success(), "{first_status}");
    assert_eq!(down_page.status, 200, "{}", down_page.body);
    assert!(BackendDown::is_page(&down_page), "{}", down_page.head);
    assert_eq!(down_items.status, 503, "{}", down_items.body);
    assert_eq!(down_items.body, BackendDown::missing_body(&root));
    assert_eq!(up_page.status, 200, "{}", up_page.body);
    assert_eq!(up_items.status, 200, "{}", up_items.body);
    assert!(status.success(), "{status}");
    Ok(())
}
