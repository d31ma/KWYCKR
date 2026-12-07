#![allow(clippy::expect_used)]

use super::guarded_route_project::GuardedRouteProject;
use super::{ApiBaselineCheck, ApiReference};
use crate::ProjectDiscovery;
use std::path::{Path, PathBuf};

struct GuardedReference;

impl GuardedReference {
    const API_FILE: &'static str = "api.json";
    const LEDGER_PATH: &'static str = "\"/ledger\"";
    const ORDERS_PATH: &'static str = "\"/orders\"";
    const PUBLIC_MODEL: &'static str = "Summary";
    const GUARDED_MODEL: &'static str = "Secret";
    const GUARDED_METHOD: &'static str = "POST";

    fn published(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let project = ProjectDiscovery::discover(root).expect("project with access rules");
        ApiReference::published_files(project.route_graph()).expect("api reference")
    }

    fn api_text(root: &Path) -> String {
        let bytes = Self::published(root)
            .into_iter()
            .find(|(path, _)| path == Path::new(Self::API_FILE))
            .map(|(_, bytes)| bytes)
            .expect("api.json");
        String::from_utf8(bytes).expect("api.json is text")
    }

    fn frozen(root: &Path) -> String {
        let baseline = ApiBaselineCheck::freeze(root).expect("frozen baseline");
        std::fs::read_to_string(baseline).expect("baseline text")
    }
}

#[test]
fn the_api_reference_lists_the_public_route_and_its_model() {
    let root = GuardedRouteProject::ledger();
    let api = GuardedReference::api_text(root.path());
    assert!(api.contains(GuardedReference::LEDGER_PATH), "{api}");
    assert!(api.contains(GuardedReference::PUBLIC_MODEL), "{api}");
}

#[test]
fn the_api_reference_leaves_out_the_guarded_method_and_its_model() {
    let root = GuardedRouteProject::ledger();
    let api = GuardedReference::api_text(root.path());
    assert!(!api.contains(GuardedReference::GUARDED_METHOD), "{api}");
    assert!(!api.contains(GuardedReference::GUARDED_MODEL), "{api}");
}

#[test]
fn the_api_reference_leaves_out_a_route_its_controller_guards() {
    let root = GuardedRouteProject::ledger();
    let api = GuardedReference::api_text(root.path());
    assert!(!api.contains(GuardedReference::ORDERS_PATH), "{api}");
}

#[test]
fn the_api_baseline_keeps_the_guarded_routes_that_api_json_leaves_out() {
    let root = GuardedRouteProject::ledger();
    let frozen = GuardedReference::frozen(root.path());
    assert!(frozen.contains(GuardedReference::ORDERS_PATH), "{frozen}");
    assert!(
        frozen.contains(GuardedReference::GUARDED_METHOD),
        "{frozen}"
    );
    assert!(frozen.contains(GuardedReference::GUARDED_MODEL), "{frozen}");
}

#[test]
fn a_project_whose_routes_are_all_guarded_publishes_no_api_reference_files() {
    let root = GuardedRouteProject::orders();
    let published = GuardedReference::published(root.path());
    assert!(published.is_empty(), "{published:?}");
}
