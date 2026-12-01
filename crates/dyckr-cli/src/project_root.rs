use crate::cli_failure::CliFailure;
use dyckr::failure::Failure;
use std::path::{Path, PathBuf};

pub struct ProjectRoot;

impl ProjectRoot {
    const UNRESOLVED: u16 = 2021;

    pub fn resolve(project: &Path) -> Result<PathBuf, Failure> {
        project.canonicalize().map_err(|error| {
            CliFailure::create(
                Self::UNRESOLVED,
                format!("Cannot resolve the project directory: {error}"),
                "Pass a directory that exists, or run the command inside the project.",
            )
        })
    }
}
