use super::{MigrationAnalysis, migration_failure};
use crate::Failure;
use serde_json::Value;
use std::cell::OnceCell;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct ScannedFile<'scan> {
    path: PathBuf,
    relative: &'scan str,
    contents: OnceCell<Result<Vec<u8>, String>>,
}

impl<'scan> ScannedFile<'scan> {
    const NOT_TEXT: &'static str = "stream did not contain valid UTF-8";

    pub(super) fn new(root: &Path, relative: &'scan str) -> Self {
        Self {
            path: root.join(relative),
            relative,
            contents: OnceCell::new(),
        }
    }

    pub(super) fn relative(&self) -> &'scan str {
        self.relative
    }

    pub(super) fn text(&self, what: &str) -> Result<&str, Failure> {
        self.decoded().map_err(|problem| {
            migration_failure(&format!(
                "Cannot read {what} '{}': {problem}",
                self.relative
            ))
        })
    }

    pub(super) fn small_text(&self) -> Option<&str> {
        self.decoded()
            .ok()
            .filter(|text| text.len() <= MigrationAnalysis::MAX_PUBLISHER_SCAN_BYTES)
    }

    pub(super) fn json(&self) -> Option<Value> {
        serde_json::from_str(self.decoded().ok()?).ok()
    }

    fn decoded(&self) -> Result<&str, String> {
        let bytes = self.bytes().as_ref().map_err(String::clone)?;
        std::str::from_utf8(bytes).map_err(|_| String::from(Self::NOT_TEXT))
    }

    fn bytes(&self) -> &Result<Vec<u8>, String> {
        self.contents
            .get_or_init(|| fs::read(&self.path).map_err(|error| error.to_string()))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::ScannedFile;
    use std::fs;

    struct Scanned;

    impl Scanned {
        const NAME: &'static str = "HomeController.js";
        const FIRST: &'static str = "export class HomeController {}\n";
    }

    #[test]
    fn a_scanned_file_is_read_from_the_disk_once() {
        let root = tempfile::tempdir().expect("project");
        fs::write(root.path().join(Scanned::NAME), Scanned::FIRST).expect("source");
        let file = ScannedFile::new(root.path(), Scanned::NAME);
        assert_eq!(file.small_text(), Some(Scanned::FIRST));
        fs::remove_file(root.path().join(Scanned::NAME)).expect("removed");
        assert_eq!(file.text("handler").expect("kept text"), Scanned::FIRST);
    }

    #[test]
    fn a_missing_file_names_what_could_not_be_read() {
        let root = tempfile::tempdir().expect("project");
        let file = ScannedFile::new(root.path(), Scanned::NAME);
        let failure = file.text("handler").expect_err("missing").to_string();
        assert!(
            failure.contains("Cannot read handler 'HomeController.js'"),
            "{failure}"
        );
        assert_eq!(file.small_text(), None);
    }
}
