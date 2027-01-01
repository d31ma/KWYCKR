use std::io::{Error, Result};
use std::path::Path;

pub(crate) struct WebProgramOutput;

impl WebProgramOutput {
    pub(crate) fn bytes(path: &Path) -> Result<Vec<u8>> {
        Self::named(path, std::fs::read(path))
    }

    pub(crate) fn text(path: &Path) -> Result<String> {
        Self::named(path, std::fs::read_to_string(path))
    }

    pub(crate) fn write(path: &Path, text: &str) -> Result<()> {
        Self::named(path, std::fs::write(path, text))
    }

    fn named<Contents>(path: &Path, result: Result<Contents>) -> Result<Contents> {
        result.map_err(|error| Error::new(error.kind(), format!("{}: {error}", path.display())))
    }
}
