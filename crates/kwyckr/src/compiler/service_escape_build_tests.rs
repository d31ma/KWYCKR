use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct ServiceEscapeBuildTests;

impl ServiceEscapeBuildTests {
    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("source directory: {failure}"));
        std::fs::write(path, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    fn project(body: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        Self::write(root.path(), "client/pages/view.html", "<clock-panel />");
        Self::write(
            root.path(),
            "client/components/clock/panel/view.html",
            "<p>{clock.count}</p>",
        );
        Self::write(
            root.path(),
            "client/services/ClockService.js",
            &format!(
                "@Service\nexport default class ClockService {{\n  count = 1;\n  constructor() {{\n    {body}\n  }}\n  _start() {{}}\n  _stop() {{}}\n}}"
            ),
        );
        Self::write(
            root.path(),
            "client/services/WeatherService.js",
            "@Service\nexport default class WeatherService { count = 2; }",
        );
        root
    }

    async fn notes(body: &str) -> Vec<String> {
        let root = Self::project(body);
        let result = WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .unwrap_or_else(|failure| panic!("bundle: {failure}"));
        result.service_notes().to_vec()
    }
}

#[tokio::test]
async fn a_build_names_the_line_where_a_service_passes_this_to_outside_code() {
    let notes = ServiceEscapeBuildTests::notes("Object.freeze(this);").await;
    let note = notes
        .iter()
        .find(|note| note.contains("passes `this`"))
        .unwrap_or_else(|| panic!("no escape note in {notes:?}"));
    assert!(
        note.starts_with("client/services/ClockService.js:5:"),
        "{note}"
    );
    assert!(note.contains("`Object.freeze(this);`"), "{note}");
    assert!(
        note.contains("loads all 2 services (1 more than it names)"),
        "{note}"
    );
}

#[tokio::test]
async fn a_build_has_no_escape_note_when_only_own_methods_are_bound() {
    let notes =
        ServiceEscapeBuildTests::notes("[this._start, this._stop].map((way) => way.bind(this));")
            .await;
    assert!(
        !notes.iter().any(|note| note.contains("passes `this`")),
        "{notes:?}"
    );
}
