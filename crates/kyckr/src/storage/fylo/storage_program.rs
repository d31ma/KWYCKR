use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub struct StorageProgram;

impl StorageProgram {
    pub const NAMES: [&'static str; 2] = ["byckr", "fylo"];
    const VERSION: &'static str = "version";

    #[must_use]
    pub fn name() -> &'static str {
        static CHOSEN: OnceLock<&'static str> = OnceLock::new();
        CHOSEN.get_or_init(Self::first_that_runs)
    }

    fn first_that_runs() -> &'static str {
        Self::NAMES
            .into_iter()
            .find(|name| Self::runs(name))
            .unwrap_or(Self::NAMES[0])
    }

    fn runs(name: &str) -> bool {
        Command::new(name)
            .arg(Self::VERSION)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }
}
