#![allow(clippy::expect_used)]

use std::path::Path;
use std::process::Command;

struct RefusedProject;

impl RefusedProject {
    const PAGE: (&'static str, &'static str) = ("client/pages/view.html", "<basket-panel />");
    const PANEL: &'static str = "client/components/basket/panel/view.html";
    const BASKET_PANEL: (&'static str, &'static str) =
        (Self::PANEL, "<p>{basket.total()} {price.one()}</p>");
    const STEP_PANEL: (&'static str, &'static str) = (Self::PANEL, "<p>{step.Next()}</p>");
    const PRICE: (&'static str, &'static str) = (
        "client/services/PriceService.js",
        "@Service\nexport default class PriceService {\n  one() {\n    return 1\n  }\n}\n",
    );
    const BASKET: (&'static str, &'static str) = (
        "client/services/BasketService.js",
        "@Service\nexport default class BasketService {\n  @Needs\n  priceService\n\n  total() {\n    return 2\n  }\n}\n",
    );
    const ORPHAN: (&'static str, &'static str) = (
        Self::PANEL,
        "<main>\n  <logic :else>orphan</logic>\n</main>\n",
    );
    const GO_SERVICE: (&'static str, &'static str) = (
        "client/services/StepService.go",
        "// @Service\ntype StepService struct {\n\t// @Needs\n\tstep *StepDelegate\n}\n\nfunc (s *StepService) Next() int {\n\treturn s.step.Next()\n}\n",
    );
    const GO_DELEGATE: (&'static str, &'static str) = (
        "client/delegates/StepDelegate.go",
        "// @Delegate\ntype StepDelegate struct{}\n\n// @OnEvent\nfunc (s *StepDelegate) Next() int {\n\treturn 1\n}\n",
    );

    fn refusal(files: &[(&str, &str)], arguments: &[&str]) -> String {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in files {
            Self::write(root.path(), relative, source);
        }
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(arguments)
            .arg("bundle")
            .arg(root.path())
            .output()
            .expect("bundle");
        assert!(!output.status.success(), "the project was built");
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, source).expect("file");
    }
}

#[test]
fn a_refused_service_names_its_line_and_column() {
    let shown = RefusedProject::refusal(
        &[
            RefusedProject::PAGE,
            RefusedProject::BASKET_PANEL,
            RefusedProject::PRICE,
            RefusedProject::BASKET,
        ],
        &[],
    );
    assert!(
        shown.contains("  --> client/services/BasketService.js:4:3\n"),
        "{shown}"
    );
}

#[test]
fn a_refused_view_names_its_line_and_column() {
    let shown = RefusedProject::refusal(&[RefusedProject::PAGE, RefusedProject::ORPHAN], &[]);
    assert!(
        shown.contains(&format!("  --> {}:2:3\n", RefusedProject::PANEL)),
        "{shown}"
    );
}

#[test]
fn a_refused_go_delegate_names_its_own_file_line_and_column() {
    let shown = RefusedProject::refusal(
        &[
            RefusedProject::PAGE,
            RefusedProject::STEP_PANEL,
            RefusedProject::GO_SERVICE,
            RefusedProject::GO_DELEGATE,
        ],
        &[],
    );
    assert!(
        shown.contains("  --> client/delegates/StepDelegate.go:4:4\n"),
        "{shown}"
    );
}

#[test]
fn a_json_refusal_keeps_the_byte_range() {
    let shown = RefusedProject::refusal(
        &[RefusedProject::PAGE, RefusedProject::ORPHAN],
        &["--diagnostic-format", "json"],
    );
    let report: serde_json::Value = serde_json::from_str(&shown).expect("JSON report");
    let span = &report["diagnostics"][0]["spans"][0];
    assert_eq!(span["file"], RefusedProject::PANEL, "{shown}");
    assert_eq!(span["start"], 9, "{shown}");
}
