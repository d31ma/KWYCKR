use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) struct ExplicitCompiler;

impl ExplicitCompiler {
    pub(crate) const VARIABLE: &'static str = "KWYCKR_BIN";

    pub(crate) fn path(name: &str) -> PathBuf {
        let chosen = std::env::var_os(name);
        PathBuf::from(chosen.unwrap_or_else(|| Self::missing(name)))
    }

    fn missing(name: &str) -> OsString {
        panic!("{name} must name the explicit compiler")
    }
}
