#![allow(clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) struct PublishedFiles;

impl PublishedFiles {
    const CONTENT: &'static str = "../../website/content";

    pub(crate) fn folder(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(Self::CONTENT)
            .join(relative)
    }

    pub(crate) fn read(folder: &Path, realm: &str) -> Vec<(String, String)> {
        let mut found = Vec::new();
        Self::collect(folder, folder, realm, &mut found);
        found
    }

    fn collect(base: &Path, folder: &Path, realm: &str, found: &mut Vec<(String, String)>) {
        for path in Self::sorted_entries(folder) {
            Self::visit(base, &path, realm, found);
        }
    }

    fn sorted_entries(folder: &Path) -> Vec<PathBuf> {
        let mut entries: Vec<PathBuf> = fs::read_dir(folder)
            .expect("published folder")
            .map(|entry| entry.expect("folder entry").path())
            .collect();
        entries.sort();
        entries
    }

    fn visit(base: &Path, path: &Path, realm: &str, found: &mut Vec<(String, String)>) {
        if path.is_dir() {
            Self::collect(base, path, realm, found);
            return;
        }
        found.extend(Self::realm_file(base, path, realm));
    }

    fn realm_file(base: &Path, path: &Path, realm: &str) -> Option<(String, String)> {
        let relative = Self::relative(base, path);
        let inside_realm = relative.starts_with(realm);
        inside_realm.then(|| (relative, fs::read_to_string(path).expect("source")))
    }

    fn relative(base: &Path, path: &Path) -> String {
        path.strip_prefix(base)
            .expect("inside the published folder")
            .to_string_lossy()
            .replace('\\', "/")
    }
}
