#![allow(clippy::expect_used)]

use crate::annotation_layout::browser_interop::BrowserInteropCheck;

use std::path::Path;

fn refused(relative: &str, source: &str) -> Vec<String> {
    BrowserInteropCheck::problems(Path::new(relative), source)
        .into_iter()
        .map(|problem| format!("{} {}", problem.code, problem.message))
        .collect()
}

#[test]
fn project_discovery_refuses_a_web_service_that_calls_the_browser() {
    let root = tempfile::tempdir().expect("project");
    let files = [
        ("client/pages/tac.html", "<p>Where</p>\n"),
        (
            "client/services/PlaceService.go",
            "import \"syscall/js\"\n\n// @Service\ntype PlaceService struct {\n\tLabel string\n}\n\nfunc (place *PlaceService) Title() string {\n\treturn js.Global().Get(\"document\").Get(\"title\").String()\n}\n",
        ),
    ];
    for (relative, text) in files {
        let path = root.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(path, text).expect("write");
    }
    let failure = crate::ProjectDiscovery::discover(root.path())
        .expect_err("browser interop is refused")
        .to_string();
    assert!(failure.contains("TY1317"), "{failure}");
    assert!(
        failure.contains("Go services cannot call browser APIs"),
        "{failure}"
    );
}
