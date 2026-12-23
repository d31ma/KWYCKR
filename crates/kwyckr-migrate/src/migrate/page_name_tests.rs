use super::page_name::PageName;
use crate::project::CompanionKind;

#[test]
fn both_stems_name_page_files() {
    assert_eq!(PageName::extension("view.css"), Some("css"));
    assert_eq!(PageName::extension("tac.css"), Some("css"));
    assert_eq!(PageName::extension("viewer.css"), None);
    assert_eq!(PageName::extension("view"), None);
    assert!(PageName::is_view("view.html"));
    assert!(PageName::is_view("tac.html"));
    assert!(!PageName::is_view("view.css"));
}

#[test]
fn only_an_old_name_is_renamed() {
    assert_eq!(PageName::renamed("tac.ts").as_deref(), Some("view.ts"));
    assert_eq!(PageName::renamed("view.ts"), None);
    assert_eq!(PageName::current("tac.ts"), "view.ts");
    assert_eq!(PageName::current("view.ts"), "view.ts");
    assert_eq!(PageName::current("tactic.ts"), "tactic.ts");
}

#[test]
fn an_old_companion_has_the_kind_of_its_current_name() {
    for name in ["tac.css", "view.css"] {
        assert_eq!(PageName::companion_kind(name), Some(CompanionKind::Style));
    }
    for name in ["tac.js", "view.js"] {
        let kind = PageName::companion_kind(name);
        assert_eq!(kind, Some(CompanionKind::ClientModule));
    }
    assert_eq!(PageName::companion_kind("tac.html"), None);
}
