#![allow(clippy::expect_used)]

use super::{NativeControlKind, NativeEventKind, NativeValue, NativeViewDocument, NativeViewError};

struct Documents;

impl Documents {
    const BASKET: &'static str = r#"{"version":1,"root":{"id":"root","kind":"verticalStack","children":[{"id":"total","kind":"text","properties":{"text":"Total: 0"}},{"id":"add","kind":"button","properties":{"label":"Add one"},"events":{"tap":"add"}}]}}"#;
    const UNKNOWN_KIND: &'static str = r#"{"version":1,"root":{"id":"root","kind":"slider"}}"#;
    const UNKNOWN_VERSION: &'static str = r#"{"version":2,"root":{"id":"root","kind":"text"}}"#;
    const UNKNOWN_FIELD: &'static str =
        r#"{"version":1,"root":{"id":"root","kind":"text","style":"bold"}}"#;
}

#[test]
fn parse_accepts_version_one() {
    let document = NativeViewDocument::parse(Documents::BASKET).expect("version 1 parses");
    assert_eq!(document.root.kind, NativeControlKind::VerticalStack);
    assert_eq!(
        document.root.children[1].events[&NativeEventKind::Tap],
        "add"
    );
    assert_eq!(
        document.root.children[0].properties["text"],
        NativeValue::Text("Total: 0".to_owned())
    );
}

#[test]
fn parse_refuses_an_unknown_kind() {
    let error = NativeViewDocument::parse(Documents::UNKNOWN_KIND).expect_err("unknown kind");
    assert!(matches!(error, NativeViewError::InvalidDocument { .. }));
}

#[test]
fn parse_refuses_an_unknown_version() {
    let error = NativeViewDocument::parse(Documents::UNKNOWN_VERSION).expect_err("unknown version");
    assert_eq!(
        error,
        NativeViewError::InvalidDocument {
            reason: "unknown version 2".to_owned()
        }
    );
}

#[test]
fn parse_refuses_an_unknown_field() {
    let error = NativeViewDocument::parse(Documents::UNKNOWN_FIELD).expect_err("unknown field");
    assert!(matches!(error, NativeViewError::InvalidDocument { .. }));
}

#[test]
fn json_round_trip_keeps_the_document() {
    let document = NativeViewDocument::parse(Documents::BASKET).expect("parses");
    assert_eq!(
        NativeViewDocument::parse(&document.to_json()).expect("again"),
        document
    );
}

#[test]
fn event_methods_lists_every_method_in_the_tree() {
    let document = NativeViewDocument::parse(Documents::BASKET).expect("parses");
    assert_eq!(document.root.event_methods(), vec!["add".to_owned()]);
}
