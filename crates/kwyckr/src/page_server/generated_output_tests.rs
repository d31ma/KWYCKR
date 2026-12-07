#![allow(clippy::expect_used)]

use super::BackendLink;
use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use std::path::Path;

struct HandlerSite;

impl HandlerSite {
    const PAGE: &'static str = "client/pages/tac.html";
    const PAGE_TAG: &'static str = "<test-view1 />";
    const VIEW_PATH: &'static str = "client/components/test/view1/tac.html";
    const VIEW: &'static str = "<main aria-label=\"Home\"><h1>Home</h1></main>";
    const HOME_TEXT: &'static str = "Home";
    const CONTROLLER_PATH: &'static str = "server/controllers/ItemsController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/items/{id}')\n@Public\nexport class ItemsController {\n  @GetRoute\n  get(@FromPath id, request) {\n    return { id, method: request.method }\n  }\n  @PostRoute\n  async post(@FromPath id, request) {\n    return { created: id, body: await request.text() }\n  }\n}\n";
    const HOST: &'static str = "127.0.0.1";
    const HOME: &'static str = "/";

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        TestSite::write(root.path(), Self::PAGE, Self::PAGE_TAG);
        TestSite::write(root.path(), Self::VIEW_PATH, Self::VIEW);
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        root
    }

    async fn ask_linked(root: &Path, link: BackendLink, path: &str) -> String {
        let (port, stop) = RecordingBackend::serve_site(root, false, link).await;
        let answer = TestSite::ask(port, path, Self::HOST, "").await;
        let _stopped = stop.send(());
        answer
    }
}

struct PagesOnlySite;

impl PagesOnlySite {
    const FILES: [(&'static str, &'static str); 7] = [
        ("client/pages/tac.html", "<page-only />"),
        (
            "client/components/page/only/tac.html",
            "<main aria-label=\"Only\"><h1>Only</h1></main>",
        ),
        (
            "client/pages/docs/tac.html",
            "<docs-index hydrate=\"load\" />",
        ),
        (
            "client/components/docs/index/tac.html",
            "<main><h1>Documentation index</h1><p>{documentsIndex.marker}</p></main>",
        ),
        (
            "client/services/DocumentsIndexService.js",
            "@Service()\nexport default class DocumentsIndexService { marker = 'STATIC_CLIENT_ASSET' }\n",
        ),
        ("client/pages/docs/_topic/tac.html", "<docs-topic />"),
        (
            "client/components/docs/topic/tac.html",
            "<main><h1>Dynamic documentation template</h1></main>",
        ),
    ];
    const ONLY_TEXT: &'static str = "Only";
    const TEMPLATE_TEXT: &'static str = "Dynamic documentation template";
    const SERVICE_TEXT: &'static str = "STATIC_CLIENT_ASSET";
    const DYNAMIC_PAGE: &'static str = "/docs/routing";
    const SERVICE_ASSET: &'static str = "/.tachyon/services/DocumentsIndexService.js";

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, contents) in Self::FILES {
            TestSite::write(root.path(), relative, contents);
        }
        root
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_with_handlers_serves_its_page_text() {
    let root = HandlerSite::create();
    let link = RecordingBackend::start(RecordingBackend::echo()).await;
    let answer = HandlerSite::ask_linked(root.path(), link, HandlerSite::HOME).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(HandlerSite::HOME_TEXT), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_without_handlers_still_serves_generated_output() {
    let root = PagesOnlySite::create();
    let server = TestSite::bind(root.path(), &TestSite::options(false))
        .await
        .expect("frontend");
    let port = server.address().port();
    let stop = TestSite::serve(server);
    let index = TestSite::ask(port, HandlerSite::HOME, HandlerSite::HOST, "").await;
    let dynamic = TestSite::ask(port, PagesOnlySite::DYNAMIC_PAGE, HandlerSite::HOST, "").await;
    let service = TestSite::ask(port, PagesOnlySite::SERVICE_ASSET, HandlerSite::HOST, "").await;
    let _stopped = stop.send(());
    assert_eq!(TestSite::status(&index), RecordingBackend::OK, "{index}");
    assert!(index.contains(PagesOnlySite::ONLY_TEXT), "{index}");
    assert_eq!(
        TestSite::status(&dynamic),
        RecordingBackend::OK,
        "{dynamic}"
    );
    assert!(dynamic.contains(PagesOnlySite::TEMPLATE_TEXT), "{dynamic}");
    assert_eq!(
        TestSite::status(&service),
        RecordingBackend::OK,
        "{service}"
    );
    assert!(service.contains(PagesOnlySite::SERVICE_TEXT), "{service}");
    assert!(!service.contains(PagesOnlySite::TEMPLATE_TEXT), "{service}");
}
