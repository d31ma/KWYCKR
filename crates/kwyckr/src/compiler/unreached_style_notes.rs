use super::css_rule::CssRule;
use super::css_rules::CssRules;
use super::css_token::CssToken;
use super::css_tokens::CssTokens;
use super::unreached_selector::UnreachedSelector;
use crate::Failure;
use crate::KwyckrCode;
use crate::template::{ComponentDefinition, ComponentRegistry};
use std::collections::BTreeMap;
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::portable_path::PortablePath;
use yckr_diagnostics::Severity;

pub(super) struct UnreachedStyleNotes {
    path: String,
    source: String,
}

impl UnreachedStyleNotes {
    const CODE: u16 = 1417;
    const AT_RULE: char = '@';
    const GROUPS: [&'static str; 5] = [
        "@media",
        "@supports",
        "@layer",
        "@container",
        "@starting-style",
    ];
    const HELP: &'static str = "To style the component itself, write :scope. To style the whole page, put the rule in a stylesheet that tac.styles lists in client/manifest.json.";

    pub(super) fn of(
        components: &ComponentRegistry,
        shared: &BTreeMap<String, String>,
    ) -> Vec<String> {
        components
            .names()
            .iter()
            .filter_map(|name| components.get(name))
            .filter_map(Self::read)
            .chain(shared.iter().map(Self::shared))
            .flat_map(|style| style.notes())
            .collect()
    }

    fn shared((path, source): (&String, &String)) -> Self {
        Self {
            path: format!("client{path}"),
            source: source.clone(),
        }
    }

    fn read(component: &ComponentDefinition) -> Option<Self> {
        let style = component.style_path()?;
        let view = Path::new(&component.program().source_path);
        Some(Self {
            path: PortablePath::of(&view.with_file_name(style.file_name()?)),
            source: std::fs::read_to_string(style).ok()?,
        })
    }

    fn notes(&self) -> Vec<String> {
        let tokens = CssTokens::read(&self.source).unwrap_or_default();
        let mut found = Vec::new();
        self.collect(&tokens, &mut found);
        found.iter().map(|selector| self.note(selector)).collect()
    }

    fn collect(&self, tokens: &[CssToken<'_>], found: &mut Vec<UnreachedSelector>) {
        for rule in CssRules::read(tokens).unwrap_or_default() {
            self.collect_rule(&rule, found);
        }
    }

    fn collect_rule(&self, rule: &CssRule<'_>, found: &mut Vec<UnreachedSelector>) {
        let (Some(first), Some(body)) = (rule.header.first(), rule.body) else {
            return;
        };
        if Self::GROUPS.contains(&first.text.to_ascii_lowercase().as_str()) {
            return self.collect(body, found);
        }
        if !first.text.starts_with(Self::AT_RULE) {
            found.extend(self.selectors(rule.header));
        }
    }

    fn selectors(&self, header: &[CssToken<'_>]) -> Vec<UnreachedSelector> {
        UnreachedSelector::split(header)
            .into_iter()
            .filter_map(|selector| UnreachedSelector::read(&self.source, selector))
            .collect()
    }

    fn note(&self, selector: &UnreachedSelector) -> String {
        let mut warning = diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!(
                "The selector '{}' in {} starts above the component, so it never matches: a component style reaches only the elements of its component.",
                &self.source[selector.place.clone()],
                self.path
            ),
            Some(Self::help(selector)),
            source_span(&self.path, selector.place.start, selector.place.end),
        );
        warning.severity = Severity::Warning;
        Failure::one(warning).to_string().trim_end().to_owned()
    }

    fn help(selector: &UnreachedSelector) -> String {
        selector.reaching.as_ref().map_or_else(
            || String::from(Self::HELP),
            |reaching| {
                format!("Write '{reaching}'. In a component style, :scope is the component, and the part before it can name an element above it.")
            },
        )
    }
}
