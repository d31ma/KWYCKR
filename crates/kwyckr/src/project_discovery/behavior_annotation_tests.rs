#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use crate::{BuildOptions, Failure, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::Path;

struct NativePolicy {
    extension: &'static str,
    registration: &'static str,
    marker: &'static str,
    declaration: &'static str,
}

impl NativePolicy {
    fn source(&self) -> String {
        format!(
            "{}\n{}\n{}",
            self.registration, self.marker, self.declaration
        )
    }
}

struct BehaviorProject;

impl BehaviorProject {
    const PAGE: &'static str = "client/pages/tac.html";
    const PAGE_VIEW: &'static str = "client/components/page/view/tac.html";
    const LOADED_PAGE: &'static str = "<page-view hydrate=\"load\" />";
    const VALUE_VIEW: &'static str = "<main>{pageView.value}</main>";
    const SERVICE: &'static str = "client/services/PageViewService.js";
    const SERVICE_MODULE: &'static str = "dist/.tachyon/services/PageViewService.js";
    const OUTPUT_FOLDER: &'static str = "dist";
    const AUTHORED_FIXTURE: &'static str = "tests/fixtures/tac-authored-behaviors";
    const POLICY_CODE: &'static str = "YC1308";
    const CLASS_DECLARATION: &'static str = "class PageViewService {}";
    const SERVICE_ANNOTATION: &'static str = "@Service";
    const CACHE_ANNOTATION: &'static str = "@CacheSettings()";
    const POLICIES: [NativePolicy; 4] = [
        NativePolicy {
            extension: "swift",
            registration: Self::SERVICE_ANNOTATION,
            marker: Self::CACHE_ANNOTATION,
            declaration: Self::CLASS_DECLARATION,
        },
        NativePolicy {
            extension: "kt",
            registration: Self::SERVICE_ANNOTATION,
            marker: Self::CACHE_ANNOTATION,
            declaration: Self::CLASS_DECLARATION,
        },
        NativePolicy {
            extension: "cs",
            registration: "[Service]",
            marker: "[Cache]",
            declaration: Self::CLASS_DECLARATION,
        },
        NativePolicy {
            extension: "rs",
            registration: "#[Service]",
            marker: "#[tac::cache]",
            declaration: "struct PageViewService {}",
        },
    ];

    fn project() -> tempfile::TempDir {
        tempfile::tempdir().expect("project")
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, source).expect("source");
    }

    fn read(root: &Path, relative: &str) -> String {
        fs::read_to_string(root.join(relative)).expect("output file")
    }

    fn write_value_page(root: &Path) {
        Self::write(root, Self::PAGE, Self::LOADED_PAGE);
        Self::write(root, Self::PAGE_VIEW, Self::VALUE_VIEW);
    }

    fn copy_authored_behaviors(root: &Path) {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join(Self::AUTHORED_FIXTURE);
        Self::copy_folder(&fixture, root);
    }

    fn copy_folder(from: &Path, to: &Path) {
        for entry in fs::read_dir(from).expect("fixture folder").flatten() {
            Self::copy_entry(&entry.path(), &to.join(entry.file_name()));
        }
    }

    fn copy_entry(from: &Path, to: &Path) {
        if from.is_dir() {
            fs::create_dir_all(to).expect("fixture directory");
            Self::copy_folder(from, to);
            return;
        }
        fs::copy(from, to).expect("fixture file");
    }

    fn has_code(failure: &Failure, code: &str) -> bool {
        failure
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code.to_string() == code)
    }

    fn policy(extension: &str) -> NativePolicy {
        Self::POLICIES
            .into_iter()
            .find(|policy| policy.extension == extension)
            .expect("a native policy")
    }
}

#[test]
fn tac_annotations_compile_without_executing_configuration_or_rendering_views() {
    let root = BehaviorProject::project();
    BehaviorProject::write_value_page(root.path());
    BehaviorProject::copy_authored_behaviors(root.path());
    BehaviorProject::write(
        root.path(),
        "client/manifest.json",
        r#"{"tac":{"visibility":{"check":false}}}"#,
    );
    BehaviorProject::write(
        root.path(),
        BehaviorProject::SERVICE,
        "@Service()\nexport default class PageViewService {\n value = 'client';\n @OnStart()\n initialize() { throw new Error('build executed client'); }\n}",
    );
    let project = ProjectDiscovery::discover(root.path()).expect("discovery");
    WebCompiler::build_project(&project, &BuildOptions::default()).expect("build");
    let html = BehaviorProject::read(root.path(), "dist/index.html");
    assert!(!html.contains("<main>client</main>"), "{html}");
    let script = BehaviorProject::read(root.path(), BehaviorProject::SERVICE_MODULE);
    assert!(!script.contains("@CacheSettings("), "{script}");
    assert!(script.contains("__tachyon_create_behaviors__"), "{script}");
}

#[test]
fn an_import_from_the_behaviors_module_is_refused_in_tac() {
    let root = BehaviorProject::project();
    BehaviorProject::write_value_page(root.path());
    BehaviorProject::write(
        root.path(),
        BehaviorProject::SERVICE,
        "import { Service } from 'tachyon:behaviors';\n@Service()\nexport default class PageViewService { value = 'client'; }",
    );
    let failure = ProjectDiscovery::discover(root.path())
        .and_then(|project| WebCompiler::build_project(&project, &BuildOptions::default()))
        .expect_err("the Tac import is refused")
        .to_string();
    assert!(failure.contains(BehaviorProject::POLICY_CODE), "{failure}");
    assert!(
        failure.contains(
            "client/services/PageViewService.js:1: Tachyon annotations and types are global; delete this import"
        ),
        "{failure}"
    );
}

fn assert_the_native_policy_fails_before_the_toolchain_runs(extension: &str) {
    let policy = BehaviorProject::policy(extension);
    let root = BehaviorProject::project();
    BehaviorProject::write(root.path(), BehaviorProject::PAGE, "<page-view />");
    BehaviorProject::write(
        root.path(),
        BehaviorProject::PAGE_VIEW,
        "<main>Client</main>",
    );
    BehaviorProject::write(
        root.path(),
        BehaviorProject::SERVICE,
        "@Service()\nexport default class PageViewService {}",
    );
    BehaviorProject::write(
        root.path(),
        &format!("client/services/PageViewService.{extension}"),
        &policy.source(),
    );
    let failure = WebCompiler::build(root.path(), &BuildOptions::default())
        .expect_err("invalid native behavior policy");
    assert!(
        BehaviorProject::has_code(&failure, BehaviorProject::POLICY_CODE),
        "{extension}: {failure:?}"
    );
    assert!(
        !root.path().join(BehaviorProject::OUTPUT_FOLDER).exists(),
        "{extension}"
    );
}

one_test_per_case!(
    invalid_native_tac_behavior_policies_fail_before_native_toolchain_execution,
    assert_the_native_policy_fails_before_the_toolchain_runs,
    all BehaviorProject::POLICIES.into_iter().map(|policy| policy.extension),
    [
        swift => "swift",
        kotlin => "kt",
        csharp => "cs",
        rust => "rs",
    ]
);
