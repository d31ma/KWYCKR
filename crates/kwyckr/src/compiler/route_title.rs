use super::title_piece::TitlePiece;
use crate::{Failure, KwyckrCode};
use serde_json::Value;
use yckr_core::failure::diagnostic;
use yckr_core::html_escape::html_attribute_escape;
use yckr_core::native_site::{PageMetadata, SiteSettings};

pub(super) struct RouteTitle {
    fixed: String,
    parts: Value,
}

impl RouteTitle {
    const DEFAULTS: &'static str = "";
    const SEPARATOR: char = '/';
    const NONE: &'static str = "This route has no path value.";
    const TAG: &'static str = "<title>";

    pub(super) fn read(site: &SiteSettings, route: &str) -> Result<Option<Self>, Failure> {
        let title = Self::declared(site, route).unwrap_or_default();
        let pieces = TitlePiece::read(&title);
        if !Self::is_filled(&pieces) {
            return Ok(None);
        }
        let segments: Vec<&str> = route.split(Self::SEPARATOR).collect();
        Self::check(route, &segments, &pieces)?;
        Ok(Some(Self {
            fixed: Self::fixed_text(site, &pieces),
            parts: pieces.iter().map(|piece| piece.part(&segments)).collect(),
        }))
    }

    pub(super) fn fixed_in(&self, declared: PageMetadata) -> PageMetadata {
        PageMetadata {
            title: Some(self.fixed.clone()),
            ..declared
        }
    }

    pub(super) fn written_on(&self, html: &str) -> String {
        let parts = html_attribute_escape(&self.parts.to_string());
        let tag = format!("<title data-path-title=\"{parts}\">");
        html.replacen(Self::TAG, &tag, 1)
    }

    fn declared(site: &SiteSettings, route: &str) -> Option<String> {
        site.metadata.for_route(route)?.title
    }

    fn is_filled(pieces: &[TitlePiece<'_>]) -> bool {
        pieces.iter().any(|piece| piece.name().is_some())
    }

    fn fixed_text(site: &SiteSettings, pieces: &[TitlePiece<'_>]) -> String {
        Self::declared(site, Self::DEFAULTS)
            .filter(|title| !Self::is_filled(&TitlePiece::read(title)))
            .unwrap_or_else(|| pieces.iter().map(TitlePiece::text).collect())
    }

    fn check(route: &str, segments: &[&str], pieces: &[TitlePiece<'_>]) -> Result<(), Failure> {
        pieces
            .iter()
            .filter_map(TitlePiece::name)
            .find(|name| !segments.iter().any(|part| TitlePiece::fills(part, name)))
            .map_or(Ok(()), |name| Err(Self::refusal(route, segments, name)))
    }

    fn refusal(route: &str, segments: &[&str], name: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1601),
            format!(
                "Manifest tac.metadata gives route '{route}' a title with {{{name}}}, which is not a path value of this route. {}",
                Self::known(segments)
            ),
            Some(String::from(
                "Write the name of a path part of the route: /docs/_topic has {topic}. To show braces as text, put a space inside them.",
            )),
            None,
        ))
    }

    fn known(segments: &[&str]) -> String {
        let names: Vec<String> = segments
            .iter()
            .filter_map(|segment| segment.strip_prefix('_'))
            .map(|name| format!("{{{name}}}"))
            .collect();
        if names.is_empty() {
            return String::from(Self::NONE);
        }
        format!("It has {}.", names.join(", "))
    }
}
