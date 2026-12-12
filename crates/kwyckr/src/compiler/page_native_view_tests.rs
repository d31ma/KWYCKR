#![allow(clippy::expect_used)]

use super::page_native_view::PageNativeView;
use crate::template::ComponentRegistry;
use std::fs;
use std::path::Path;

struct NativePages;

impl NativePages {
    const PAGE: &'static str = "<html><head></head><body><main><p>Hello</p></main></body></html>";
    const NATIVE_PAGE: &'static str = "<html><head></head><body><native-view service=\"basket\" view=\"summary\"><p>Total</p></native-view></body></html>";

    fn registry(component: &str) -> ComponentRegistry {
        let root = tempfile::tempdir().expect("root");
        let path = root
            .path()
            .join("client/components/basket/counter/tac.html");
        Self::write(&path, component);
        ComponentRegistry::discover(root.path()).expect("components")
    }

    fn write(path: &Path, source: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, source).expect("write");
    }
}

#[test]
fn a_page_without_native_views_keeps_the_same_bytes() {
    assert_eq!(
        PageNativeView::with_tag(NativePages::PAGE.to_owned()),
        NativePages::PAGE
    );
}

#[test]
fn a_page_with_a_native_view_loads_the_native_view_script() {
    let html = PageNativeView::with_tag(NativePages::NATIVE_PAGE.to_owned());
    assert!(html.contains("src=\"/.tachyon/native-view.js\""), "{html}");
}

#[test]
fn components_with_native_views_give_one_key_each() {
    let registry = NativePages::registry(
        "<native-view service=\"basket\" view=\"summary\"><p>Total</p></native-view>",
    );
    assert_eq!(
        PageNativeView::keys(&registry),
        vec!["basket-counter/basket/summary".to_owned()]
    );
    assert!(PageNativeView::used_by(&registry));
}

#[test]
fn components_without_native_views_need_no_script() {
    let registry = NativePages::registry("<p>Total</p>");
    assert!(PageNativeView::keys(&registry).is_empty());
    assert!(!PageNativeView::used_by(&registry));
}

#[test]
fn the_shipped_script_holds_the_builder_and_the_runtime() {
    let script = String::from_utf8(PageNativeView::script()).expect("text");
    assert!(script.contains("NativeViewBuilder"), "builder");
    assert!(script.contains("__nativeViewEvent"), "runtime");
}
