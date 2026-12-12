#![allow(clippy::expect_used)]

use super::{ClientViewRenderer, ComponentRegistry, Scope, ServiceRegistry, TemplateFrontend};
use crate::Failure;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

struct NativeViews;

impl NativeViews {
    const COMPONENT: &'static str = "client/components/basket/counter/tac.html";
    const SERVICE: &'static str = "client/services/BasketService.ts";
    const GOOD_SERVICE: &'static str = "@Service\nexport default class BasketService {\n  total = 0;\n  add(): void { this.total += 1; }\n  summary(view: NativeViewBuilder): NativeView {\n    return view.verticalStack(\"root\", [view.text(\"total\", `Total: ${this.total}`), view.button(\"add\", \"Add one\").onTap(\"add\")]);\n  }\n}\n";
    const GOOD_COMPONENT: &'static str = "<native-view service=\"basket\" view=\"summary\"><p>Total: {basket.total}</p><button on:click=\"basket.add()\">Add one</button></native-view>";

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, source).expect("write");
    }

    fn render(component: &str, service: &str) -> Result<(), Failure> {
        let root = tempfile::tempdir().expect("root");
        Self::write(root.path(), Self::COMPONENT, component);
        Self::write(root.path(), Self::SERVICE, service);
        let components = ComponentRegistry::discover(root.path()).expect("components");
        let services = ServiceRegistry::discover(root.path()).expect("services");
        let program = TemplateFrontend::compile(
            "<basket-counter />",
            "client/pages/tac.html",
            &components.names(),
        )
        .expect("page");
        ClientViewRenderer::new(&components, &services, &BTreeSet::new())
            .render(&program, "index.html", &Scope::new(), "/")
            .map(|_| ())
    }

    fn refused(component: &str, service: &str) -> String {
        Self::render(component, service)
            .expect_err("refused")
            .to_string()
    }
}

#[test]
fn a_native_view_with_a_builder_method_and_content_is_accepted() {
    NativeViews::render(NativeViews::GOOD_COMPONENT, NativeViews::GOOD_SERVICE).expect("accepted");
}

#[test]
fn a_native_view_naming_a_missing_service_is_refused() {
    let component = NativeViews::GOOD_COMPONENT.replace("service=\"basket\"", "service=\"cart\"");
    let text = NativeViews::refused(&component, NativeViews::GOOD_SERVICE);
    assert!(text.contains("KW1412"), "{text}");
}

#[test]
fn a_native_view_naming_a_missing_method_is_refused() {
    let component = NativeViews::GOOD_COMPONENT.replace("view=\"summary\"", "view=\"details\"");
    let text = NativeViews::refused(&component, NativeViews::GOOD_SERVICE);
    assert!(text.contains("KW1413"), "{text}");
}

#[test]
fn a_method_without_a_builder_is_not_a_view_method() {
    let service = NativeViews::GOOD_SERVICE.replace("view: NativeViewBuilder", "count: number");
    let text = NativeViews::refused(NativeViews::GOOD_COMPONENT, &service);
    assert!(text.contains("KW1413"), "{text}");
}

#[test]
fn a_native_view_without_content_is_refused() {
    let component = "<native-view service=\"basket\" view=\"summary\">  </native-view>";
    let text = NativeViews::refused(component, NativeViews::GOOD_SERVICE);
    assert!(text.contains("KW1414"), "{text}");
}
