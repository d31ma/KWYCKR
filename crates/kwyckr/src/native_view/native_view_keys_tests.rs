#![allow(clippy::expect_used)]

use super::NativeViewKeys;
use std::fs;

#[test]
fn read_returns_the_keys_in_the_bundle() {
    let bundle = tempfile::tempdir().expect("bundle");
    let path = bundle.path().join(NativeViewKeys::PATH);
    fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    fs::write(&path, r#"["counter/basket/summary"]"#).expect("write");
    assert_eq!(
        NativeViewKeys::read(bundle.path()),
        vec!["counter/basket/summary".to_owned()]
    );
}

#[test]
fn read_returns_no_keys_without_the_file() {
    let bundle = tempfile::tempdir().expect("bundle");
    assert!(NativeViewKeys::read(bundle.path()).is_empty());
}
