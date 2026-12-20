use crate::Failure;
use crate::KwyckrCode;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use yckr_core::failure::diagnostic;
use yckr_core::rust_companion_crate::RustCompanionCrate;
use yckr_core::rust_dependency::RustDependency;

#[cfg(test)]
mod tests;

pub(super) struct RustLocalCrates<'project> {
    project_root: &'project Path,
}

impl<'project> RustLocalCrates<'project> {
    const FAILURE_CODE: u16 = 1601;
    const CRATE_MANIFEST: &'static str = "Cargo.toml";
    const PATH_SEPARATOR: char = '/';
    const HELP: &'static str = "Correct the path in tac.application.rust in client/manifest.json. It starts at the project folder, beside client/, and names the folder that holds the Cargo.toml file of the crate, such as crates/probe.";

    pub(super) const fn new(project_root: &'project Path) -> Self {
        Self { project_root }
    }

    pub(super) fn locate(
        &self,
        declaration: &RustCompanionCrate,
    ) -> Result<RustCompanionCrate, Failure> {
        let mut located = declaration.clone();
        self.locate_all(&mut located.dependencies)?;
        located
            .platform_dependencies
            .values_mut()
            .try_for_each(|dependencies| self.locate_all(dependencies))?;
        Ok(located)
    }

    fn locate_all(
        &self,
        dependencies: &mut BTreeMap<String, RustDependency>,
    ) -> Result<(), Failure> {
        dependencies
            .iter_mut()
            .try_for_each(|(name, dependency)| self.locate_one(name, dependency))
    }

    fn locate_one(&self, name: &str, dependency: &mut RustDependency) -> Result<(), Failure> {
        dependency.path = dependency
            .path
            .as_deref()
            .map(|path| self.crate_folder(name, path))
            .transpose()?;
        Ok(())
    }

    fn crate_folder(&self, name: &str, path: &str) -> Result<String, Failure> {
        let folder = self.absolute_folder(name, path)?;
        Self::require(folder.is_dir(), || {
            format!(
                "The Rust crate {name} has the path {path}, but the project has no such folder."
            )
        })?;
        Self::require(self.holds(&folder), || {
            format!(
                "The Rust crate {name} has the path {path}, which is a link to a folder outside the project."
            )
        })?;
        Self::require(folder.join(Self::CRATE_MANIFEST).is_file(), || {
            format!(
                "The Rust crate {name} has the path {path}, but that folder has no {} file.",
                Self::CRATE_MANIFEST
            )
        })?;
        Self::text(name, &folder)
    }

    fn absolute_folder(&self, name: &str, path: &str) -> Result<PathBuf, Failure> {
        let folder = path
            .split(Self::PATH_SEPARATOR)
            .fold(self.project_root.to_path_buf(), |folder, part| {
                folder.join(part)
            });
        std::path::absolute(folder).map_err(|error| {
            Self::refusal(&format!(
                "The folder of the Rust crate {name} cannot be found: {error}."
            ))
        })
    }

    fn holds(&self, folder: &Path) -> bool {
        let root = self.project_root.canonicalize();
        let folder = folder.canonicalize();
        root.is_ok_and(|root| folder.is_ok_and(|folder| folder.starts_with(root)))
    }

    fn text(name: &str, folder: &Path) -> Result<String, Failure> {
        folder.to_str().map(String::from).ok_or_else(|| {
            Self::refusal(&format!(
                "The folder of the Rust crate {name} is not valid Unicode."
            ))
        })
    }

    fn require(ready: bool, problem: impl FnOnce() -> String) -> Result<(), Failure> {
        ready.then_some(()).ok_or_else(|| Self::refusal(&problem()))
    }

    fn refusal(problem: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::FAILURE_CODE),
            problem,
            Some(String::from(Self::HELP)),
            None,
        ))
    }
}
