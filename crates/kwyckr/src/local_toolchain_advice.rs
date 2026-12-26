use crate::MachineToolchains;
use std::path::Path;

pub(crate) struct LocalToolchainAdvice;

impl LocalToolchainAdvice {
    pub(crate) fn not_set(key: &str, example: &str) -> String {
        let start = std::env::current_dir().unwrap_or_default();
        Self::not_set_from(&start, key, example)
    }

    pub(crate) fn not_set_from(start: &Path, key: &str, example: &str) -> String {
        format!(
            "toolchains.{key} is not set in an {} in {} or in a folder above it. Run `node scripts/machine-toolchains.mjs set {key} {example}` in the repository. The tests read no environment variable for this path.",
            MachineToolchains::FILE,
            start.display()
        )
    }
}
