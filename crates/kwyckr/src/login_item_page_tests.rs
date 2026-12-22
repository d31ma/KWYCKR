#![allow(clippy::expect_used)]

use crate::{BuildOptions, Failure, WebCompiler};

struct LoginItemPage;

impl LoginItemPage {
    const PAGE: (&'static str, &'static str) = ("client/pages/view.html", "<start-panel />");
    const PANEL: (&'static str, &'static str) = (
        "client/components/start/panel/view.html",
        "<button @click=\"startup.add()\">Start at login</button>",
    );

    const BUILT_SERVICE: &str = ".tachyon/services/StartupService.js";
    const RESOURCE: &str = r#""resources":[{"field":"loginItem","name":"loginItem"}]"#;

    fn built((path, source): (&str, &str)) -> Result<String, Failure> {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [Self::PAGE, Self::PANEL, (path, source)] {
            let file = root.path().join(relative);
            std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
            std::fs::write(file, text).expect("source");
        }
        let built = WebCompiler::build(root.path(), &BuildOptions::default())?;
        let service = built.output_directory().join(Self::BUILT_SERVICE);
        Ok(std::fs::read_to_string(service).expect("built service"))
    }
}

#[test]
fn a_javascript_service_receives_the_login_item() {
    let built = LoginItemPage::built((
        "client/services/StartupService.js",
        "@Service\nexport default class StartupService {\n  /** @type {TacLoginItem} */\n  @Needs\n  loginItem;\n\n  /** @returns {Promise<string>} */\n  async add() {\n    return this.loginItem.register();\n  }\n}\n",
    ))
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(built.contains(LoginItemPage::RESOURCE), "{built}");
}
