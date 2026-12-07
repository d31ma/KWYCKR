use std::error::Error;
use std::path::{Path, PathBuf};

pub(crate) struct OutsideEngine;

impl OutsideEngine {
    const SETTINGS_FOLDER: &'static str = ".yckr";
    const SETTINGS_FILE: &'static str = "config.json";
    const SHOWN_FILE: &'static str = "~/.yckr/config.json";
    const ENGINES_KEY: &'static str = "engines";
    #[cfg(windows)]
    const HOME_VARIABLE: &'static str = "USERPROFILE";
    #[cfg(not(windows))]
    const HOME_VARIABLE: &'static str = "HOME";
    const EXECUTE_BITS: u32 = 0o111;

    pub(crate) fn path(name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let home = std::env::var_os(Self::HOME_VARIABLE)
            .ok_or_else(|| format!("{} is not set", Self::HOME_VARIABLE))?;
        let file = Path::new(&home)
            .join(Self::SETTINGS_FOLDER)
            .join(Self::SETTINGS_FILE);
        let text = std::fs::read_to_string(&file).map_err(|error| {
            format!(
                "the frontend tests need a kyckr engine built by KYCKR: write {} with {{\"{}\": {{\"{name}\": \"<path to {name}>\"}}}} ({error})",
                Self::SHOWN_FILE,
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
        Self::checked(name, PathBuf::from(value))
    }

    fn checked(name: &str, binary: PathBuf) -> Result<PathBuf, Box<dyn Error>> {
        if Self::is_executable(&binary) {
            return Ok(binary);
        }
        Err(format!(
            "{} names {} for \"{}\".\"{name}\", but that is not an executable file",
            Self::SHOWN_FILE,
            binary.display(),
            Self::ENGINES_KEY,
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
