use std::path::PathBuf;

pub struct EnvironmentValue;

impl EnvironmentValue {
    #[must_use]
    pub fn path(name: &str) -> Option<PathBuf> {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    }

    #[must_use]
    pub fn truthy(name: &str) -> bool {
        std::env::var(name).is_ok_and(|value| matches!(value.as_str(), "1" | "true"))
    }
}
