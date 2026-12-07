use std::error::Error;
use std::path::{Path, PathBuf};
use yckr_core::machine_config::MachineConfig;

pub(crate) struct OutsideEngine;

impl OutsideEngine {
    const KYCKR_KEY: &'static str = "engines.kyckr";
    const EXECUTE_BITS: u32 = 0o111;

    pub(crate) fn kyckr() -> Result<PathBuf, Box<dyn Error>> {
        let config = MachineConfig::load()?;
        let binary = config.kyckr_engine().ok_or_else(|| {
            format!(
                "the frontend tests need a kyckr engine built by KYCKR: set {} in {} to the absolute path of kyckr",
                Self::KYCKR_KEY,
                MachineConfig::SHOWN_PATH,
            )
        })?;
        Self::checked(binary)
    }

    fn checked(binary: &Path) -> Result<PathBuf, Box<dyn Error>> {
        if Self::is_executable(binary) {
            return Ok(binary.to_path_buf());
        }
        Err(format!(
            "{} names {} for {}, but that is not an executable file",
            MachineConfig::SHOWN_PATH,
            binary.display(),
            Self::KYCKR_KEY,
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
