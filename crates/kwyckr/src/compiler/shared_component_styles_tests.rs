use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct SharedStyleProject;

impl SharedStyleProject {
    const SHARED: &'static str = "client/shared/styles/section.css";
    const RULE: &'static str = ".section { padding: 2rem; }";
    const IMPORT: &'static str = "@import \"/shared/styles/section.css\";\n";
    const FIRST: &'static str = "client/components/first/part/view.css";
    const SECOND: &'static str = "client/components/second/part/view.css";

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("source directory: {failure}"));
        std::fs::write(path, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    fn create(first: &str, second: &str, shared: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        Self::write(
            root.path(),
            "client/pages/view.html",
            "<first-part /><second-part />",
        );
        for name in ["first", "second"] {
            Self::write(
                root.path(),
                &format!("client/components/{name}/part/view.html"),
                "<section class=\"section\">Part</section>",
            );
        }
        Self::write(root.path(), Self::FIRST, first);
        Self::write(root.path(), Self::SECOND, second);
        Self::write(root.path(), Self::SHARED, shared);
        root
    }

    fn styles(root: &Path) -> String {
        let built = WebCompiler::build(root, &BuildOptions::default())
            .unwrap_or_else(|failure| panic!("bundle: {failure}"));
        std::fs::read_to_string(built.output_directory().join(".tachyon/components.css"))
            .unwrap_or_else(|failure| panic!("component styles: {failure}"))
    }

    fn refused(first: &str, shared: &str) -> String {
        let root = Self::create(first, ".section { color: red; }", shared);
        let failure = WebCompiler::build(root.path(), &BuildOptions::default())
            .err()
            .unwrap_or_else(|| panic!("the build must stop for {first}"));
        failure.to_string()
    }

    fn assert_refused(first: &str, shared: &str, expected: &str) {
        let message = Self::refused(first, shared);
        assert!(message.contains("KW1418"), "{message}");
        assert!(message.contains(expected), "{message}");
    }

    fn scope(name: &str, body: &str) -> String {
        format!(
            "@scope (tachyon-component[data-tac-scope=\"{name}\"]) to (tachyon-component[data-tac-scope]) {{\n{body}\n}}\n"
        )
    }
}

#[test]
fn two_components_use_one_shared_class_style_inside_their_own_scopes() {
    let own = format!("{}.section {{ color: red; }}\n", SharedStyleProject::IMPORT);
    let root =
        SharedStyleProject::create(&own, SharedStyleProject::IMPORT, SharedStyleProject::RULE);
    let expected = [
        SharedStyleProject::scope(
            "first-part",
            ".section { padding: 2rem; }\n.section { color: red; }",
        ),
        SharedStyleProject::scope("second-part", SharedStyleProject::RULE),
    ]
    .concat();
    assert_eq!(SharedStyleProject::styles(root.path()), expected);
}

#[test]
fn a_component_that_does_not_import_the_shared_style_does_not_get_it() {
    let root = SharedStyleProject::create(
        SharedStyleProject::IMPORT,
        ".section { color: red; }",
        SharedStyleProject::RULE,
    );
    let styles = SharedStyleProject::styles(root.path());
    assert_eq!(styles.matches("padding: 2rem").count(), 1, "{styles}");
    assert!(
        styles.contains(&SharedStyleProject::scope(
            "second-part",
            ".section { color: red; }"
        )),
        "{styles}"
    );
}

#[test]
fn shared_styles_keep_the_order_of_their_imports() {
    let first = format!(
        "@charset \"UTF-8\";\n/* shared */\n{}@import '/shared/styles/later.css';\n.section {{ color: red; }}",
        SharedStyleProject::IMPORT
    );
    let root = SharedStyleProject::create(
        &first,
        ".section { color: blue; }",
        "\u{feff}.section { padding: 2rem; }",
    );
    SharedStyleProject::write(
        root.path(),
        "client/shared/styles/later.css",
        ".section { margin: 1rem; }",
    );
    let styles = SharedStyleProject::styles(root.path());
    assert!(!styles.contains("@import"), "{styles}");
    assert!(!styles.contains('\u{feff}'), "{styles}");
    let place = |text: &str| {
        styles
            .find(text)
            .unwrap_or_else(|| panic!("{text} in {styles}"))
    };
    assert!(place("padding: 2rem") < place("margin: 1rem"), "{styles}");
    assert!(place("margin: 1rem") < place("color: red"), "{styles}");
}

#[test]
fn a_changed_shared_style_reaches_the_next_build() {
    let root = SharedStyleProject::create(
        SharedStyleProject::IMPORT,
        SharedStyleProject::IMPORT,
        SharedStyleProject::RULE,
    );
    SharedStyleProject::styles(root.path());
    SharedStyleProject::write(
        root.path(),
        SharedStyleProject::SHARED,
        ".section { padding: 3rem; }",
    );
    let styles = SharedStyleProject::styles(root.path());
    assert_eq!(styles.matches("padding: 3rem").count(), 2, "{styles}");
}

#[test]
fn an_import_that_names_no_local_shared_style_stops_the_build() {
    for (import, expected) in [
        ("@import \"/shared/styles/missing.css\";", "missing.css"),
        ("@import \"https://example.test/a.css\";", "/shared/"),
        ("@import \"//example.test/a.css\";", "protocol-relative"),
        (
            "@import \"../other/view.css\";",
            "escapes the captured shared asset root",
        ),
        ("@import \"/components/second/part/view.css\";", "/shared/"),
        ("@import \"/shared/styles/section.txt\";", ".css files"),
    ] {
        SharedStyleProject::assert_refused(import, SharedStyleProject::RULE, expected);
    }
}

#[test]
fn an_import_with_another_form_or_place_stops_the_build() {
    for import in [
        "@import url(\"/shared/styles/section.css\");",
        "@import \"/shared/styles/section.css\" screen;",
        "@import \"/shared/styles/section.css\" layer(parts);",
        "@import /shared/styles/section.css;",
        "@import;",
    ] {
        SharedStyleProject::assert_refused(
            import,
            SharedStyleProject::RULE,
            "@import \"/shared/styles/name.css\";",
        );
    }
    for source in [
        ".own { color: red; } @import \"/shared/styles/section.css\";",
        "@media (min-width: 1px) { @import \"/shared/styles/section.css\"; }",
        "@IMPORT \"/shared/styles/section.css\"; .own { @Import \"/shared/styles/section.css\"; }",
    ] {
        SharedStyleProject::assert_refused(
            source,
            SharedStyleProject::RULE,
            "before every other rule",
        );
    }
}

#[test]
fn a_shared_style_that_imports_or_leaves_its_scope_stops_the_build() {
    SharedStyleProject::assert_refused(
        SharedStyleProject::IMPORT,
        "@import \"/shared/styles/other.css\";",
        "cannot import another stylesheet",
    );
    let message = SharedStyleProject::refused(
        SharedStyleProject::IMPORT,
        "} body { display: grid } @scope (.never) {",
    );
    assert!(message.contains("KW1403"), "{message}");
    assert!(message.contains(SharedStyleProject::SHARED), "{message}");
}

#[test]
fn a_shared_selector_that_starts_above_the_component_gets_one_warning() {
    let root = SharedStyleProject::create(
        SharedStyleProject::IMPORT,
        SharedStyleProject::IMPORT,
        "html.dark .section { color: white; }",
    );
    let built = WebCompiler::build(root.path(), &BuildOptions::default())
        .unwrap_or_else(|failure| panic!("bundle: {failure}"));
    let notes: Vec<_> = built
        .service_notes()
        .iter()
        .filter(|note| note.contains("KW1417"))
        .collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains(SharedStyleProject::SHARED), "{notes:?}");
}
