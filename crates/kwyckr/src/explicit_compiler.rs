use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) struct ExplicitCompiler;

impl ExplicitCompiler {
    pub(crate) const FALLBACK: &'static str = "TAC_BIN";

    pub(crate) fn path(names: [&str; 2]) -> PathBuf {
        PathBuf::from(Self::first_set(names))
    }

    fn first_set(names: [&str; 2]) -> OsString {
        names
            .into_iter()
            .find_map(std::env::var_os)
            .unwrap_or_else(|| {
                panic!(
                    "{} or {} must name the explicit compiler",
                    names[0], names[1]
                )
            })
    }
}
