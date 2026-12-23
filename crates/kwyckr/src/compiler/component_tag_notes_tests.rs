use super::{BuildOptions, WebCompiler};
use std::path::Path;

struct ComponentTagProject;

impl ComponentTagProject {
    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or_else(|| panic!("parent")))
            .unwrap_or_else(|failure| panic!("source directory: {failure}"));
        std::fs::write(path, source).unwrap_or_else(|failure| panic!("source: {failure}"));
    }

    async fn notes(header: &str) -> Vec<String> {
        let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("project: {failure}"));
        Self::write(root.path(), "client/pages/view.html", "<site-header />");
        Self::write(
            root.path(),
            "client/components/site/header/view.html",
            header,
        );
        Self::write(
            root.path(),
            "client/components/site/theme-switch/view.html",
            "<button>Theme</button>",
        );
        let result = WebCompiler::build_async(root.path(), &BuildOptions::default())
            .await
            .unwrap_or_else(|failure| panic!("bundle: {failure}"));
        let notes = result.service_notes().iter();
        notes
            .filter(|note| note.contains("is not a component"))
            .cloned()
            .collect()
    }
}

#[tokio::test]
async fn a_tag_without_its_folder_name_gets_a_note_with_the_right_tag() {
    let notes = ComponentTagProject::notes("<header>\n  <theme-switch />\n</header>").await;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("client/components/site/header/view.html:2: <theme-switch>"),
        "{notes:?}"
    );
    assert!(notes[0].contains("<site-theme-switch>"), "{notes:?}");
}

#[tokio::test]
async fn a_tag_with_one_wrong_letter_gets_a_note_with_the_right_tag() {
    let notes = ComponentTagProject::notes("<header><site-theme-swich /></header>").await;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("<site-theme-switch>"), "{notes:?}");
}

#[tokio::test]
async fn an_element_of_a_library_and_a_right_tag_get_no_note() {
    let notes =
        ComponentTagProject::notes("<header><w-button>Go</w-button><site-theme-switch /></header>")
            .await;
    assert!(notes.is_empty(), "{notes:?}");
}
