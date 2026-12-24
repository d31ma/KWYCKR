use super::html_attribute::HtmlAttribute;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HtmlMember {
    #[serde(default)]
    pub(super) attributes: Vec<HtmlAttribute>,
}
