use crate::MachineToolchains;
use crate::local_toolchain_advice::LocalToolchainAdvice;
use crate::program_probe::ProgramProbe;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub(crate) struct KotlinWebTools {
    pub(crate) library: Option<PathBuf>,
    pub(crate) compiler_version: Option<String>,
}

impl KotlinWebTools {
    const COMPILER: &'static str = "kotlinc-js";
    const VERSION_FLAG: &'static str = "-version";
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
        ProgramProbe::commands(Self::COMPILER).find_map(Self::reported_version)
    }

    fn reported_version(mut command: Command) -> Option<String> {
        let output = command
            .arg(Self::VERSION_FLAG)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .ok()?;
        Self::version_in(&String::from_utf8_lossy(&output.stderr))
    }

    pub(crate) fn version_in(report: &str) -> Option<String> {
        let mut words = report.split_whitespace();
        words.find(|word| *word == Self::COMPILER)?;
        words.next().map(String::from)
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
        let needed = Self::library_version(library);
        let wanted = needed.unwrap_or("the version of the library");
        let Some(found) = &self.compiler_version else {
            return Some(format!(
                "{} {wanted} is not on PATH, and {} needs it",
                Self::COMPILER,
                library.display()
            ));
        };
        let differs = needed.is_some_and(|needed| needed != found);
        differs.then(|| {
            format!(
                "{} is version {found}, but {} needs version {wanted}. Put {} {wanted} first on PATH, or set toolchains.{} to the library of version {found}",
                Self::COMPILER,
                library.display(),
                Self::COMPILER,
                Self::LIBRARY_KEY
            )
        })
    }

    fn library_version(library: &Path) -> Option<&str> {
        let name = library.file_stem()?.to_str()?;
        name.strip_prefix(Self::LIBRARY_PREFIX)
    }
}
