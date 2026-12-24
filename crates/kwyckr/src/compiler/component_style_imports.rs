use super::component_style_boundary::ComponentStyleBoundary;
use super::css_rule::CssRule;
use super::css_rules::CssRules;
use super::css_token::CssToken;
use super::css_tokens::CssTokens;
use super::style_file::StyleFile;
use crate::Failure;
use crate::KwyckrCode;
use std::collections::BTreeMap;
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::style_path::StylePath;
use yckr_core::without_bom::without_bom;

pub(super) struct ComponentStyleImports<'a> {
    snapshot: &'a Path,
    shared: BTreeMap<String, String>,
}

impl<'a> ComponentStyleImports<'a> {
    const CODE: u16 = 1418;
    const IMPORT: &'static str = "@import";
    const LEADING: [&'static str; 2] = ["@charset", "@layer"];
    const QUOTES: [char; 2] = ['"', '\''];
    const ROOT: &'static str = "/";
    const FORM: &'static str =
        "An import holds one quoted path and nothing else: @import \"/shared/styles/name.css\";";
    const PLACE: &'static str = "An import stands before every other rule.";
    const NESTED: &'static str = "A shared component style cannot import another stylesheet.";
    const HELP: &'static str = "Write @import \"/shared/styles/name.css\"; at the top of view.css. The build puts the rules of client/shared/styles/name.css inside the scope of the component. Each component that uses the style imports it.";

    pub(super) fn new(snapshot: &'a Path) -> Self {
        Self {
            snapshot,
            shared: BTreeMap::new(),
        }
    }

    pub(super) fn into_shared(self) -> BTreeMap<String, String> {
        self.shared
    }

    pub(super) fn expand(&mut self, path: &str, source: &str) -> Result<String, Failure> {
        let tokens = CssTokens::read(source).map_err(|detail| Self::failure(path, 0..0, detail))?;
        let rules = CssRules::read(&tokens).map_err(|detail| Self::failure(path, 0..0, detail))?;
        if !tokens.iter().any(Self::is_import) {
            return Ok(String::from(source));
        }
        Self::check_places(path, &rules)?;
        self.expand_rules(path, source, &rules)
    }

    fn check_places(path: &str, rules: &[CssRule<'_>]) -> Result<(), Failure> {
        let leading = rules.iter().take_while(|rule| Self::is_leading(rule));
        rules
            .iter()
            .skip(leading.count())
            .flat_map(Self::rule_tokens)
            .find(|token| Self::is_import(token))
            .map_or(Ok(()), |token| {
                Err(Self::failure(path, token.start..token.end, Self::PLACE))
            })
    }

    fn rule_tokens<'r>(rule: &'r CssRule<'r>) -> impl Iterator<Item = &'r CssToken<'r>> {
        rule.header.iter().chain(rule.body.unwrap_or_default())
    }

    fn is_leading(rule: &CssRule<'_>) -> bool {
        let first = rule.header.first();
        let named = first.is_some_and(|token| Self::LEADING.contains(&token.text));
        rule.body.is_none() && (named || first.is_some_and(Self::is_import))
    }

    fn is_import(token: &CssToken<'_>) -> bool {
        token.text.eq_ignore_ascii_case(Self::IMPORT)
    }

    fn expand_rules(
        &mut self,
        path: &str,
        source: &str,
        rules: &[CssRule<'_>],
    ) -> Result<String, Failure> {
        let next = rules.iter().skip(1).map(|rule| rule.start);
        rules
            .iter()
            .zip(next.chain([source.len()]))
            .map(|(rule, end)| self.expand_rule(path, &source[rule.start..end], rule))
            .collect()
    }

    fn expand_rule(
        &mut self,
        path: &str,
        text: &str,
        rule: &CssRule<'_>,
    ) -> Result<String, Failure> {
        if !rule.header.first().is_some_and(Self::is_import) {
            return Ok(String::from(text));
        }
        let shared = self.shared_source(path, rule)?;
        Ok(format!("{}\n", shared.trim_end()))
    }

    fn shared_source(&mut self, path: &str, rule: &CssRule<'_>) -> Result<String, Failure> {
        let place = rule.start..rule.header.last().map_or(rule.start, |token| token.end);
        let shared =
            Self::shared_path(rule).map_err(|detail| Self::failure(path, place.clone(), detail))?;
        if let Some(source) = self.shared.get(&shared) {
            return Ok(source.clone());
        }
        let source = self
            .read(&shared)
            .map_err(|detail| Self::failure(path, place, &format!("'{shared}': {detail}")))?;
        Self::check_shared(&format!("client{shared}"), &source)?;
        self.shared.insert(shared, source.clone());
        Ok(source)
    }

    fn shared_path(rule: &CssRule<'_>) -> Result<String, &'static str> {
        let [_, path] = rule.header else {
            return Err(Self::FORM);
        };
        let source = Self::unquoted(path.text).ok_or(Self::FORM)?;
        StylePath::imported(Self::ROOT, source)
    }

    fn unquoted(text: &str) -> Option<&str> {
        Self::QUOTES
            .iter()
            .find_map(|quote| text.strip_prefix(*quote)?.strip_suffix(*quote))
    }

    fn read(&self, shared: &str) -> Result<String, String> {
        let bytes = StyleFile::read(self.snapshot, shared)?;
        let source = String::from_utf8(bytes).map_err(|error| error.to_string())?;
        Ok(String::from(without_bom(&source)))
    }

    fn check_shared(path: &str, source: &str) -> Result<(), Failure> {
        ComponentStyleBoundary::validate(path, source)?;
        CssTokens::read(source)
            .unwrap_or_default()
            .iter()
            .find(|token| Self::is_import(token))
            .map_or(Ok(()), |token| {
                Err(Self::failure(path, token.start..token.end, Self::NESTED))
            })
    }

    fn failure(path: &str, place: std::ops::Range<usize>, detail: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!("Cannot import a shared style in '{path}': {detail}"),
            Some(String::from(Self::HELP)),
            source_span(path, place.start, place.end),
        ))
    }
}
