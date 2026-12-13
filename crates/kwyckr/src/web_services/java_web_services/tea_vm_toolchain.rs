use std::ffi::OsString;
use std::path::{Path, PathBuf};
use yckr_core::failure::Failure;

pub(super) struct TeaVmToolchain {
    compiler: PathBuf,
    plugins: Vec<PathBuf>,
}

impl TeaVmToolchain {
    const SETTINGS_FAILURE: u16 = 1605;
    const MANAGED_FOLDER: &'static str = "teavm-0.15.0";
    const COMPILER_SUFFIX: &'static str = "-all.jar";
    const LIBRARY_EXTENSION: &'static str = "jar";

    pub(super) fn find() -> Option<Self> {
        let jars = Self::jars(&Self::home().ok()?);
        let (compilers, plugins): (Vec<PathBuf>, Vec<PathBuf>) =
            jars.into_iter().partition(|jar| Self::is_compiler(jar));
        let compiler = compilers.into_iter().next()?;
        Some(Self { compiler, plugins })
    }

    pub(super) fn home() -> Result<PathBuf, Failure> {
        let toolchains =
            crate::MachineToolchains::current().map_err(|error| Self::unreadable(&error))?;
        Self::home_from(toolchains.teavm_home())
    }

    fn home_from(configured: Option<PathBuf>) -> Result<PathBuf, Failure> {
        match configured {
            Some(home) => Ok(home),
            None => Self::managed_folder(),
        }
    }

    fn unreadable(error: &str) -> Failure {
        yckr_core::native_tool_failure::native_tool_failure(
            crate::KwyckrCode::from_number(Self::SETTINGS_FAILURE),
            error,
        )
    }

    pub(super) fn managed_folder() -> Result<PathBuf, Failure> {
        Ok(yckr_core::cache::root()?.join(Self::MANAGED_FOLDER))
    }

    pub(super) fn compiler(&self) -> &Path {
        &self.compiler
    }

    pub(super) fn tool_class_path(&self) -> OsString {
        let entries = self.plugins.iter().chain([&self.compiler]);
        std::env::join_paths(entries).unwrap_or_default()
    }

    pub(super) fn identity(&self) -> Vec<u8> {
        let names = self.plugins.iter().chain([&self.compiler]);
        names
            .map(|jar| jar.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n")
            .into_bytes()
    }

    fn jars(home: &Path) -> Vec<PathBuf> {
        let entries = std::fs::read_dir(home).into_iter().flatten().flatten();
        let mut jars: Vec<PathBuf> = entries
            .map(|entry| entry.path())
            .filter(|path| Self::is_library(path))
            .collect();
        jars.sort();
        jars
    }

    fn is_library(path: &Path) -> bool {
        path.extension() == Some(std::ffi::OsStr::new(Self::LIBRARY_EXTENSION))
    }

    fn is_compiler(jar: &Path) -> bool {
        jar.to_string_lossy().ends_with(Self::COMPILER_SUFFIX)
    }
}

#[cfg(test)]
mod tests {
    use super::TeaVmToolchain;
    use std::path::PathBuf;

    #[test]
    fn without_a_teavm_home_the_jars_come_from_the_cache() {
        let managed = yckr_core::cache::root()
            .unwrap_or_else(|failure| panic!("cache root: {failure}"))
            .join("teavm-0.15.0");
        assert_eq!(
            TeaVmToolchain::home_from(None).unwrap_or_else(|failure| panic!("home: {failure}")),
            managed
        );
    }

    #[test]
    fn a_configured_teavm_home_wins() {
        assert_eq!(
            TeaVmToolchain::home_from(Some(PathBuf::from("/opt/teavm")))
                .unwrap_or_else(|failure| panic!("home: {failure}")),
            PathBuf::from("/opt/teavm")
        );
    }
}
