use super::manifest_json::ManifestJson;
use super::page_head::PageHead;
use crate::{Failure, KwyckrCode};
use serde_json::Value;
use std::path::Path;
use yckr_core::failure::diagnostic;

#[derive(Debug)]
pub(super) struct RequestCredentials {
    tag: &'static str,
}

impl RequestCredentials {
    const MEMBER: &'static str = "/tac/outgoing/credentials";
    const OMIT: &'static str = "omit";
    const SAME_ORIGIN: &'static str = "same-origin";
    const NO_TAG: &'static str = "";
    const SAME_ORIGIN_TAG: &'static str =
        r#"<meta name="request-credentials" content="same-origin">"#;
    const HEAD_END: &'static str = "</head>";
    const RULE: &'static str = "Write \"omit\" to send no cookies, or \"same-origin\" to send cookies with page requests to the page's own origin, such as \"outgoing\": {\"credentials\": \"same-origin\"}.";

    pub(super) fn read(project_root: &Path) -> Result<Self, Failure> {
        let manifest = ManifestJson::read(project_root);
        let tag = manifest
            .pointer(Self::MEMBER)
            .map_or(Ok(Self::NO_TAG), Self::tag)?;
        Ok(Self { tag })
    }

    pub(super) fn written_on(&self, html: &str) -> String {
        PageHead::inject_before(html, Self::HEAD_END, self.tag)
    }

    fn tag(value: &Value) -> Result<&'static str, Failure> {
        match value.as_str() {
            Some(Self::OMIT) => Ok(Self::NO_TAG),
            Some(Self::SAME_ORIGIN) => Ok(Self::SAME_ORIGIN_TAG),
            _ => Err(Self::refusal(value)),
        }
    }

    fn refusal(value: &Value) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1601),
            format!(
                "Manifest tac.outgoing.credentials is not valid: it is {value}. {}",
                Self::RULE
            ),
            None,
            None,
        ))
    }
}
