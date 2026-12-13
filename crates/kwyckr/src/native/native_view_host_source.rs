use serde::Serialize;
use yckr_core::quoted_string_escape::quoted_string_escape;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct NativeViewHostSource;

impl NativeViewHostSource {
    pub(super) const HOST_PLACEHOLDER: &'static str = "__NATIVE_VIEW_HOST__";
    pub(super) const KEYS_PLACEHOLDER: &'static str = "__NATIVE_VIEW_KEYS__";
    pub(super) const ENABLED_PLACEHOLDER: &'static str = "__NATIVE_VIEWS_ENABLED__";
    const ENABLED_TEXT: [&'static str; 2] = ["false", "true"];
    const EMPTY_LIST: &'static str = "[]";
    const SWIFT: &'static str = concat!(
        include_str!("native_view_host/NativeViewKind.swift"),
        include_str!("native_view_host/NativeViewProperties.swift"),
        include_str!("native_view_host/NativeViewEvents.swift"),
        include_str!("native_view_host/NativeViewNode.swift"),
        include_str!("native_view_host/NativeViewDocument.swift"),
        include_str!("native_view_host/NativeViewFrame.swift"),
        include_str!("native_view_host/NativeViewShowRequest.swift"),
        include_str!("native_view_host/NativeViewPatchRequest.swift"),
        include_str!("native_view_host/NativeViewFrameRequest.swift"),
        include_str!("native_view_host/NativeViewRemoveRequest.swift"),
        include_str!("native_view_host/NativeViewCheck.swift"),
        include_str!("native_view_host/NativeViewEvent.swift"),
        include_str!("native_view_host/NativeViewMessages.swift"),
        include_str!("native_view_host/NativeViewRenderer.swift"),
        include_str!("native_view_host/NativeViewLayer.swift"),
        include_str!("native_view_host/NativeViewContainer.swift"),
    );

    pub(super) const fn swift() -> &'static str {
        Self::SWIFT
    }

    pub(super) fn with_keys(source: &str, keys: &[String]) -> String {
        source
            .replace(Self::KEYS_PLACEHOLDER, &Self::keys(keys))
            .replace(Self::ENABLED_PLACEHOLDER, Self::enabled_text(keys))
    }

    fn enabled_text(keys: &[String]) -> &'static str {
        Self::ENABLED_TEXT[usize::from(!keys.is_empty())]
    }

    pub(super) fn keys<Key: Serialize>(keys: &[Key]) -> String {
        let list = serde_json::to_string(keys).unwrap_or_else(|_| String::from(Self::EMPTY_LIST));
        quoted_string_escape(&list)
    }
}

#[cfg(test)]
mod tests {
    use super::NativeViewHostSource;

    #[test]
    fn the_key_list_is_a_json_array_inside_a_swift_string() {
        let keys = NativeViewHostSource::keys(&["counter", "say \"hi\""]);
        assert_eq!(keys, r#"[\"counter\",\"say \\\"hi\\\"\"]"#);
    }

    #[test]
    fn no_keys_give_an_empty_list_and_turn_native_views_off() {
        let source =
            NativeViewHostSource::with_keys("__NATIVE_VIEW_KEYS__ __NATIVE_VIEWS_ENABLED__", &[]);
        assert_eq!(source, "[] false");
    }

    #[test]
    fn keys_turn_native_views_on() {
        let keys = vec!["counter/basket/summary".to_owned()];
        let source =
            NativeViewHostSource::with_keys("__NATIVE_VIEW_KEYS__ __NATIVE_VIEWS_ENABLED__", &keys);
        assert_eq!(source, r#"[\"counter/basket/summary\"] true"#);
    }

    #[test]
    fn the_swift_sources_name_the_key_placeholder_once() {
        let swift = NativeViewHostSource::swift();
        assert_eq!(
            swift
                .matches(NativeViewHostSource::KEYS_PLACEHOLDER)
                .count(),
            1
        );
        assert!(swift.contains("final class NativeViewLayer"));
        assert!(swift.contains("struct NativeViewRenderer: View"));
        assert!(swift.contains("globalThis.__nativeViewEvent"));
    }
}
