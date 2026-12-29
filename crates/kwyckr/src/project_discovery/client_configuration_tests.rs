#![allow(clippy::expect_used)]

use crate::{BuildOptions, Failure, ProjectDiscovery, WebCompiler};
use std::fs;
use std::path::Path;

struct ConfigurationProject;

impl ConfigurationProject {
    const MANIFEST: &'static str = "client/manifest.json";
    const APPLICATION: &'static str = "server/application.json";
    const PUBLISHED_MANIFEST: &'static str = "manifest.webmanifest";
    const OUTPUT: &'static str = "dist/web";
    const ROOT_MANIFEST: &'static str = "manifest.json";
    const LEGACY_TEXT: &'static str = r#"{"name":"Catalog"}"#;

    fn project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), "client/pages/view.html", "<test-view1 />");
        Self::write(
            root.path(),
            "client/components/test/view1/view.html",
            "<h1>Public</h1>",
        );
        fs::create_dir_all(root.path().join("server")).expect("server");
        root
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, source).expect("source");
    }

    fn options(root: &Path) -> BuildOptions {
        BuildOptions {
            output_directory: root.join(Self::OUTPUT),
            ..BuildOptions::default()
        }
    }

    fn published(root: &Path) -> String {
        fs::read_to_string(root.join(Self::OUTPUT).join(Self::PUBLISHED_MANIFEST))
            .expect("published manifest")
    }

    fn names(failure: &Failure, text: &str) -> bool {
        failure
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message.contains(text))
    }

    fn root_file_refusal(name: &str) -> Failure {
        let root = Self::project();
        Self::write(root.path(), name, Self::LEGACY_TEXT);
        ProjectDiscovery::discover(root.path()).expect_err(name)
    }
}

#[test]
fn bundle_publishes_the_manifest_tac_member_without_opening_secrets() {
    let root = ConfigurationProject::project();
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::MANIFEST,
        r#"{"name":"Public","start_url":"/","tac":{"api":{"url":"/api"}}}"#,
    );
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::APPLICATION,
        r#"{"datasource":{"host":"private-host"}}"#,
    );
    fs::create_dir(root.path().join(".env")).expect("unreadable secret shape");
    let project = ProjectDiscovery::discover(root.path()).expect("captured project");
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::MANIFEST,
        r#"{"name":"Public","tac":{"api":{"url":"/changed"}}}"#,
    );
    let options = ConfigurationProject::options(root.path());
    let output = root.path().join(ConfigurationProject::OUTPUT);
    WebCompiler::build_project(&project, &options).expect("bundle");
    let public = ConfigurationProject::published(root.path());
    let manifest: serde_json::Value = serde_json::from_str(&public).expect("JSON");
    assert_eq!(manifest["tac"], serde_json::json!({"api":{"url":"/api"}}));
    assert!(!public.contains("private-host"));
    assert!(!output.join(".env").exists());
    assert!(!output.join(ConfigurationProject::APPLICATION).exists());
    assert!(!output.join(".tachyon/application.json").exists());
    WebCompiler::build(root.path(), &options).expect("fresh build");
    let fresh = ConfigurationProject::published(root.path());
    assert!(fresh.contains("/changed"));
}

#[test]
fn a_tac_section_left_in_application_json_names_the_manifest() {
    let root = ConfigurationProject::project();
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::APPLICATION,
        r#"{"tac":{"api":{"url":"/api"}},"yon":{}}"#,
    );
    let error = ProjectDiscovery::discover(root.path()).expect_err("tac in application.json");
    assert!(
        ConfigurationProject::names(&error, ConfigurationProject::ROOT_MANIFEST),
        "{error:?}"
    );
}

#[test]
fn a_manifest_at_the_project_root_names_where_it_moved() {
    let error = ConfigurationProject::root_file_refusal(ConfigurationProject::ROOT_MANIFEST);
    assert!(
        ConfigurationProject::names(&error, ConfigurationProject::MANIFEST),
        "{error:?}"
    );
}

#[test]
fn an_application_file_at_the_project_root_names_where_it_moved() {
    let error = ConfigurationProject::root_file_refusal("application.json");
    assert!(
        ConfigurationProject::names(&error, ConfigurationProject::APPLICATION),
        "{error:?}"
    );
}

#[test]
fn a_profile_file_at_the_project_root_names_where_it_moved() {
    let error = ConfigurationProject::root_file_refusal("application-production.json");
    assert!(
        ConfigurationProject::names(&error, "server/application.<profile>.json"),
        "{error:?}"
    );
}

#[test]
fn the_manifest_tac_member_is_held_to_the_public_rules() {
    let root = ConfigurationProject::project();
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::MANIFEST,
        r#"{"name":"Public","tac":{"api":{"password":"hunter2"}}}"#,
    );
    assert!(ProjectDiscovery::discover(root.path()).is_err());
}

struct ImplicitMembersProject;

impl ImplicitMembersProject {
    const MANIFEST_TEXT: &'static str = r#"{"name":"Basket","start_url":"/","tac":{"implicitmembers":{"suggest":true},"catalog":{"label":"Basket"}}}"#;
    const SERVICE: &'static str = "client/services/CounterService.java";
    const SERVICE_TEXT: &'static str = "@Service\nclass CounterService {\n int count = 0;\n void increment() { this.count++; }\n}\n";
    const SUGGESTION_CODE: &'static str = "YC1362";

    fn project() -> tempfile::TempDir {
        let root = ConfigurationProject::project();
        ConfigurationProject::write(
            root.path(),
            ConfigurationProject::MANIFEST,
            Self::MANIFEST_TEXT,
        );
        root
    }
}

#[test]
fn the_implicit_members_switch_loads_with_the_client_configuration() {
    let root = ImplicitMembersProject::project();
    let options = ConfigurationProject::options(root.path());
    WebCompiler::build(root.path(), &options).expect("bundle");
    let manifest: serde_json::Value =
        serde_json::from_str(&ConfigurationProject::published(root.path())).expect("JSON");
    assert_eq!(manifest["tac"]["catalog"]["label"], "Basket");
}

#[test]
fn the_implicit_members_switch_in_the_manifest_turns_on_receiver_suggestions() {
    let root = ImplicitMembersProject::project();
    ConfigurationProject::write(
        root.path(),
        ImplicitMembersProject::SERVICE,
        ImplicitMembersProject::SERVICE_TEXT,
    );
    let report = crate::SimplerForms::report(root.path());
    assert!(
        report.contains(ImplicitMembersProject::SUGGESTION_CODE),
        "{report}"
    );
}

struct BuildSettingsProject;

impl BuildSettingsProject {
    const AUTHORED: &'static str = r#"{
  "name": "Catalog",
  "start_url": "/",
  "tac": {
    "origin": "https://shop.example",
    "outgoing": {"hosts": ["api.example.com"]},
    "yon": {"origin": "https://server.example.com"},
    "html": {"attributes": [{"name": "data-template", "value": "${name}"}]},
    "frames": {"files": ["documents"]},
    "browserApis": ["files"],
    "budgets": {"script": 300},
    "metadata": {"defaults": {"title": "Books"}},
    "catalog": {"title": "Books"}
  }
}"#;

    fn bundled() -> tempfile::TempDir {
        let root = ConfigurationProject::project();
        ConfigurationProject::write(root.path(), ConfigurationProject::MANIFEST, Self::AUTHORED);
        let options = ConfigurationProject::options(root.path());
        WebCompiler::build(root.path(), &options).expect("bundle");
        root
    }
}

#[test]
fn the_published_manifest_holds_no_build_settings() {
    let root = BuildSettingsProject::bundled();
    let published: serde_json::Value =
        serde_json::from_str(&ConfigurationProject::published(root.path())).expect("JSON");
    assert_eq!(
        published,
        serde_json::json!({
            "name": "Catalog",
            "start_url": "/",
            "tac": {
                "origin": "https://shop.example",
                "outgoing": {"hosts": ["api.example.com"]},
                "yon": {"origin": "https://server.example.com"},
                "catalog": {"title": "Books"}
            }
        })
    );
}

#[test]
fn a_build_setting_that_is_not_published_still_shapes_the_page() {
    let root = BuildSettingsProject::bundled();
    let output = root.path().join(ConfigurationProject::OUTPUT);
    let html = fs::read_to_string(output.join("index.html")).expect("page");
    assert!(html.contains(r#"data-template="${name}""#), "{html}");
    assert!(html.contains("<title>Books</title>"), "{html}");
}

#[test]
fn a_built_bundle_still_names_the_hosts_that_its_pages_may_reach() {
    let root = BuildSettingsProject::bundled();
    let output = root.path().join(ConfigurationProject::OUTPUT);
    let sources = yckr_core::safety::DeclaredHosts::published(&output).connect_sources();
    assert!(sources.contains("https://api.example.com"), "{sources}");
    assert!(sources.contains("https://server.example.com"), "{sources}");
}

#[test]
fn the_handler_copy_leaves_out_the_page_and_frame_settings() {
    let root = ConfigurationProject::project();
    ConfigurationProject::write(
        root.path(),
        ConfigurationProject::MANIFEST,
        BuildSettingsProject::AUTHORED,
    );
    let settings = crate::ApplicationConfig::load_client(root.path()).expect("service settings");
    assert_eq!(
        settings.handler_json(),
        Some(r#"{"tac":{"catalog":{"title":"Books"}}}"#)
    );
}
