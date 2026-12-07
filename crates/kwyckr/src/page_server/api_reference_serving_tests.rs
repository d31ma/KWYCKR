#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;

struct ModelSite;

impl ModelSite {
    const ITEM_MODEL_PATH: &'static str = "server/models/Item.js";
    const ITEM_MODEL: &'static str = "/**\n * @typedef {Object} Item\n * @property {string} name\n * @property {string} [note]\n */\nexport {}\n";
    const CONTROLLER_PATH: &'static str = "server/controllers/ItemsController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/items/{id}')\n@Public\nexport class ItemsController {\n  /** @param {number} id */\n  @GetRoute\n  get(@FromPath id) { return { id }; }\n\n  /**\n   * @param {number} id\n   * @param {number} authorization\n   * @param {Item} item\n   */\n  @PostRoute\n  post(@FromPath id, @FromHeader authorization, @FromBody item) {\n    return { created: id, body: item };\n  }\n}\n";
    const HOST: &'static str = "localhost";

    async fn ask(path: &str) -> String {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::ITEM_MODEL_PATH, Self::ITEM_MODEL);
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        let server = TestSite::bind(root.path(), &TestSite::options(false))
            .await
            .expect("frontend");
        let port = server.address().port();
        let stop = TestSite::serve(server);
        let answer = TestSite::ask(port, path, Self::HOST, "").await;
        let _stopped = stop.send(());
        answer
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn api_json_lists_the_model_route_and_its_header_parameter() {
    let answer = ModelSite::ask("/api.json").await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains("/items/_id"), "{answer}");
    assert!(answer.contains("authorization"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_api_docs_viewer_is_served_next_to_the_handlers() {
    let answer = ModelSite::ask("/api-docs/").await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains("API reference"), "{answer}");
}
