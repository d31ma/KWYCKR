use super::html_attribute::HtmlAttribute;
use super::html_member::HtmlMember;
use crate::{Failure, KwyckrCode};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use yckr_core::failure::diagnostic;

#[derive(Debug, Default)]
pub(super) struct HtmlAttributes {
    text: String,
}

impl HtmlAttributes {
    const MANIFEST: &'static str = "client/manifest.json";
    const MEMBER: &'static str = "/tac/html";
    const MOST: usize = 16;
    const ELEMENT: &'static str = "<html";
    const TAG_END: char = '>';
    const LIST_RULE: &'static str = "Write a list of at most 16 attributes, each with a text name and a text value, such as \"html\": {\"attributes\": [{\"name\": \"w-theme\", \"value\": \"auto\"}]}.";
    const ONCE_RULE: &'static str = "Write each name once.";

    pub(super) fn read(project_root: &Path) -> Result<Self, Failure> {
        let member = Self::member(&Self::manifest(project_root))?;
        Self::check_count(&member.attributes)?;
        member.attributes.iter().try_for_each(Self::check)?;
        Self::check_repeats(&member.attributes)?;
        Ok(Self {
            text: member.attributes.iter().map(HtmlAttribute::text).collect(),
        })
    }

    pub(super) fn written_on(&self, html: &str) -> String {
        let end = html
            .find(Self::ELEMENT)
            .and_then(|start| html[start..].find(Self::TAG_END).map(|at| start + at));
        let (before, after) = html.split_at(end.unwrap_or(html.len()));
        [before, self.text.as_str(), after].concat()
    }

    fn manifest(project_root: &Path) -> Value {
        std::fs::read(project_root.join(Self::MANIFEST))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or(Value::Null)
    }

    fn member(manifest: &Value) -> Result<HtmlMember, Failure> {
        manifest
            .pointer(Self::MEMBER)
            .map_or(Ok(HtmlMember::default()), |member| {
                HtmlMember::deserialize(member)
            })
            .map_err(|error| Self::refusal(&error.to_string(), Self::LIST_RULE))
    }

    fn check_count(attributes: &[HtmlAttribute]) -> Result<(), Failure> {
        if attributes.len() <= Self::MOST {
            return Ok(());
        }
        let found = format!("it has {} attributes", attributes.len());
        Err(Self::refusal(&found, Self::LIST_RULE))
    }

    fn check(attribute: &HtmlAttribute) -> Result<(), Failure> {
        attribute.problem().map_or(Ok(()), |rule| {
            Err(Self::refusal(&Self::entry(attribute), rule))
        })
    }

    fn check_repeats(attributes: &[HtmlAttribute]) -> Result<(), Failure> {
        let mut names = BTreeSet::new();
        attributes
            .iter()
            .find(|attribute| !names.insert(attribute.name.as_str()))
            .map_or(Ok(()), |repeated| {
                Err(Self::refusal(&Self::entry(repeated), Self::ONCE_RULE))
            })
    }

    fn entry(attribute: &HtmlAttribute) -> String {
        format!("the attribute {:?}", attribute.name)
    }

    fn refusal(found: &str, rule: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1601),
            format!("Manifest tac.html.attributes is not valid: {found}. {rule}"),
            None,
            None,
        ))
    }
}
