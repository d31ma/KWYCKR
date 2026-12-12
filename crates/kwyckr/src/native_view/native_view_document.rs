use super::native_node::NativeNode;
use super::native_view_error::NativeViewError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeViewDocument {
    pub version: u32,
    pub root: NativeNode,
}

impl NativeViewDocument {
    pub const VERSION: u32 = 1;

    pub fn parse(json: &str) -> Result<NativeViewDocument, NativeViewError> {
        let document = Self::read(json)?;
        Self::check_version(document)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| unreachable!())
    }

    fn read(json: &str) -> Result<NativeViewDocument, NativeViewError> {
        serde_json::from_str(json).map_err(|error| NativeViewError::InvalidDocument {
            reason: error.to_string(),
        })
    }

    fn check_version(document: NativeViewDocument) -> Result<NativeViewDocument, NativeViewError> {
        if document.version == Self::VERSION {
            return Ok(document);
        }
        Err(NativeViewError::InvalidDocument {
            reason: format!("unknown version {}", document.version),
        })
    }
}
