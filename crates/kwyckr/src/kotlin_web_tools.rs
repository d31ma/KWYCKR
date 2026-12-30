use crate::MachineToolchains;
use crate::kotlin_web_compiler::KotlinWebCompiler;
use crate::local_toolchain_advice::LocalToolchainAdvice;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub(crate) struct KotlinWebTools {
    pub(crate) library: Option<PathBuf>,
    pub(crate) compiler_version: Option<String>,
}

impl KotlinWebTools {
    const LIBRARY_KEY: &'static str = "kotlinWasmStdlib";
    const LIBRARY_EXAMPLE: &'static str = "<folder>/kotlin-stdlib-wasm-js-2.1.10.klib";
    const LIBRARY_PREFIX: &'static str = "kotlin-stdlib-wasm-js-";

    pub(crate) fn installed_problem() -> Option<String> {
        static PROBLEM: OnceLock<Option<String>> = OnceLock::new();
        PROBLEM.get_or_init(|| Self::installed().problem()).clone()
    }

    fn installed() -> Self {
        let toolchains = MachineToolchains::current().ok();
        Self {
            library: toolchains.and_then(MachineToolchains::kotlin_wasm_stdlib),
            compiler_version: Self::installed_compiler_version(),
        }
    }

    fn installed_compiler_version() -> Option<String> {
        let line = KotlinWebCompiler::installed_version_line()?;
        KotlinWebCompiler::version_in(&line).map(String::from)
    }

    pub(crate) fn problem(&self) -> Option<String> {
        let Some(library) = &self.library else {
            return Some(LocalToolchainAdvice::not_set(
                Self::LIBRARY_KEY,
                Self::LIBRARY_EXAMPLE,
            ));
        };
        Self::library_file_problem(library).or_else(|| self.compiler_problem(library))
    }

    fn library_file_problem(library: &Path) -> Option<String> {
        let missing = !library.is_file();
        missing.then(|| {
            format!(
                "toolchains.{} names {}, and that file does not exist",
                Self::LIBRARY_KEY,
                library.display()
            )
        })
    }

    fn compiler_problem(&self, library: &Path) -> Option<String> {
        let wanted = Self::library_version(library).unwrap_or(KotlinWebCompiler::NEEDED_VERSION);
        let Some(found) = &self.compiler_version else {
            return Some(format!(
                "{} {wanted} is not on PATH, and {} needs it",
                KotlinWebCompiler::PROGRAM,
                library.display()
            ));
        };
        let differs = wanted != found;
        differs.then(|| {
            format!(
                "{} is version {found}, but {} needs version {wanted}. Put {} {wanted} first on PATH, or set toolchains.{} to the library of version {found}",
                KotlinWebCompiler::PROGRAM,
                library.display(),
                KotlinWebCompiler::PROGRAM,
                Self::LIBRARY_KEY
            )
        })
    }

    fn library_version(library: &Path) -> Option<&str> {
        let name = library.file_stem()?.to_str()?;
        name.strip_prefix(Self::LIBRARY_PREFIX)
    }
}
