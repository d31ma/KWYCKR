use std::error::Error;
use std::path::{Path, PathBuf};

pub(crate) struct OutsideEngine;

impl OutsideEngine {
    const SETTINGS_FOLDER: &'static str = ".yckr";
    const SETTINGS_FILE: &'static str = "config.json";
    const SHOWN_FILE: &'static str = "~/.yckr/config.json";
    const ENGINES_KEY: &'static str = "engines";
    const FORMAT_KEY: &'static str = "format";
    const FORMAT: u32 = 1;
    #[cfg(windows)]
    const HOME_VARIABLE: &'static str = "USERPROFILE";
    #[cfg(not(windows))]
    const HOME_VARIABLE: &'static str = "HOME";
    const EXECUTE_BITS: u32 = 0o111;
    const VARIABLE_SUFFIX: &'static str = "_BIN";

    pub(crate) fn path(name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let named = std::env::var_os(Self::variable(name));
        Self::chosen(name, named)
    }

    pub(crate) const REQUIRE_VARIABLE: &'static str = "KWYCKR_REQUIRE_REAL_BACKEND";

    pub(crate) fn required_or_skipped(
        name: &str,
        test: &str,
    ) -> Result<Option<PathBuf>, Box<dyn Error>> {
        let required = std::env::var_os(Self::REQUIRE_VARIABLE).is_some();
        Self::decided(Self::path(name), required, test)
    }

    pub(crate) fn decided(
        found: Result<PathBuf, Box<dyn Error>>,
        required: bool,
        test: &str,
    ) -> Result<Option<PathBuf>, Box<dyn Error>> {
        match (found, required) {
            (Ok(engine), _) => Ok(Some(engine)),
            (Err(error), true) => Err(error),
            (Err(error), false) => {
                eprintln!(
                    "skipped: {test} needs a real kyckr engine ({error}); set {} to require it",
                    Self::REQUIRE_VARIABLE
                );
                Ok(None)
            }
        }
    }

    pub(crate) fn variable(name: &str) -> String {
        format!("{}{}", name.to_uppercase(), Self::VARIABLE_SUFFIX)
    }

    pub(crate) fn chosen(
        name: &str,
        named: Option<std::ffi::OsString>,
    ) -> Result<PathBuf, Box<dyn Error>> {
        match named {
            Some(value) => Self::checked(PathBuf::from(value), &Self::variable(name)),
            None => Self::from_settings(name),
        }
    }

    fn from_settings(name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let home = std::env::var_os(Self::HOME_VARIABLE)
            .ok_or_else(|| format!("{} is not set", Self::HOME_VARIABLE))?;
        let file = Path::new(&home)
            .join(Self::SETTINGS_FOLDER)
            .join(Self::SETTINGS_FILE);
        let text = std::fs::read_to_string(&file).map_err(|error| {
            format!(
                "the frontend tests need a kyckr engine built by KYCKR: write {} with {{\"{}\": {}, \"{}\": {{\"{name}\": \"<path to {name}>\"}}}} ({error})",
                Self::SHOWN_FILE,
                Self::FORMAT_KEY,
                Self::FORMAT,
                Self::ENGINES_KEY,
            )
        })?;
        let settings: serde_json::Value = serde_json::from_str(&text)
            .map_err(|error| format!("{} is not valid JSON: {error}", Self::SHOWN_FILE))?;
        let value = settings[Self::ENGINES_KEY][name].as_str().ok_or_else(|| {
            format!(
                "{} has no \"{}\".\"{name}\" path for the frontend tests",
                Self::SHOWN_FILE,
                Self::ENGINES_KEY,
            )
        })?;
        let source = format!("{} \"{}\".\"{name}\"", Self::SHOWN_FILE, Self::ENGINES_KEY);
        Self::checked(PathBuf::from(value), &source)
    }

    fn checked(binary: PathBuf, source: &str) -> Result<PathBuf, Box<dyn Error>> {
        if Self::is_executable(&binary) {
            return Ok(binary);
        }
        Err(format!(
            "{source} names {}, but that is not an executable file",
            binary.display(),
        )
        .into())
    }

    fn is_executable(binary: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::metadata(binary).is_ok_and(|metadata| {
            metadata.is_file() && metadata.permissions().mode() & Self::EXECUTE_BITS != 0
        })
    }
}
