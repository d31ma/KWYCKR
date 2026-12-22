#![allow(clippy::expect_used)]

use crate::{Failure, ProjectDiscovery};
use std::path::Path;
use yckr_source::annotation_layout::single_class::rule_switch::RuleSwitch;

struct DiscoveryProject;

impl DiscoveryProject {
    const PAGE: &'static str = "client/pages/view.html";
    const PAGE_TEXT: &'static str = "<p>Home</p>";
    const MANIFEST: &'static str = "client/manifest.json";
    const BROWSER_CALL_CODE: &'static str = "YC1317";
    const BROWSER_CALL_ADVICE: &'static str = "Go services cannot call browser APIs";
    const GO_SERVICE: &'static str = "client/services/PlaceService.go";
    const GO_SERVICE_TEXT: &'static str = "import \"syscall/js\"\n\n// @Service\ntype PlaceService struct {\n\tLabel string\n}\n\nfunc (place *PlaceService) Title() string {\n\treturn js.Global().Get(\"document\").Get(\"title\").String()\n}\n";
    const COHESION_CODE: u16 = 1314;
    const BRANCHING_SERVICE: &'static str = "client/services/ItemService.js";
    const BRANCHING_SERVICE_TEXT: &'static str = "@Service\nexport default class ItemService {\n  load(items) {\n    return items || []\n  }\n}\n";
    const COHESION_DEFAULT: &'static str = r#"{"tac":{"visibility":{"check":false}}}"#;
    const COHESION_ON: &'static str =
        r#"{"tac":{"cohesion":{"check":true},"visibility":{"check":false}}}"#;
    const COHESION_OFF: &'static str =
        r#"{"tac":{"cohesion":{"check":false},"visibility":{"check":false}}}"#;
    const DUPLICATION_CODE: u16 = 1315;
    const DUPLICATION_OFF: &'static str = r#"{"tac":{"duplication":{"check":false},"constants":{"check":false},"visibility":{"check":false}}}"#;
    const REPEATED_LINES: usize = 10;

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, contents).expect("file");
    }

    fn browser_call_project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), Self::PAGE, Self::PAGE_TEXT);
        Self::write(root.path(), Self::GO_SERVICE, Self::GO_SERVICE_TEXT);
        root
    }

    fn browser_call_refusal() -> String {
        let root = Self::browser_call_project();
        ProjectDiscovery::discover(root.path())
            .expect_err("browser interop is refused")
            .to_string()
    }

    fn branching_project(manifest: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), Self::PAGE, Self::PAGE_TEXT);
        Self::write(
            root.path(),
            Self::BRANCHING_SERVICE,
            Self::BRANCHING_SERVICE_TEXT,
        );
        Self::write(root.path(), Self::MANIFEST, manifest);
        root
    }

    fn javascript_service(name: &str, subject: &str, value: &str) -> String {
        let lines = (0..Self::REPEATED_LINES)
            .map(|line| {
                format!("    const {subject}{line} = {subject}.read(\"{value}\", {line});\n")
            })
            .collect::<Vec<_>>()
            .concat();
        format!(
            "@Service\nexport default class {name} {{\n  total({subject}) {{\n{lines}    return {subject}\n  }}\n}}\n"
        )
    }

    fn duplicated_project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), Self::PAGE, Self::PAGE_TEXT);
        Self::write(
            root.path(),
            "client/services/OrderService.js",
            &Self::javascript_service("OrderService", "order", "a"),
        );
        Self::write(
            root.path(),
            "client/services/ItemService.js",
            &Self::javascript_service("ItemService", "item", "b"),
        );
        root
    }

    fn codes(failure: &Failure) -> Vec<u16> {
        failure
            .diagnostics()
            .iter()
            .map(|found| found.code.number())
            .collect()
    }

    fn discovered(root: &Path) -> Result<(), Failure> {
        ProjectDiscovery::discover(root).map(|_| ())
    }
}

#[test]
fn project_discovery_refuses_a_web_service_that_calls_the_browser_with_its_code() {
    let failure = DiscoveryProject::browser_call_refusal();
    assert!(
        failure.contains(DiscoveryProject::BROWSER_CALL_CODE),
        "{failure}"
    );
}

#[test]
fn project_discovery_refuses_a_web_service_that_calls_the_browser_with_advice() {
    let failure = DiscoveryProject::browser_call_refusal();
    assert!(
        failure.contains(DiscoveryProject::BROWSER_CALL_ADVICE),
        "{failure}"
    );
}

#[test]
fn discovery_applies_the_cohesion_check_by_default_as_the_rule_switch_says() {
    let root = DiscoveryProject::branching_project(DiscoveryProject::COHESION_DEFAULT);
    let discovered = DiscoveryProject::discovered(root.path());
    assert_eq!(discovered.is_ok(), !RuleSwitch::ON_BY_DEFAULT);
}

#[test]
fn discovery_refuses_a_branching_service_when_the_cohesion_check_is_on() {
    let root = DiscoveryProject::branching_project(DiscoveryProject::COHESION_ON);
    let refused = DiscoveryProject::discovered(root.path()).expect_err("YC1314");
    assert!(
        DiscoveryProject::codes(&refused).contains(&DiscoveryProject::COHESION_CODE),
        "{refused}"
    );
}

#[test]
fn discovery_allows_a_branching_service_when_the_cohesion_check_is_off() {
    let root = DiscoveryProject::branching_project(DiscoveryProject::COHESION_OFF);
    let discovered = DiscoveryProject::discovered(root.path());
    assert!(discovered.is_ok(), "{discovered:?}");
}

#[test]
fn discovery_refuses_duplicated_client_service_code() {
    let root = DiscoveryProject::duplicated_project();
    let refused = DiscoveryProject::discovered(root.path()).expect_err("YC1315");
    assert!(
        DiscoveryProject::codes(&refused).contains(&DiscoveryProject::DUPLICATION_CODE),
        "{refused}"
    );
}

#[test]
fn discovery_allows_duplicated_client_service_code_when_the_realm_opts_out() {
    let root = DiscoveryProject::duplicated_project();
    DiscoveryProject::write(
        root.path(),
        DiscoveryProject::MANIFEST,
        DiscoveryProject::DUPLICATION_OFF,
    );
    let discovered = DiscoveryProject::discovered(root.path());
    assert!(discovered.is_ok(), "{discovered:?}");
}
