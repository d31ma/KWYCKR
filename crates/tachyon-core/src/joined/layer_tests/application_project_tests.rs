#![allow(clippy::expect_used)]

use crate::application::ApplicationConfig;

use crate::Failure;

use serde_json::Value;

use std::path::Path;

use tempfile::TempDir;

fn temporary_directory() -> TempDir {
    tempfile::tempdir().unwrap_or_else(|_| unreachable!())
}

fn create_directory(path: &Path) {
    std::fs::create_dir_all(path).unwrap_or_else(|_| unreachable!());
}

fn write(root: &Path, name: &str, source: &str) {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        create_directory(parent);
    }
    std::fs::write(path, source).unwrap_or_else(|_| unreachable!());
}

fn loaded(result: Result<ApplicationConfig, Failure>) -> ApplicationConfig {
    result.unwrap_or_else(|error| panic!("{error}"))
}

fn json(config: &ApplicationConfig) -> Value {
    serde_json::from_str(config.handler_json().unwrap_or("{}")).unwrap_or_else(|_| unreachable!())
}

#[cfg(unix)]
#[test]
fn retained_capability_reads_original_configuration_and_secrets() {
    let temporary = temporary_directory();
    let root = temporary.path().join("project");
    create_directory(&root.join("client/pages"));
    write(&root, "client/pages/tac.html", "<main>Public</main>");
    write(
        &root,
        "server/application.json",
        r#"{"name":"original","custom":"${YON_CUSTOM}"}"#,
    );
    write(&root, ".env", "YON_CUSTOM=private-original");
    let project =
        crate::ProjectDiscovery::discover(&root).unwrap_or_else(|error| panic!("{error}"));
    std::fs::rename(&root, temporary.path().join("original")).unwrap_or_else(|_| unreachable!());
    create_directory(&root);
    write(
        &root,
        "server/application.json",
        r#"{"name":"replacement","custom":"${YON_CUSTOM}"}"#,
    );
    write(&root, ".env", "YON_CUSTOM=private-replacement");
    let config = loaded(ApplicationConfig::load_opened(
        &project.capability(),
        &|_| Ok(None),
        &yckr_source::application::ServerOverrides::default(),
    ));
    assert_eq!(json(&config)["yon"]["name"], "original");
    assert_eq!(json(&config)["yon"]["custom"], "private-original");
}
