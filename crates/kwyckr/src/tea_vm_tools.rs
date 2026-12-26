use crate::MachineToolchains;
use crate::local_toolchain_advice::LocalToolchainAdvice;
use crate::web_services::JavaWebServices;
use std::path::PathBuf;

pub(crate) struct TeaVmTools;

impl TeaVmTools {
    const KEY: &'static str = "teavmHome";
    const EXAMPLE: &'static str = "<folder of the TeaVM 0.15.0 jars>";

    pub(crate) fn problem() -> Option<String> {
        let configured = MachineToolchains::current()
            .ok()
            .and_then(MachineToolchains::teavm_home);
        let missing = !JavaWebServices::teavm_installed();
        missing.then(|| Self::missing_message(configured))
    }

    pub(crate) fn missing_message(configured: Option<PathBuf>) -> String {
        match configured {
            Some(home) => format!(
                "toolchains.{} names {}, and that folder does not hold the TeaVM 0.15.0 jars",
                Self::KEY,
                home.display()
            ),
            None => format!(
                "the TeaVM 0.15.0 jars are not in the tool cache, and {} Or run `yckr --kw doctor --install`.",
                LocalToolchainAdvice::not_set(Self::KEY, Self::EXAMPLE)
            ),
        }
    }
}
