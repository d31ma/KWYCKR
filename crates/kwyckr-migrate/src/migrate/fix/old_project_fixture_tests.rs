use super::MigrationFix;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use yckr_core::one_test_per_case;

struct MigrateFixture;

impl MigrateFixture {
    const ROOT: &'static str = "tests/fixtures/migrate";
    const INPUT: &'static str = "input";
    const MIGRATED: &'static str = "migrated";
    const RUNS_BEHAVIORS: &'static str = "old_names_javascript_runs_behaviors";
    const OLD_NAMES_PROJECTS: [&'static str; 8] = [
        "old_names_project_javascript",
        "old_names_project_python",
        "old_names_project_php",
        "old_names_project_java",
        "old_names_project_kotlin",
        "old_names_project_rust",
        "old_names_project_csharp",
        "old_names_project_go",
    ];
    const OLD_MIDDLEWARE: [&'static str; 9] = [
        "old_middleware_javascript",
        "old_middleware_typescript",
        "old_middleware_python",
        "old_middleware_php",
        "old_middleware_java",
        "old_middleware_kotlin",
        "old_middleware_csharp",
        "old_middleware_rust",
        "old_middleware_dart",
    ];
    const GO_CONTROLLERS: [&'static str; 3] = [
        "go_old_markers_with_a_marker_shaped_literal",
        "go_old_inline_parameter_markers",
        "go_multi_line_and_grouped_old_markers",
    ];

    fn folder(kind: &str, case: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(Self::ROOT)
            .join(kind)
            .join(case)
    }

    fn copy(from: &Path, to: &Path) {
        for (relative, text) in Self::snapshot(from) {
            let target = to.join(relative);
            fs::create_dir_all(target.parent().expect("parent")).expect("folder");
            fs::write(target, text).expect("copy");
        }
    }

    fn snapshot(root: &Path) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(directory).expect("directory") {
                let path = entry.expect("entry").path();
                Self::sort_entry(root, path, &mut pending, &mut files);
            }
        }
        files
    }

    fn sort_entry(
        root: &Path,
        path: PathBuf,
        pending: &mut Vec<PathBuf>,
        files: &mut BTreeMap<String, String>,
    ) {
        if path.is_dir() {
            pending.push(path);
            return;
        }
        let relative = path
            .strip_prefix(root)
            .expect("inside")
            .to_string_lossy()
            .replace('\\', "/");
        files.insert(relative, fs::read_to_string(path).expect("text"));
    }
}

fn an_old_project_migrates_to_its_migrated_fixture(case: &str) {
    let project = tempfile::tempdir().expect("project");
    MigrateFixture::copy(
        &MigrateFixture::folder(MigrateFixture::INPUT, case),
        project.path(),
    );
    let plan = MigrationFix::plan(project.path()).expect("plan");
    plan.write(project.path()).expect("write");
    let again = MigrationFix::plan(project.path()).expect("second plan");
    assert_ne!(
        plan.change_count(),
        0,
        "{case} first plan: {}",
        plan.to_text(false)
    );
    assert_eq!(
        again.change_count() + again.move_count(),
        0,
        "{case} second plan: {}",
        again.to_text(false)
    );
    assert_eq!(
        MigrateFixture::snapshot(project.path()),
        MigrateFixture::snapshot(&MigrateFixture::folder(MigrateFixture::MIGRATED, case)),
        "{case}"
    );
}

one_test_per_case!(
    a_project_written_with_the_old_names_migrates_back_to_the_current_fixtures,
    an_old_project_migrates_to_its_migrated_fixture,
    all MigrateFixture::OLD_NAMES_PROJECTS,
    [
        javascript => MigrateFixture::OLD_NAMES_PROJECTS[0],
        python => MigrateFixture::OLD_NAMES_PROJECTS[1],
        php => MigrateFixture::OLD_NAMES_PROJECTS[2],
        java => MigrateFixture::OLD_NAMES_PROJECTS[3],
        kotlin => MigrateFixture::OLD_NAMES_PROJECTS[4],
        rust => MigrateFixture::OLD_NAMES_PROJECTS[5],
        csharp => MigrateFixture::OLD_NAMES_PROJECTS[6],
        go => MigrateFixture::OLD_NAMES_PROJECTS[7],
    ]
);

one_test_per_case!(
    old_middleware_migrates_to_the_middleware_the_backend_runs,
    an_old_project_migrates_to_its_migrated_fixture,
    all MigrateFixture::OLD_MIDDLEWARE,
    [
        javascript => MigrateFixture::OLD_MIDDLEWARE[0],
        typescript => MigrateFixture::OLD_MIDDLEWARE[1],
        python => MigrateFixture::OLD_MIDDLEWARE[2],
        php => MigrateFixture::OLD_MIDDLEWARE[3],
        java => MigrateFixture::OLD_MIDDLEWARE[4],
        kotlin => MigrateFixture::OLD_MIDDLEWARE[5],
        csharp => MigrateFixture::OLD_MIDDLEWARE[6],
        rust => MigrateFixture::OLD_MIDDLEWARE[7],
        dart => MigrateFixture::OLD_MIDDLEWARE[8],
    ]
);

one_test_per_case!(
    an_old_go_controller_migrates_to_the_controller_the_backend_discovers,
    an_old_project_migrates_to_its_migrated_fixture,
    all MigrateFixture::GO_CONTROLLERS,
    [
        marker_shaped_literal => MigrateFixture::GO_CONTROLLERS[0],
        inline_parameter_markers => MigrateFixture::GO_CONTROLLERS[1],
        multi_line_and_grouped_markers => MigrateFixture::GO_CONTROLLERS[2],
    ]
);

#[test]
fn the_old_names_javascript_project_migrates_to_the_project_the_backend_runs() {
    an_old_project_migrates_to_its_migrated_fixture(MigrateFixture::RUNS_BEHAVIORS);
}
