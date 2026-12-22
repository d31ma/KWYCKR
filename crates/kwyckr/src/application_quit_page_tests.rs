#![allow(clippy::expect_used)]

use crate::{BuildOptions, Failure, WebCompiler};

struct ApplicationQuitPage;

impl ApplicationQuitPage {
    const PAGE: (&'static str, &'static str) = ("client/pages/view.html", "<quit-panel />");
    const PANEL: (&'static str, &'static str) = (
        "client/components/quit/panel/view.html",
        "<button @click=\"leaving.leave()\">Quit</button>",
    );
    const BUILT_SERVICE: &str = ".tachyon/services/LeavingService.js";
    const RESOURCE: &str = r#""resources":[{"field":"application","name":"application"}]"#;

    fn built(path: &str, source: &str) -> Result<String, Failure> {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [Self::PAGE, Self::PANEL, (path, source)] {
            let file = root.path().join(relative);
            std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
            std::fs::write(file, text).expect("source");
        }
        let built = WebCompiler::build(root.path(), &BuildOptions::default())?;
        let service = built.output_directory().join(Self::BUILT_SERVICE);
        let text = std::fs::read_to_string(service).expect("built service");
        Ok(text.split_whitespace().collect())
    }
}

#[test]
fn a_javascript_service_receives_the_application() {
    let built = ApplicationQuitPage::built(
        "client/services/LeavingService.js",
        "@Service\nexport default class LeavingService {\n  /** @type {TacApplication} */\n  @Needs\n  application;\n\n  /** @returns {Promise<string>} */\n  async leave() {\n    return this.application.quit();\n  }\n}\n",
    )
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(built.contains(ApplicationQuitPage::RESOURCE), "{built}");
}

#[test]
fn a_typescript_service_receives_the_application() {
    let built = ApplicationQuitPage::built(
        "client/services/LeavingService.ts",
        "@Service\nexport default class LeavingService {\n  @Needs\n  application: TacApplication;\n\n  async leave(): Promise<string> {\n    return this.application.quit();\n  }\n}\n",
    )
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(built.contains(ApplicationQuitPage::RESOURCE), "{built}");
}
