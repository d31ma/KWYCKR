#![allow(clippy::expect_used)]

use crate::project::ProjectDiscovery;

use std::fs;

use std::path::Path;

use tempfile::TempDir;

struct Sources;

impl Sources {
    const PYTHON_NO_CONTENT: &str = "class Handler:\n    @staticmethod\n    def POST(request):\n        return {'status': 204, 'headers': {}, 'body': ''}\n";
}

fn write_file(root: &Path, relative: &str, contents: impl AsRef<[u8]>) {
    let path = root.join(relative);
    let parent = path.parent().expect("parent");
    fs::create_dir_all(parent).expect("directory");
    fs::write(&path, contents).expect("source");
}

fn project_with_home_page(view: &str) -> TempDir {
    let root = tempfile::tempdir().expect("project");
    write_file(root.path(), "client/pages/tac.html", view);
    root
}

#[test]
fn middleware_and_worker_schedules_share_one_ordered_owned_snapshot() {
    let root = project_with_home_page("<main>Page</main>");
    write_file(
        root.path(),
        "middleware.py",
        "class Middleware:\n    @staticmethod\n    def before(request):\n        return {'status': 204, 'headers': {}, 'body': ''}\n",
    );
    write_file(
        root.path(),
        "server/workers/zeta.py",
        Sources::PYTHON_NO_CONTENT,
    );
    write_file(
        root.path(),
        "server/workers/alpha.py",
        Sources::PYTHON_NO_CONTENT,
    );
    write_file(
        root.path(),
        ".tachyonrc",
        r#"{"workers":{"server/workers/zeta.py":{"every_seconds":20},"server/workers/alpha.py":{"every_seconds":10}}}"#,
    );

    let project = ProjectDiscovery::discover(root.path()).expect("discovery");
    let schedules = project
        .workers()
        .iter()
        .map(|worker| (worker.relative(), worker.every_seconds()))
        .collect::<Vec<_>>();
    assert_eq!(
        schedules,
        [
            ("server/workers/alpha.py", 10),
            ("server/workers/zeta.py", 20),
        ]
    );
    let prepared =
        kyckr::test_support::handler::PreparedProject::prepare(project.clone()).expect("prepared");
    let execution_root = prepared.middleware().expect("middleware").execution_root();
    assert!(
        project
            .workers()
            .iter()
            .all(|worker| prepared.source(worker.source()).execution_root() == execution_root)
    );
    let sources = project
        .invocation_sources()
        .map(|source| source.relative_path())
        .collect::<Vec<_>>();
    assert_eq!(
        sources,
        [
            "middleware.py",
            "server/workers/alpha.py",
            "server/workers/zeta.py",
        ]
    );
    assert_eq!(execution_root, project.snapshot_root());
}

#[cfg(unix)]
#[tokio::test]
async fn opened_project_discovery_and_execution_ignore_planted_views_and_routes() {
    use crate::{HandlerCancellation, HandlerSupervisor, HandlerSupervisorOptions};
    use cap_std::ambient_authority;
    use cap_std::fs::Dir;
    use std::os::unix::fs::symlink;
    use tachyon_contracts::{HandlerRequest, HttpMethod};

    let workspace = tempfile::tempdir().expect("workspace");
    let root = workspace.path().join("project");
    for (relative, contents) in [
        ("client/pages/owned/tac.html", "<main>owned-view</main>"),
        (
            "server/controllers/OwnedController.py",
            "@request_route(\"/owned\")\n@public\nclass OwnedController:\n    @get_route\n    def get_owned(self):\n        return {'origin': 'owned-py'}\n",
        ),
        (
            "server/controllers/OwnedWriteController.js",
            "@RequestRoute(\"/owned\")\n@Public\nclass OwnedWriteController {\n  @PostRoute\n  postOwned() { return { origin: 'owned-js' } }\n}\n",
        ),
    ] {
        write_file(&root, relative, contents);
    }
    let canonical = fs::canonicalize(&root).expect("canonical root");
    let opened = Dir::open_ambient_dir(&canonical, ambient_authority()).expect("project handle");

    let retained = workspace.path().join("retained-project");
    fs::rename(&root, &retained).expect("move authored root after opening");
    let planted = tempfile::tempdir().expect("planted root");
    for (relative, contents) in [
        (
            "client/pages/canary/tac.html",
            "<main>external-canary-view</main>",
        ),
        (
            "server/controllers/CanaryController.py",
            "@request_route(\"/canary\")\n@public\nclass CanaryController:\n    @get_route\n    def get_canary(self):\n        return {}\n",
        ),
        (
            "server/controllers/OwnedController.py",
            "@request_route(\"/owned\")\n@public\nclass OwnedController:\n    @get_route\n    def get_owned(self):\n        return {'origin': 'planted-py'}\n",
        ),
        (
            "server/controllers/OwnedWriteController.js",
            "@RequestRoute(\"/owned\")\n@Public\nclass OwnedWriteController {\n  @PostRoute\n  postOwned() { return { origin: 'planted-js' } }\n}\n",
        ),
    ] {
        write_file(planted.path(), relative, contents);
    }
    symlink(planted.path(), &root).expect("replace ambient project root");

    let project = ProjectDiscovery::discover_opened(canonical, &opened, None).expect("snapshot");
    let prepared =
        kyckr::test_support::handler::PreparedProject::prepare(project.clone()).expect("prepared");
    let routes = project.route_graph().routes();
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].route(), "/owned");
    assert_eq!(
        routes[0].view_bytes(),
        Some(b"<main>owned-view</main>".as_slice())
    );
    assert_eq!(routes[0].handlers().len(), 2);
    let supervisor =
        HandlerSupervisor::new(HandlerSupervisorOptions::default()).expect("supervisor");
    for handler in routes[0].handlers() {
        let method = if handler.language() == crate::handler_declaration::HandlerLanguage::Python {
            HttpMethod::Get
        } else {
            HttpMethod::Post
        };
        let request = HandlerRequest::route(
            format!("project_snapshot_{}", handler.language().name()),
            "/owned",
            method,
        );
        let response = supervisor
            .invoke(
                prepared.source(handler.source()),
                &request,
                &HandlerCancellation::default(),
            )
            .await
            .expect("owned snapshot response");
        let body = response.body.expect("response body").data;
        assert!(body.contains("owned-"), "{body}");
        assert!(!body.contains("planted"), "{body}");
    }
    let rendered = format!("{project:?}");
    assert!(!rendered.contains("canary"), "planted project was observed");
}

#[test]
fn controller_routes_and_pages_are_manifested_canonically() {
    let root = tempfile::tempdir().expect("project");
    for (relative, contents) in [
        (
            "server/controllers/ApiController.py",
            "@request_route(\"/api\")\n@public\nclass ApiController:\n    @get_route\n    def get_api(self):\n        return {}\n",
        ),
        ("client/pages/products/tac.html", "<main>Products</main>"),
        (
            "server/controllers/ProductsController.py",
            "@request_route(\"/products\")\n@public\nclass ProductsController:\n    @get_route\n    def get_products(self):\n        return []\n",
        ),
        (
            "server/controllers/ProductsWriteController.js",
            "@RequestRoute(\"/products\")\n@Public\nclass ProductsWriteController {\n  @PostRoute\n  postProduct() { return {} }\n}\n",
        ),
    ] {
        write_file(root.path(), relative, contents);
    }

    let project = ProjectDiscovery::discover(root.path()).expect("discovery");
    let routes = project.route_graph().routes();
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0].route(), "/api");
    assert!(routes[0].source_path().is_none());
    assert_eq!(routes[0].handlers().len(), 1);
    assert_eq!(routes[1].route(), "/products");
    assert_eq!(routes[1].handlers().len(), 2);
    assert_eq!(
        routes[1].handlers()[0].source_path(),
        "server/controllers/ProductsController.py"
    );
    assert_eq!(
        routes[1].handlers()[1].language(),
        crate::handler_declaration::HandlerLanguage::JavaScript
    );

    let manifest = project.route_graph().manifest();
    assert_eq!(manifest.routes[0].kind, tachyon_contracts::RouteKind::Api);
    assert_eq!(manifest.routes[0].methods.len(), 3);
    assert_eq!(manifest.routes[1].kind, tachyon_contracts::RouteKind::Page);
    assert_eq!(manifest.routes[1].methods.len(), 4);
    assert_eq!(manifest.routes[1].handlers[0].runtime, "python.v1");
}
