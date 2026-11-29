#![allow(clippy::expect_used)]

use std::path::Path;
use std::process::Command;

pub struct ProbeProject;

impl ProbeProject {
    const APPLICATION: &'static str =
        r#"{"datasource":{"driver":"sqlite","url":"sqlite::memory:"},"cohesion":{"check":false}}"#;
    const CONTROLLER: &'static str = "@RequestRoute('/probe')\n@Public\nexport class ProbeController {\n  @GetRoute\n  async get(@FromQuery('target') target) {\n    try {\n      const answer = await fetch(target)\n      return `${answer.status} ${await answer.text()}`\n    } catch (error) {\n      return `failed ${error} ${error.cause?.message ?? ''}`\n    }\n  }\n}\n";

    pub fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/application.json", Self::APPLICATION),
            ("server/controllers/ProbeController.js", Self::CONTROLLER),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, text).expect("file");
        }
        root
    }

    pub fn bundled() -> tempfile::TempDir {
        let root = Self::create();
        Self::bundle(root.path());
        root
    }

    fn bundle(root: &Path) {
        let bundled = Command::new(env!("CARGO_BIN_EXE_ty"))
            .arg("bundle")
            .arg(root)
            .output()
            .expect("ty bundle");
        assert!(
            bundled.status.success(),
            "{}",
            String::from_utf8_lossy(&bundled.stderr)
        );
    }
}
