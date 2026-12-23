#![allow(clippy::expect_used)]

use crate::{BuildOptions, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::Path;
use yckr_contracts::NativeTarget;

struct NativeViewBuild;

impl NativeViewBuild {
    const MANIFEST: &'static str = r#"{"name":"Native View Build","start_url":"/","tac":{"application":{"id":"dev.kwyckr.native-view-build","version":"1.0.0"}}}"#;
    const PAGE: &'static str = "<basket-counter /><basket-total />";
    const COUNTER: &'static str = r#"<native-view view="basket.summary"><p>Total: {basket.total}</p><button on:click="basket.add()">Add one</button></native-view>"#;
    const TOTAL: &'static str =
        r#"<p>{basket.total}</p><button on:click="basket.add()">Add</button>"#;
    const SERVICE: &'static str = "@Service\nexport default class BasketService {\n  total = 0;\n  add() {\n    this.total += 1;\n  }\n  summary(/** @type {NativeViewBuilder} */ view) {\n    return view.verticalStack(\"root\", [\n      view.text(\"total\", `Total: ${this.total}`),\n      view.button(\"addOne\", \"Add one\").onTap(\"add\"),\n    ]);\n  }\n}\n";
    const SCRIPT: &'static str = "dist/.tachyon/native-view.js";
    const KEYS: &'static str = "dist/.tachyon/native-view-keys.json";
    const INDEX: &'static str = "dist/index.html";
    const TAG: &'static str = "src=\"/.tachyon/native-view.js\"";
    const KEY: &'static str = "basket-counter/basket/summary";

    fn project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), "client/manifest.json", Self::MANIFEST);
        Self::write(root.path(), "client/pages/view.html", Self::PAGE);
        Self::write(
            root.path(),
            "client/components/basket/counter/view.html",
            Self::COUNTER,
        );
        Self::write(
            root.path(),
            "client/components/basket/total/view.html",
            Self::TOTAL,
        );
        Self::write(
            root.path(),
            "client/services/BasketService.js",
            Self::SERVICE,
        );
        root
    }

    fn declare_native_views(root: &Path, enabled: bool) {
        let member = format!(r#""tac":{{"nativeViews":{{"enabled":{enabled}}},"#);
        let manifest = Self::MANIFEST.replace(r#""tac":{"#, &member);
        Self::write(root, "client/manifest.json", &manifest);
    }

    async fn built_for_macos(root: &Path) -> String {
        let project = ProjectDiscovery::discover(root).expect("discover");
        let options = BuildOptions::default();
        WebCompiler::build_project_for_native(&project, &options, NativeTarget::Macos)
            .await
            .expect("macOS build");
        Self::index(root)
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, source).expect("write");
    }

    fn index(root: &Path) -> String {
        fs::read_to_string(root.join(Self::INDEX)).expect("index")
    }
}

#[tokio::test]
async fn a_web_build_ships_the_html_and_no_view_script() {
    let root = NativeViewBuild::project();
    let project = ProjectDiscovery::discover(root.path()).expect("discover");
    WebCompiler::build_project_async(&project, &BuildOptions::default())
        .await
        .expect("web build");
    assert!(!root.path().join(NativeViewBuild::SCRIPT).exists());
    assert!(!root.path().join(NativeViewBuild::KEYS).exists());
    assert!(!NativeViewBuild::index(root.path()).contains(NativeViewBuild::TAG));
}

#[tokio::test]
async fn a_macos_build_ships_the_view_script_and_keys() {
    let root = NativeViewBuild::project();
    let project = ProjectDiscovery::discover(root.path()).expect("discover");
    WebCompiler::build_project_for_native(&project, &BuildOptions::default(), NativeTarget::Macos)
        .await
        .expect("macOS build");
    assert!(root.path().join(NativeViewBuild::SCRIPT).is_file());
    let keys = fs::read_to_string(root.path().join(NativeViewBuild::KEYS)).expect("keys");
    assert!(keys.contains(NativeViewBuild::KEY), "{keys}");
    assert!(NativeViewBuild::index(root.path()).contains(NativeViewBuild::TAG));
}

#[tokio::test]
async fn a_linux_build_ships_no_view_script() {
    let root = NativeViewBuild::project();
    let project = ProjectDiscovery::discover(root.path()).expect("discover");
    WebCompiler::build_project_for_native(&project, &BuildOptions::default(), NativeTarget::Linux)
        .await
        .expect("Linux build");
    assert!(!root.path().join(NativeViewBuild::SCRIPT).exists());
    assert!(!NativeViewBuild::index(root.path()).contains(NativeViewBuild::TAG));
}

#[tokio::test]
async fn a_macos_build_with_native_views_turned_off_shows_the_html() {
    let root = NativeViewBuild::project();
    NativeViewBuild::declare_native_views(root.path(), true);
    let drawn = NativeViewBuild::built_for_macos(root.path()).await;
    assert!(drawn.contains(NativeViewBuild::TAG), "{drawn}");
    NativeViewBuild::declare_native_views(root.path(), false);
    let plain = NativeViewBuild::built_for_macos(root.path()).await;
    assert!(!plain.contains(NativeViewBuild::TAG), "{plain}");
    assert!(!root.path().join(NativeViewBuild::SCRIPT).exists());
    assert!(!root.path().join(NativeViewBuild::KEYS).exists());
}
