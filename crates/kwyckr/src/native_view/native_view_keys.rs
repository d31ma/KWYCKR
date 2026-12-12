use std::fs;
use std::path::Path;

pub struct NativeViewKeys;

impl NativeViewKeys {
    pub const PATH: &'static str = ".tachyon/native-view-keys.json";

    #[must_use]
    pub fn read(web_bundle: &Path) -> Vec<String> {
        fs::read(web_bundle.join(Self::PATH))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
}
