use serde_json::Value;
use std::path::Path;

pub(super) struct ManifestJson;

impl ManifestJson {
    const PATH: &'static str = "client/manifest.json";

    pub(super) fn read(project_root: &Path) -> Value {
        std::fs::read(project_root.join(Self::PATH))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null)
    }
}
