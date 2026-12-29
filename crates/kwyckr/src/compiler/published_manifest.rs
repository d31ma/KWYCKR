use crate::Failure;
use crate::KwyckrCode;
use serde_json::Value;
use yckr_core::failure::diagnostic;
use yckr_core::native_config::{TacMember, WebAppManifest};

pub(super) struct PublishedManifest;

impl PublishedManifest {
    const SETTINGS: &'static str = "tac";
    const READ_AFTER_THE_BUILD: [&'static str; 3] = ["origin", "outgoing", "yon"];

    pub(super) fn from_source(source: &[u8]) -> Result<Vec<u8>, Failure> {
        let mut document: Value =
            serde_json::from_slice(source).map_err(|error| Self::refusal(&error))?;
        Self::remove_build_settings(&mut document);
        serde_json::to_vec_pretty(&document).map_err(|error| Self::refusal(&error))
    }

    fn remove_build_settings(document: &mut Value) {
        let settings = document
            .get_mut(Self::SETTINGS)
            .and_then(Value::as_object_mut);
        if let Some(members) = settings {
            members.retain(|name, _| Self::is_published(name));
        }
    }

    fn is_published(name: &str) -> bool {
        Self::READ_AFTER_THE_BUILD.contains(&name) || !TacMember::FRAMEWORK_MEMBERS.contains(&name)
    }

    fn refusal(error: &serde_json::Error) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1201),
            format!("Cannot publish {}: {error}", WebAppManifest::SOURCE_PATH),
            Some(String::from("Write the manifest as valid JSON.")),
            None,
        ))
    }
}
