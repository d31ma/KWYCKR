use axum::http::header::CONTENT_DISPOSITION;
use axum::http::{HeaderMap, HeaderValue};
use cap_std::fs::Dir;
use serde_json::Value;
use std::sync::Arc;
use yckr_core::content_security_policy::ContentSecurityPolicy;
use yckr_core::safety::DeclaredHosts;
use yckr_serve::header_names::HeaderNames;

#[derive(Clone, Debug, Default)]
pub(crate) struct FileFraming {
    stores: Arc<Vec<String>>,
    policy: Option<HeaderValue>,
}

impl FileFraming {
    const MANIFEST: &'static str = "client/manifest.json";
    const STORES_POINTER: &'static str = "/tac/frames/files";
    const NO_ANCESTORS: &'static str = "frame-ancestors 'none'";
    const SELF_ANCESTORS: &'static str = "frame-ancestors 'self'";
    const FRAME_ANCESTORS: &'static str = "frame-ancestors";
    const SAME_ORIGIN: &'static str = "SAMEORIGIN";
    const INLINE: &'static str = "inline";

    pub(crate) fn for_project(project: &Dir, hosts: &DeclaredHosts) -> Self {
        let manifest = Self::manifest(project);
        Self::new(Self::listed_stores(&manifest), hosts)
    }

    pub(crate) fn new(stores: Vec<String>, hosts: &DeclaredHosts) -> Self {
        let policy = ContentSecurityPolicy::server(&hosts.connect_sources())
            .replace(Self::NO_ANCESTORS, Self::SELF_ANCESTORS);
        Self {
            stores: Arc::new(stores),
            policy: HeaderValue::from_str(&policy).ok(),
        }
    }

    pub(crate) fn apply(&self, store: Option<&str>, headers: &mut HeaderMap) {
        let framed = self.frames(store, headers);
        let policy = Self::framed_policy(self.policy.clone(), headers);
        let changes = Self::changes(framed, policy);
        Self::write(changes, headers);
    }

    fn manifest(project: &Dir) -> Value {
        project
            .read_to_string(Self::MANIFEST)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or(Value::Null)
    }

    fn listed_stores(manifest: &Value) -> Vec<String> {
        manifest
            .pointer(Self::STORES_POINTER)
            .and_then(Value::as_array)
            .map(|names| {
                names
                    .iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn frames(&self, store: Option<&str>, headers: &HeaderMap) -> bool {
        let checks = [
            self.lists(store),
            Self::is_inline(headers),
            Self::allows_same_origin(headers),
            Self::has_no_ancestors_rule(headers),
        ];
        checks == [true; 4]
    }

    fn lists(&self, store: Option<&str>) -> bool {
        let Some(store) = store else {
            return false;
        };
        self.stores.contains(&String::from(store))
    }

    fn is_inline(headers: &HeaderMap) -> bool {
        Self::text(headers, &CONTENT_DISPOSITION).is_some_and(|value| {
            value
                .trim_start()
                .to_ascii_lowercase()
                .starts_with(Self::INLINE)
        })
    }

    fn allows_same_origin(headers: &HeaderMap) -> bool {
        Self::text(headers, &HeaderNames::X_FRAME_OPTIONS)
            .is_none_or(|value| value.trim().eq_ignore_ascii_case(Self::SAME_ORIGIN))
    }

    fn has_no_ancestors_rule(headers: &HeaderMap) -> bool {
        Self::text(headers, &HeaderNames::CONTENT_SECURITY_POLICY)
            .is_none_or(|value| !value.to_ascii_lowercase().contains(Self::FRAME_ANCESTORS))
    }

    fn text<'a>(headers: &'a HeaderMap, name: &axum::http::HeaderName) -> Option<&'a str> {
        headers.get(name).and_then(|value| value.to_str().ok())
    }

    fn changes(
        framed: bool,
        policy: Option<HeaderValue>,
    ) -> Vec<(axum::http::HeaderName, HeaderValue)> {
        if !framed {
            return Vec::new();
        }
        let option = (
            HeaderNames::X_FRAME_OPTIONS,
            HeaderValue::from_static(Self::SAME_ORIGIN),
        );
        let policy = policy.map(|value| (HeaderNames::CONTENT_SECURITY_POLICY, value));
        std::iter::once(option).chain(policy).collect()
    }

    fn write(changes: Vec<(axum::http::HeaderName, HeaderValue)>, headers: &mut HeaderMap) {
        for (name, value) in changes {
            headers.insert(name, value);
        }
    }

    fn framed_policy(default: Option<HeaderValue>, headers: &HeaderMap) -> Option<HeaderValue> {
        let Some(own) = Self::text(headers, &HeaderNames::CONTENT_SECURITY_POLICY) else {
            return default;
        };
        HeaderValue::from_str(&format!("{own}; {}", Self::SELF_ANCESTORS)).ok()
    }
}
