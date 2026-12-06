#![allow(clippy::expect_used)]

use crate::annotation_layout::single_class::rule_switch::RuleSwitch;

#[test]
fn discovery_refuses_a_branching_service_when_the_check_is_on() {
    let root = tempfile::tempdir().expect("project");
    let write = |relative: &str, contents: &str| {
        let path = root.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, contents).expect("file");
    };
    write("client/pages/tac.html", "<p>Home</p>");
    write(
        "client/services/ItemService.js",
        "@Service\nexport default class ItemService {\n  load(items) {\n    return items || []\n  }\n}\n",
    );
    write(
        "client/manifest.json",
        r#"{"tac":{"visibility":{"check":false}}}"#,
    );
    let on_by_default = crate::ProjectDiscovery::discover(root.path()).map(|_| ());
    assert_eq!(on_by_default.is_ok(), !RuleSwitch::ON_BY_DEFAULT);
    write(
        "client/manifest.json",
        r#"{"tac":{"cohesion":{"check":true},"visibility":{"check":false}}}"#,
    );
    let refused = crate::ProjectDiscovery::discover(root.path()).expect_err("YC1314");
    assert!(
        refused
            .diagnostics()
            .iter()
            .any(|found| found.code.number() == 1314)
    );
    write(
        "client/manifest.json",
        r#"{"tac":{"cohesion":{"check":false},"visibility":{"check":false}}}"#,
    );
    assert!(crate::ProjectDiscovery::discover(root.path()).is_ok());
}
