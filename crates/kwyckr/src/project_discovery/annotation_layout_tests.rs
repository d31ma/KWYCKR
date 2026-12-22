#![allow(clippy::expect_used)]

use crate::{BuildOptions, Failure, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::{Path, PathBuf};

struct LayoutProject;

impl LayoutProject {
    const PAGE: &'static str = "client/pages/view.html";
    const APP_PAGE: &'static str = "<app-view />";
    const APP_VIEW: &'static str = "client/components/app/view/view.html";
    const APP_VIEW_TEXT: &'static str = "<main>Public</main>";
    const ORPHAN_MANIFEST: &'static str = "client/shared/old/tac.modules.json";
    const BASKET_MODULE: &'static str = "dist/.tachyon/services/BasketService.js";
    const BASKET_FIELDS: &'static str = "basketItemsDelegate;\npricingDelegate;\nproductsClient;";
    const NEEDS_ALL: &'static str = "@NeedsAll()";
    const NAMED_NEEDS: &'static str =
        "@Needs(BasketItemsDelegate, PricingDelegate, ProductsClient)";
    const BASKET_PARTS: [&'static str; 5] = [
        "class BasketItemsDelegate",
        "class PricingDelegate",
        "class ProductsClient",
        "constructor(basketItemsDelegate, pricingDelegate, productsClient)",
        "new BasketService(resolve('BasketItemsDelegate'),resolve('PricingDelegate'),resolve('ProductsClient'))",
    ];
    const PAGE_VIEW_MODULE: &'static str = "dist/.tachyon/services/PageViewService.js";
    const MONEY_ENTITY: &'static str = "client/entities/MoneyEntity.js";
    const MODELS_FILE: &'static str = "client/models/GuideService.ts";
    const LAYOUT_CODE: &'static str = "YC1310";
    const BRIDGE_NATIVE: &'static str = "client/services/BridgeService.cs";
    const BRIDGE_SOURCE: &'static str =
        "[Service]\npublic class BridgeService\n{\n    public int Doubled() => 2;\n}\n";
    const BRIDGE_DOUBLED: &'static str = "    public int Doubled";
    const BRIDGE_SPARE: &'static str = "    public int Spare() => 3;\n\n    public int Doubled";
    const VISIBILITY_ONLY: &'static str = r#"{"tac":{"dependencies":{"check":false},"names":{"check":false},"signatures":{"check":false},"constants":{"check":false},"types":{"check":false},"tests":{"check":false},"cohesion":{"check":false},"visibility":{"check":true}}}"#;
    const VISIBILITY_CODE: u16 = 1333;
    const UNUSED_SPARE: &'static str =
        "The method `Spare` in BridgeService is public, but nothing outside BridgeService uses it.";
    const GO_DATA_MODEL: &'static str = "package main\n\ntype Guide struct {\n\tTitle string `json:\"title\"`\n\tPages int    `json:\"pages\"`\n}\n";
    const GO_MODEL_WITH_BEHAVIOR: &'static str =
        "type Guide struct{}\n\nfunc (Guide) Title() string { return \"Guide\" }\n";
    const GO_MODEL_TEXT: &'static str = "Guide struct";
    const OUTPUT_FOLDER: &'static str = "dist";
    const GUIDE_VIEW: &'static str = "client/components/guide/view/view.html";

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, source).expect("source");
    }

    fn project() -> tempfile::TempDir {
        tempfile::tempdir().expect("project")
    }

    fn write_app_page(root: &Path) {
        Self::write(root, Self::PAGE, Self::APP_PAGE);
        Self::write(root, Self::APP_VIEW, Self::APP_VIEW_TEXT);
    }

    fn build(root: &Path) {
        let project = ProjectDiscovery::discover(root).expect("discovered project");
        WebCompiler::build_project(&project, &BuildOptions::default()).expect("build");
    }

    fn read(root: &Path, relative: &str) -> String {
        fs::read_to_string(root.join(relative)).expect("output module")
    }

    fn write_basket_roles(root: &Path, constructor: &str) {
        Self::write(root, Self::PAGE, "<basket-view hydrate=\"load\" />");
        Self::write(
            root,
            "client/components/basket/view/view.html",
            "<main>{basket.total}</main>",
        );
        Self::write(
            root,
            "client/services/BasketService.js",
            &format!(
                "@Service()\n{constructor}\nexport default class BasketService {{\n{}\ntotal = 0;\n}}",
                Self::BASKET_FIELDS
            ),
        );
        Self::write(
            root,
            "client/delegates/BasketItemsDelegate.js",
            "@Delegate()\nclass BasketItemsDelegate {\n_items = [];\n}",
        );
        Self::write(
            root,
            "client/delegates/PricingDelegate.js",
            "@Delegate()\nclass PricingDelegate {\n_price(items) { return items.length; }\n}",
        );
        Self::write(
            root,
            "client/remotes/ProductsClient.js",
            "@HTTPClient({\"adapter\":\"api\"})\nclass ProductsClient {\n@GetRequest(\"/api/products\")\nasync all() {}\n}",
        );
    }

    fn basket_module(constructor: &str) -> String {
        let root = Self::project();
        Self::write_basket_roles(root.path(), constructor);
        Self::build(root.path());
        Self::read(root.path(), Self::BASKET_MODULE)
    }

    fn missing_parts(module: &str) -> Vec<&'static str> {
        Self::BASKET_PARTS
            .into_iter()
            .filter(|part| !module.contains(part))
            .collect()
    }

    fn holds_role_annotations(module: &str) -> bool {
        module.contains("@Delegate") || module.contains("@Needs")
    }

    fn write_page_view_roles(root: &Path) {
        Self::write(root, Self::PAGE, "<page-view hydrate=\"load\" />");
        Self::write(
            root,
            "client/components/page/view/view.html",
            "<main>{pageView.value}</main>",
        );
        Self::write(
            root,
            "client/services/PageViewService.js",
            "@Service()\nexport default class PageViewService { value = 'client'; }",
        );
        Self::write(
            root,
            Self::MONEY_ENTITY,
            "@Entity({\"adapter\":\"money\"})\n@Table(\"money\")\nclass MoneyEntity {\n  @Id\n  id;\n}",
        );
    }

    fn write_guide_models(root: &Path) {
        Self::write(root, Self::PAGE, "<guide-view hydrate=\"load\" />");
        Self::write(root, Self::GUIDE_VIEW, "<main>{guideView.title}</main>");
        Self::write(
            root,
            "client/services/GuideViewService.js",
            "@Service()\nexport default class GuideViewService { title = 'Guide'; }",
        );
        Self::write(
            root,
            "client/models/Guide.ts",
            "export interface Guide {\n  title: string\n}\n",
        );
        Self::write(
            root,
            "client/models/Shelf.rs",
            "pub struct Shelf {\n    pub size: i64,\n}\n",
        );
        Self::write(
            root,
            "client/models/Shelf.dart",
            "class Shelf {\n  final int size;\n\n  const Shelf(this.size);\n}\n",
        );
        Self::write(
            root,
            "server/models/Shelf.py",
            "from dataclasses import dataclass\n\n\n@dataclass\nclass Shelf:\n    size: int\n",
        );
    }

    fn output_files(directory: &Path) -> Vec<PathBuf> {
        fs::read_dir(directory)
            .expect("output")
            .flatten()
            .flat_map(|entry| Self::files_below(entry.path()))
            .collect()
    }

    fn files_below(path: PathBuf) -> Vec<PathBuf> {
        if path.is_dir() {
            return Self::output_files(&path);
        }
        vec![path]
    }

    fn shows_a_model(path: &Path) -> bool {
        path.to_string_lossy().contains("models")
            || Self::holds(path, "interface Guide")
            || Self::holds(path, "Shelf")
    }

    fn shipped_models(root: &Path) -> Vec<PathBuf> {
        Self::output_files(&root.join(Self::OUTPUT_FOLDER))
            .into_iter()
            .filter(|path| Self::shows_a_model(path))
            .collect()
    }

    fn go_model_project(model: &str) -> tempfile::TempDir {
        let root = Self::project();
        Self::write(root.path(), Self::PAGE, "<guide-view />");
        Self::write(root.path(), Self::GUIDE_VIEW, "<main>Guide</main>");
        Self::write(root.path(), "client/models/Guide.go", model);
        root
    }

    fn holds(path: &Path, text: &str) -> bool {
        let bytes = fs::read(path).expect("output file");
        String::from_utf8_lossy(&bytes).contains(text)
    }

    fn files_holding(root: &Path, text: &str) -> Vec<PathBuf> {
        Self::output_files(&root.join(Self::OUTPUT_FOLDER))
            .into_iter()
            .filter(|path| Self::holds(path, text))
            .collect()
    }

    fn write_bridge(root: &Path, extension: &str) {
        Self::write(root, Self::PAGE, "<bridge-view />");
        Self::write(
            root,
            "client/components/bridge/view/view.html",
            "<button on:click=\"bridge.verify()\">Verify</button>",
        );
        Self::write(root, "client/manifest.json", Self::VISIBILITY_ONLY);
        Self::write(
            root,
            &format!("client/services/BridgeService.{extension}"),
            "@Service\nexport default class BridgeService {\n  verify() {\n    return this.doubled();\n  }\n}\n",
        );
        Self::write(root, Self::BRIDGE_NATIVE, Self::BRIDGE_SOURCE);
    }

    fn unused_member_messages(failure: &Failure) -> Vec<String> {
        failure
            .diagnostics()
            .iter()
            .filter(|problem| problem.code.number() == Self::VISIBILITY_CODE)
            .map(|problem| problem.message.clone())
            .collect()
    }

    fn bridge_with_spare_member(extension: &str) -> Vec<String> {
        let root = Self::project();
        Self::write_bridge(root.path(), extension);
        ProjectDiscovery::discover(root.path()).expect("captured script reaches C# member");
        let unused = Self::BRIDGE_SOURCE.replace(Self::BRIDGE_DOUBLED, Self::BRIDGE_SPARE);
        Self::write(root.path(), Self::BRIDGE_NATIVE, &unused);
        let failure = ProjectDiscovery::discover(root.path()).expect_err("unused member");
        Self::unused_member_messages(&failure)
    }
}

#[test]
fn orphan_module_manifests_are_rejected_during_project_discovery() {
    let root = LayoutProject::project();
    LayoutProject::write_app_page(root.path());
    LayoutProject::write(root.path(), LayoutProject::ORPHAN_MANIFEST, "{}");
    let failure = ProjectDiscovery::discover(root.path())
        .expect_err("orphan manifest")
        .to_string();
    assert!(failure.contains("no longer supported"), "{failure}");
    assert!(
        failure.contains(LayoutProject::ORPHAN_MANIFEST),
        "{failure}"
    );
}

#[test]
fn a_tac_service_with_needs_all_receives_helpers_and_injected_providers() {
    let module = LayoutProject::basket_module(LayoutProject::NEEDS_ALL);
    assert_eq!(
        LayoutProject::missing_parts(&module),
        Vec::<&str>::new(),
        "{module}"
    );
    assert!(!LayoutProject::holds_role_annotations(&module), "{module}");
}

#[test]
fn a_tac_service_with_named_needs_receives_helpers_and_injected_providers() {
    let module = LayoutProject::basket_module(LayoutProject::NAMED_NEEDS);
    assert_eq!(
        LayoutProject::missing_parts(&module),
        Vec::<&str>::new(),
        "{module}"
    );
    assert!(!LayoutProject::holds_role_annotations(&module), "{module}");
}

#[test]
fn tac_module_changes_are_captured_and_invalidate_output() {
    let root = LayoutProject::project();
    LayoutProject::write_page_view_roles(root.path());
    let project = ProjectDiscovery::discover(root.path()).expect("capture modules");
    LayoutProject::write(
        root.path(),
        LayoutProject::MONEY_ENTITY,
        "throw new Error('not captured');",
    );
    WebCompiler::build_project(&project, &BuildOptions::default())
        .expect("compile captured module");
    let script = LayoutProject::read(root.path(), LayoutProject::PAGE_VIEW_MODULE);
    assert!(script.contains("class MoneyEntity"));
    assert!(!script.contains("not captured"));
    assert!(!script.contains("@Entity"));
    LayoutProject::write(
        root.path(),
        LayoutProject::MONEY_ENTITY,
        "@Entity({\"adapter\":\"money\"})\n@Table(\"money_updated\")\nclass MoneyEntity {\n  @Id\n  id;\n}",
    );
    LayoutProject::build(root.path());
    let changed = LayoutProject::read(root.path(), LayoutProject::PAGE_VIEW_MODULE);
    assert_ne!(
        script, changed,
        "module metadata changes must invalidate output"
    );
    assert!(changed.contains("money_updated"));
}

#[test]
fn a_role_annotation_in_client_models_fails_project_discovery() {
    let root = LayoutProject::project();
    LayoutProject::write_app_page(root.path());
    LayoutProject::write(
        root.path(),
        LayoutProject::MODELS_FILE,
        "@Service\nexport default class GuideService {}\n",
    );
    let rendered = ProjectDiscovery::discover(root.path())
        .expect_err("role in models")
        .to_string();
    assert!(rendered.contains(LayoutProject::LAYOUT_CODE), "{rendered}");
    assert!(
        rendered.contains("client/services/GuideService.ts"),
        "{rendered}"
    );
    LayoutProject::write(
        root.path(),
        LayoutProject::MODELS_FILE,
        "export interface Guide { title: string }\nexport const empty = {}\n",
    );
    let failure = ProjectDiscovery::discover(root.path())
        .expect_err("value in models")
        .to_string();
    assert!(
        failure.contains("A models file declares only interfaces and type aliases"),
        "{failure}"
    );
}

#[test]
fn a_models_file_is_captured_but_never_shipped() {
    let root = LayoutProject::project();
    LayoutProject::write_guide_models(root.path());
    LayoutProject::build(root.path());
    assert_eq!(
        LayoutProject::shipped_models(root.path()),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn discovery_counts_javascript_sibling_calls_and_refuses_unused_members() {
    assert_eq!(
        LayoutProject::bridge_with_spare_member("js"),
        [LayoutProject::UNUSED_SPARE]
    );
}

#[test]
fn discovery_counts_typescript_sibling_calls_and_refuses_unused_members() {
    assert_eq!(
        LayoutProject::bridge_with_spare_member("ts"),
        [LayoutProject::UNUSED_SPARE]
    );
}

#[test]
fn a_go_client_model_is_validated_and_never_shipped() {
    let root = LayoutProject::go_model_project(LayoutProject::GO_DATA_MODEL);
    LayoutProject::build(root.path());
    assert_eq!(
        LayoutProject::files_holding(root.path(), LayoutProject::GO_MODEL_TEXT),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn a_go_client_model_with_behavior_fails_project_discovery() {
    let root = LayoutProject::go_model_project(LayoutProject::GO_MODEL_WITH_BEHAVIOR);
    let rendered = ProjectDiscovery::discover(root.path())
        .expect_err("a Go model method")
        .to_string();
    assert!(rendered.contains(LayoutProject::LAYOUT_CODE), "{rendered}");
    assert!(
        rendered.contains("A Go models file declares only"),
        "{rendered}"
    );
}
