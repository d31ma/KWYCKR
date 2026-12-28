use crate::compiler::tests::build_default;
use std::path::Path;

struct RequestCredentialsFixture;

impl RequestCredentialsFixture {
    const TAG: &'static str = r#"<meta name="request-credentials" content="same-origin">"#;
    const TAG_NAME: &'static str = "request-credentials";

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or(root))
            .unwrap_or_else(|error| panic!("directory: {error}"));
        std::fs::write(path, contents).unwrap_or_else(|error| panic!("file: {error}"));
    }

    fn built(outgoing: &str) -> Result<String, String> {
        let root = tempfile::tempdir().unwrap_or_else(|error| panic!("project: {error}"));
        Self::write(root.path(), "client/pages/view.html", "<page-home />");
        Self::write(
            root.path(),
            "client/components/page/home/view.html",
            "<main>Home</main>",
        );
        Self::write(
            root.path(),
            "client/manifest.json",
            &format!(r#"{{"tac":{{"outgoing":{outgoing}}}}}"#),
        );
        let built = build_default(root.path()).map_err(|failure| failure.to_string())?;
        std::fs::read_to_string(built.output_directory().join("index.html"))
            .map_err(|error| error.to_string())
    }

    fn page(outgoing: &str) -> String {
        Self::built(outgoing).unwrap_or_else(|error| panic!("{outgoing}: {error}"))
    }
}

#[test]
fn a_page_learns_that_its_requests_carry_cookies() {
    let page = RequestCredentialsFixture::page(r#"{"credentials":"same-origin"}"#);
    assert_eq!(
        page.matches(RequestCredentialsFixture::TAG).count(),
        1,
        "{page}"
    );
}

#[test]
fn a_page_without_the_setting_or_with_omit_stays_as_it_was() {
    for outgoing in ["{}", r#"{"credentials":"omit"}"#] {
        let page = RequestCredentialsFixture::page(outgoing);
        assert!(
            !page.contains(RequestCredentialsFixture::TAG_NAME),
            "{outgoing}: {page}"
        );
    }
}

#[test]
fn another_value_stops_the_build_and_names_the_two_values() {
    for value in [r#""include""#, r#""Same-Origin""#, "true", "null"] {
        let outgoing = format!(r#"{{"credentials":{value}}}"#);
        let message = RequestCredentialsFixture::built(&outgoing)
            .err()
            .unwrap_or_else(|| panic!("{value} was built"));
        for part in ["KW1601", "tac.outgoing.credentials", "same-origin", "omit"] {
            assert!(message.contains(part), "{value}: {message}");
        }
    }
}
