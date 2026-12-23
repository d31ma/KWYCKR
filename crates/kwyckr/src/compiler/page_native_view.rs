use super::page_head::PageHead;
use crate::native_view::{NativeToolkit, NativeViewKeys};
use crate::template::{ComponentRegistry, NativeViewUse, ShippedScript};
use yckr_core::native_site::SiteSettings;

pub(super) struct PageNativeView;

impl PageNativeView {
    pub(super) const PATH: &'static str = ".tachyon/native-view.js";
    pub(super) const KEYS_PATH: &'static str = NativeViewKeys::PATH;
    const KEY_SEPARATOR: &'static str = "/";
    const SCRIPT_TAG: &'static str =
        r#"<script type="module" src="/.tachyon/native-view.js" data-tachyon-runtime></script>"#;
    const ELEMENT_MARK: &'static str = "<native-view";
    const TEMPLATE_MARK: &'static str = "\"native-view\"";
    const BUILDER: &'static str = include_str!("../template/native-view-builder.js");
    const RUNTIME: &'static str = include_str!("../template/native-view-runtime.js");

    pub(super) fn drawn_for(
        target: Option<yckr_contracts::NativeTarget>,
        site: &SiteSettings,
    ) -> bool {
        let turned_off = site.native_views == Some(false);
        !turned_off && target.and_then(NativeToolkit::for_target).is_some()
    }

    pub(super) fn shipped(drawn: bool, components: &ComponentRegistry) -> bool {
        drawn && Self::used_by(components)
    }

    pub(super) fn used_by(components: &ComponentRegistry) -> bool {
        !Self::keys(components).is_empty()
    }

    pub(super) fn keys(components: &ComponentRegistry) -> Vec<String> {
        components
            .names()
            .iter()
            .flat_map(|name| Self::component_keys(components, name))
            .collect()
    }

    pub(super) fn keys_json(components: &ComponentRegistry) -> Vec<u8> {
        serde_json::to_vec(&Self::keys(components)).unwrap_or_else(|_| unreachable!())
    }

    pub(super) fn with_tag(html: String, drawn: bool) -> String {
        if drawn && Self::page_uses(&html) {
            return PageHead::inject_before_runtime(&html, Self::SCRIPT_TAG);
        }
        html
    }

    pub(super) fn script() -> Vec<u8> {
        ShippedScript::compact(&[Self::BUILDER, "\n", Self::RUNTIME].concat()).into_bytes()
    }

    fn component_keys(components: &ComponentRegistry, name: &str) -> Vec<String> {
        components
            .get(name)
            .map(|component| NativeViewUse::all_in(&component.program().nodes))
            .unwrap_or_default()
            .iter()
            .map(|found| [name, &found.service, &found.view].join(Self::KEY_SEPARATOR))
            .collect()
    }

    fn page_uses(html: &str) -> bool {
        html.contains(Self::ELEMENT_MARK) || html.contains(Self::TEMPLATE_MARK)
    }
}
