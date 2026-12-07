use super::MigrationFix;
use std::path::Path;
use tempfile::TempDir;

struct SimplerFormsProject;

impl SimplerFormsProject {
    const SERVICE: &'static str = "server/services/Shop.js";
    const SETTINGS: &'static str = "server/application.json";
    const VISIBILITY_OFF: &'static str = r#"{"visibility":{"check":false}}"#;
    const BRANCHING_BODY: &'static str =
        "    if (a > b) {\n      return true;\n    }\n    return false;\n";
    const SIMPLER_BODY: &'static str = "    return a > b;\n";

    fn service(body: &str) -> String {
        format!(
            "export class Shop {{\n  run(a, b, c, items, names, name, user) {{\n{body}  }}\n}}\n"
        )
    }

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, contents).expect("file");
    }

    fn project() -> TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(
            root.path(),
            Self::SERVICE,
            &Self::service(Self::BRANCHING_BODY),
        );
        Self::write(root.path(), Self::SETTINGS, Self::VISIBILITY_OFF);
        root
    }

    fn fixed() -> TempDir {
        let root = Self::project();
        let plan = MigrationFix::plan(root.path()).expect("plan");
        plan.write(root.path()).expect("write");
        root
    }
}

#[test]
fn migrate_fix_applies_every_suggestion() {
    let root = SimplerFormsProject::fixed();
    let written =
        std::fs::read_to_string(root.path().join(SimplerFormsProject::SERVICE)).expect("service");
    assert_eq!(
        written,
        SimplerFormsProject::service(SimplerFormsProject::SIMPLER_BODY)
    );
}

#[test]
fn migrate_fix_plans_no_change_after_the_simpler_forms_are_written() {
    let root = SimplerFormsProject::fixed();
    let again = MigrationFix::plan(root.path()).expect("second plan");
    assert_eq!(again.change_count(), 0);
}
