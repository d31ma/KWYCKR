#![allow(clippy::expect_used)]

use crate::{BuildOptions, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::Path;

struct ThrowingController;

impl ThrowingController {
    const OUTPUT: &'static str = "dist";
    const INDEX: &'static str = "index.html";
    const FILES: [(&'static str, &'static str); 3] = [
        ("client/pages/view.html", "<app-view />"),
        (
            "client/components/app/view/view.html",
            "<main>Client only</main>",
        ),
        (
            "server/controllers/ItemsController.js",
            "\n@RequestRoute(\"/\")\n@Public\nclass ItemsController {\n  static _loaded = (() => { throw new Error('must only execute on invocation'); })();\n  constructor() { throw new Error('must not construct during build'); }\n  @GetRoute()\n  get() { return []; }\n}\n",
        ),
    ];

    fn project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, contents) in Self::FILES {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            fs::write(path, contents).expect("file");
        }
        root
    }

    fn options(root: &Path) -> BuildOptions {
        BuildOptions {
            output_directory: root.join(Self::OUTPUT),
            ..BuildOptions::default()
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_bundle_never_constructs_an_annotated_controller() {
    let root = ThrowingController::project();
    let project = ProjectDiscovery::discover(root.path()).expect("inert discovery");
    let options = ThrowingController::options(root.path());
    let built = WebCompiler::build_project_async(&project, &options)
        .await
        .expect("inert bundle");
    assert!(
        built
            .output_directory()
            .join(ThrowingController::INDEX)
            .is_file(),
        "{}",
        built.output_directory().display()
    );
}
