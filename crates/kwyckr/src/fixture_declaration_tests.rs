#![allow(clippy::expect_used)]

use std::path::{Path, PathBuf};
use yckr_source::annotation_layout::behaviour_types;

struct FixtureDeclarations;

impl FixtureDeclarations {
    const CONTRACT: &'static str = "a declaration contract tsc reads, never a project";
    const EXEMPT: [(&'static str, &'static str); 9] = [
        (
            "tests/fixtures/behavior/rust_annotations.rs",
            "one assembled Tac companion, as the behavior bridge test composes it",
        ),
        ("../../types/tests/behavior-annotations.js", Self::CONTRACT),
        ("../../types/tests/behavior-annotations.ts", Self::CONTRACT),
        ("../../types/tests/behavior-parameters.ts", Self::CONTRACT),
        ("../../types/tests/yon-annotations.js", Self::CONTRACT),
        ("../../types/tests/yon-routes.ts", Self::CONTRACT),
        ("../../types/tests/annotation-targets.ts", Self::CONTRACT),
        ("../../types/tests/annotation-targets.js", Self::CONTRACT),
        (
            "../../types/tests/yon-annotations.ts",
            "a declaration contract tsc reads, including shapes the compiler refuses",
        ),
    ];
    const ANNOTATED_EXTENSIONS: [&'static str; 10] = [
        "js", "ts", "py", "php", "java", "kt", "cs", "rs", "swift", "dart",
    ];
    const ROOTS: [&'static str; 2] = ["tests/fixtures", "../../types/tests"];

    fn crate_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    fn is_annotated_language(path: &Path) -> bool {
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        Self::ANNOTATED_EXTENSIONS.contains(&extension)
    }

    fn annotated_sources() -> Vec<PathBuf> {
        let mut pending: Vec<PathBuf> = Self::ROOTS
            .iter()
            .map(|root| Self::crate_root().join(root))
            .collect();
        let mut found = Vec::new();
        while let Some(directory) = pending.pop() {
            let entries = std::fs::read_dir(&directory).expect("fixture folder");
            for entry in entries.flatten() {
                Self::sort_entry(entry.path(), &mut pending, &mut found);
            }
        }
        found
    }

    fn sort_entry(path: PathBuf, pending: &mut Vec<PathBuf>, found: &mut Vec<PathBuf>) {
        if path.is_dir() {
            pending.push(path);
            return;
        }
        if Self::is_annotated_language(&path) {
            found.push(path);
        }
    }

    fn declares_more_than_one_behaviour_type(path: &Path) -> bool {
        let source = std::fs::read_to_string(path).unwrap_or_default();
        !behaviour_types(path, &source).is_ok_and(|behaviour| behaviour.len() < 2)
    }

    fn relative(path: &Path) -> String {
        path.strip_prefix(Self::crate_root())
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn multi_type_sources() -> Vec<String> {
        let mut sources: Vec<String> = Self::annotated_sources()
            .iter()
            .filter(|path| Self::declares_more_than_one_behaviour_type(path))
            .map(|path| Self::relative(path))
            .collect();
        sources.sort();
        sources
    }

    fn exempt_paths() -> Vec<String> {
        let mut paths: Vec<String> = Self::EXEMPT
            .iter()
            .map(|(path, _)| String::from(*path))
            .collect();
        paths.sort();
        paths
    }
}

#[test]
fn checked_in_fixtures_declare_one_behavior_bearing_type() {
    assert_eq!(
        FixtureDeclarations::multi_type_sources(),
        FixtureDeclarations::exempt_paths(),
        "split the new sources, or name the reason in EXEMPT; drop EXEMPT entries that are conformant now"
    );
}
