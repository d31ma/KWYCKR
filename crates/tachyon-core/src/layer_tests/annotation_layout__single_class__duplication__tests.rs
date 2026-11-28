#![allow(clippy::expect_used)]

use crate::annotation_layout::single_class::duplication::DuplicationCheck;

use crate::annotation_layout::single_class::rule_switch::RuleSwitch;

use std::path::Path;

use tachyon_diagnostics::Diagnostic;

fn javascript_service(name: &str, subject: &str, value: &str) -> String {
    let lines = (0..10)
        .map(|line| format!("    const {subject}{line} = {subject}.read(\"{value}\", {line});\n"))
        .collect::<Vec<_>>()
        .concat();
    format!(
        "@Service\nexport default class {name} {{\n  total({subject}) {{\n{lines}    return {subject}\n  }}\n}}\n"
    )
}

fn found(files: &[(&str, &str)]) -> Vec<Diagnostic> {
    let pairs = files
        .iter()
        .map(|(path, text)| (Path::new(*path), text.as_bytes()));
    DuplicationCheck::diagnostics(pairs, RuleSwitch::every_realm())
}

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(path, contents).expect("file");
}

#[test]
fn discovery_refuses_duplicated_code_until_the_realm_opts_out() {
    let root = tempfile::tempdir().expect("project");
    write(root.path(), "client/pages/tac.html", "<p>Home</p>");
    write(
        root.path(),
        "client/services/OrderService.js",
        &javascript_service("OrderService", "order", "a"),
    );
    write(
        root.path(),
        "client/services/ItemService.js",
        &javascript_service("ItemService", "item", "b"),
    );
    let refused = crate::ProjectDiscovery::discover(root.path()).expect_err("TY1315");
    assert!(
        refused
            .diagnostics()
            .iter()
            .any(|found| found.code.number() == 1315),
        "{:?}",
        refused.diagnostics()
    );
    write(
        root.path(),
        "client/manifest.json",
        r#"{"tac":{"duplication":{"check":false},"constants":{"check":false},"visibility":{"check":false}}}"#,
    );
    let allowed = crate::ProjectDiscovery::discover(root.path()).map(|_| ());
    assert!(allowed.is_ok(), "{allowed:?}");
}
