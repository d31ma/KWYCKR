#![allow(clippy::expect_used)]

use crate::ProjectDiscovery;
use std::fs;
use yckr_contracts::RouteKind;
use yckr_source::handler_declaration::HandlerLanguage;

struct RouteProject;

impl RouteProject {
    const FILES: [(&'static str, &'static str); 4] = [
        (
            "server/controllers/ApiController.py",
            "@request_route(\"/api\")\n@public\nclass ApiController:\n    @get_route\n    def get_api(self):\n        return {}\n",
        ),
        ("client/pages/products/view.html", "<main>Products</main>"),
        (
            "server/controllers/ProductsController.py",
            "@request_route(\"/products\")\n@public\nclass ProductsController:\n    @get_route\n    def get_products(self):\n        return []\n",
        ),
        (
            "server/controllers/ProductsWriteController.js",
            "@RequestRoute(\"/products\")\n@Public\nclass ProductsWriteController {\n  @PostRoute\n  postProduct() { return {} }\n}\n",
        ),
    ];
    const PRODUCTS_CONTROLLER: &'static str = "server/controllers/ProductsController.py";
    const PYTHON_RUNTIME: &'static str = "python.v1";

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, contents) in Self::FILES {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, contents).expect("file");
        }
        root
    }
}

#[test]
fn controller_routes_and_pages_are_in_the_route_graph_in_order() {
    let root = RouteProject::create();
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
        RouteProject::PRODUCTS_CONTROLLER
    );
    assert_eq!(
        routes[1].handlers()[1].language(),
        HandlerLanguage::JavaScript
    );
}

#[test]
fn controller_routes_and_pages_are_manifested_canonically() {
    let root = RouteProject::create();
    let project = ProjectDiscovery::discover(root.path()).expect("discovery");
    let manifest = project.route_graph().manifest();
    assert_eq!(manifest.routes[0].kind, RouteKind::Api);
    assert_eq!(manifest.routes[0].methods.len(), 3);
    assert_eq!(manifest.routes[1].kind, RouteKind::Page);
    assert_eq!(manifest.routes[1].methods.len(), 4);
    assert_eq!(
        manifest.routes[1].handlers[0].runtime,
        RouteProject::PYTHON_RUNTIME
    );
}
