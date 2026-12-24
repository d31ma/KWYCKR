use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct UnreachedStyleProject;

impl UnreachedStyleProject {
    const STYLE: &'static str = "client/components/site/header/view.css";

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("source directory: {failure}"));
        std::fs::write(path, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    async fn notes(style: &str) -> Vec<String> {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        Self::write(root.path(), "client/pages/view.html", "<site-header />");
        Self::write(
            root.path(),
            "client/components/site/header/view.html",
            "<header><i class=\"moon\">Moon</i></header>",
        );
        Self::write(root.path(), Self::STYLE, style);
        let result = WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .unwrap_or_else(|failure| panic!("bundle: {failure}"));
        let notes = result.service_notes().iter();
        notes
            .filter(|note| note.contains("KW1417"))
            .cloned()
            .collect()
    }
}

#[tokio::test]
async fn a_selector_that_starts_at_the_page_root_gets_a_warning_with_the_right_selector() {
    let notes = UnreachedStyleProject::notes(
        ".moon { display: none; }\nhtml[w-theme=\"dark\"] .moon { display: inline; }\n",
    )
    .await;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with("warning[KW1417]"), "{notes:?}");
    assert!(
        notes[0].contains("client/components/site/header/view.css:25..51"),
        "{notes:?}"
    );
    assert!(
        notes[0].contains("'html[w-theme=\"dark\"] .moon'"),
        "{notes:?}"
    );
    assert!(
        notes[0].contains("'html[w-theme=\"dark\"] :scope .moon'"),
        "{notes:?}"
    );
}

#[tokio::test]
async fn body_and_root_and_rules_inside_a_media_block_get_a_warning() {
    let notes = UnreachedStyleProject::notes(
        "@media (min-width: 40rem) { body.wide .moon, :root .moon { color: red; } }\nBODY > .moon { color: red; }\n",
    )
    .await;
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes[0].contains("'body.wide :scope .moon'"), "{notes:?}");
    assert!(notes[1].contains("':root :scope .moon'"), "{notes:?}");
}

#[tokio::test]
async fn a_rule_for_the_page_root_alone_is_sent_to_the_page_styles() {
    let notes = UnreachedStyleProject::notes(":root { --moon: red; }\n").await;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("tac.styles"), "{notes:?}");
    assert!(notes[0].contains(":scope"), "{notes:?}");
}

#[tokio::test]
async fn selectors_that_can_match_get_no_warning() {
    let notes = UnreachedStyleProject::notes(
        "html[w-theme=\"dark\"] :scope .moon { color: red; }\nhtml.dark & { color: red; }\n.dark .moon, .html .moon, html-list .moon { color: red; }\n:scope > .moon { color: red; }\n@keyframes turn { from { opacity: 0; } to { opacity: 1; } }\n",
    )
    .await;
    assert!(notes.is_empty(), "{notes:?}");
}
