use super::RustLocalCrates;
use serde_json::json;
use std::path::Path;
use yckr_core::rust_companion_crate::RustCompanionCrate;

struct RustLocalCratesTests;

impl RustLocalCratesTests {
    const MANIFEST: &'static str =
        "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

    fn root() -> tempfile::TempDir {
        tempfile::tempdir().unwrap_or_else(|error| panic!("{error}"))
    }

    fn crate_folder(folder: &Path) {
        std::fs::create_dir_all(folder).unwrap_or_else(|error| panic!("{error}"));
        std::fs::write(folder.join("Cargo.toml"), Self::MANIFEST)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    fn declaration() -> RustCompanionCrate {
        serde_json::from_value(json!({
            "dependencies": {"probe": {"path": "crates/probe"}, "serde": "=1.0.229"}
        }))
        .unwrap_or_else(|error| panic!("{error}"))
    }

    fn refusal(root: &Path) -> String {
        RustLocalCrates::new(root)
            .locate(&Self::declaration())
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default()
    }
}

#[test]
fn a_crate_path_becomes_the_absolute_folder_below_the_project() {
    let root = RustLocalCratesTests::root();
    let folder = root.path().join("crates").join("probe");
    RustLocalCratesTests::crate_folder(&folder);
    let located = RustLocalCrates::new(root.path())
        .locate(&RustLocalCratesTests::declaration())
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        located.dependencies["probe"].path.as_deref(),
        folder.to_str()
    );
    assert_eq!(located.dependencies["serde"].path, None);
    assert_eq!(located.dependencies["serde"].version, "=1.0.229");
}

#[test]
fn a_platform_crate_path_is_located_too() {
    let root = RustLocalCratesTests::root();
    let folder = root.path().join("crates").join("probe");
    RustLocalCratesTests::crate_folder(&folder);
    let declaration = serde_json::from_value::<RustCompanionCrate>(
        json!({"platformDependencies": {"macos": {"probe": {"path": "crates/probe"}}}}),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let located = RustLocalCrates::new(root.path())
        .locate(&declaration)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        located.platform_dependencies["macos"]["probe"]
            .path
            .as_deref(),
        folder.to_str()
    );
}

#[test]
fn a_missing_crate_folder_is_a_manifest_error_that_names_the_crate_and_the_path() {
    let root = RustLocalCratesTests::root();
    let error = RustLocalCratesTests::refusal(root.path());
    assert!(error.contains("KW1601"), "{error}");
    assert!(
        error.contains(
            "The Rust crate probe has the path crates/probe, but the project has no such folder."
        ),
        "{error}"
    );
    assert!(error.contains("client/manifest.json"), "{error}");
}

#[test]
fn a_crate_folder_without_a_cargo_manifest_is_refused() {
    let root = RustLocalCratesTests::root();
    std::fs::create_dir_all(root.path().join("crates/probe"))
        .unwrap_or_else(|error| panic!("{error}"));
    let error = RustLocalCratesTests::refusal(root.path());
    assert!(error.contains("KW1601"), "{error}");
    assert!(error.contains("has no Cargo.toml file"), "{error}");
}

#[cfg(unix)]
#[test]
fn a_link_to_a_crate_outside_the_project_is_refused() {
    let root = RustLocalCratesTests::root();
    let outside = RustLocalCratesTests::root();
    RustLocalCratesTests::crate_folder(&outside.path().join("probe"));
    std::os::unix::fs::symlink(outside.path(), root.path().join("crates"))
        .unwrap_or_else(|error| panic!("{error}"));
    let error = RustLocalCratesTests::refusal(root.path());
    assert!(error.contains("KW1601"), "{error}");
    assert!(
        error.contains("a link to a folder outside the project"),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn a_link_to_a_crate_inside_the_project_is_accepted() {
    let root = RustLocalCratesTests::root();
    RustLocalCratesTests::crate_folder(&root.path().join("native/probe"));
    std::os::unix::fs::symlink(root.path().join("native"), root.path().join("crates"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(RustLocalCratesTests::refusal(root.path()), "");
}
