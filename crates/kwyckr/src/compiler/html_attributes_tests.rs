use crate::compiler::tests::build_default;
use std::path::Path;

struct HtmlAttributesFixture;

impl HtmlAttributesFixture {
    const PAGES: [&'static str; 2] = ["index.html", "about/index.html"];
    const VIEWS: [(&'static str, &'static str); 4] = [
        ("client/pages/view.html", "<page-home />"),
        ("client/pages/about/view.html", "<page-about />"),
        ("client/components/page/home/view.html", "<main>Home</main>"),
        (
            "client/components/page/about/view.html",
            "<main>About</main>",
        ),
    ];
    const LONGEST_VALUE: usize = 256;
    const MOST_ATTRIBUTES: usize = 16;

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or(root))
            .unwrap_or_else(|error| panic!("directory: {error}"));
        std::fs::write(path, contents).unwrap_or_else(|error| panic!("file: {error}"));
    }

    fn manifest(root: &Path, tac: &str) {
        Self::write(root, "client/manifest.json", &format!(r#"{{"tac":{tac}}}"#));
    }

    fn project(tac: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap_or_else(|error| panic!("project: {error}"));
        for (path, view) in Self::VIEWS {
            Self::write(root.path(), path, view);
        }
        Self::manifest(root.path(), tac);
        root
    }

    fn built(root: &Path) -> Vec<String> {
        let built = build_default(root).unwrap_or_else(|error| panic!("build: {error}"));
        Self::PAGES
            .iter()
            .map(|page| {
                std::fs::read_to_string(built.output_directory().join(page))
                    .unwrap_or_else(|error| panic!("{page}: {error}"))
            })
            .collect()
    }

    fn pages(tac: &str) -> Vec<String> {
        Self::built(Self::project(tac).path())
    }

    fn declared(attributes: &str) -> String {
        format!(r#"{{"html":{{"attributes":{attributes}}}}}"#)
    }

    fn theme(value: &str) -> String {
        Self::declared(&format!(r#"[{{"name":"w-theme","value":{value}}}]"#))
    }

    fn named(name: &str) -> String {
        format!(r#"[{{"name":"{name}","value":"a"}}]"#)
    }

    fn refusal(attributes: &str) -> String {
        let project = Self::project(&Self::declared(attributes));
        match build_default(project.path()) {
            Ok(_) => panic!("{attributes} was built"),
            Err(failure) => failure.to_string(),
        }
    }

    fn assert_refused(attributes: &str, reason: &str) {
        let message = Self::refusal(attributes);
        assert!(message.contains("KW1601"), "{attributes}: {message}");
        assert!(
            message.contains("tac.html.attributes"),
            "{attributes}: {message}"
        );
        assert!(message.contains(reason), "{attributes}: {message}");
    }
}

#[test]
fn every_page_gets_the_declared_attributes_on_the_html_element() {
    let pages = HtmlAttributesFixture::pages(
        r#"{"html":{"attributes":[
            {"name":"w-theme","value":"auto"},
            {"name":"class","value":"site wide"},
            {"name":"dir","value":"rtl"}
        ]}}"#,
    );
    for html in pages {
        assert!(
            html.contains(r#"<html lang="en" w-theme="auto" class="site wide" dir="rtl">"#),
            "{html}"
        );
        assert_eq!(html.matches("w-theme").count(), 1, "{html}");
    }
}

#[test]
fn the_language_of_a_page_stays_beside_the_attributes() {
    let pages = HtmlAttributesFixture::pages(
        r#"{"html":{"attributes":[{"name":"w-theme","value":"auto"}]},"metadata":{"routes":{"/about":{"lang":"fr"}}}}"#,
    );
    assert!(
        pages[0].contains(r#"<html lang="en" w-theme="auto">"#),
        "{}",
        pages[0]
    );
    assert!(
        pages[1].contains(r#"<html lang="fr" w-theme="auto">"#),
        "{}",
        pages[1]
    );
}

#[test]
fn a_page_without_the_property_keeps_its_html_element() {
    for tac in ["{}", r#"{"html":{}}"#, r#"{"html":{"attributes":[]}}"#] {
        for html in HtmlAttributesFixture::pages(tac) {
            assert!(html.contains(r#"<html lang="en"><head>"#), "{html}");
        }
    }
}

#[test]
fn a_value_is_escaped() {
    let pages = HtmlAttributesFixture::pages(
        r#"{"html":{"attributes":[
            {"name":"data-note","value":"a \"b\" & <c>"},
            {"name":"data-empty","value":""}
        ]}}"#,
    );
    assert!(
        pages[0].contains(
            r#"<html lang="en" data-note="a &quot;b&quot; &amp; &lt;c&gt;" data-empty="">"#
        ),
        "{}",
        pages[0]
    );
}

#[test]
fn a_changed_value_reaches_every_page_of_the_next_build() {
    let project = HtmlAttributesFixture::project(&HtmlAttributesFixture::theme("\"auto\""));
    HtmlAttributesFixture::built(project.path());
    HtmlAttributesFixture::manifest(project.path(), &HtmlAttributesFixture::theme("\"dark\""));
    for html in HtmlAttributesFixture::built(project.path()) {
        assert!(html.contains(r#" w-theme="dark">"#), "{html}");
    }
}

#[test]
fn a_name_outside_the_rule_is_refused() {
    for name in [
        "onclick",
        "onload",
        "on-click",
        "ONCLICK",
        "style",
        "lang",
        "manifest",
        "W-Theme",
        "",
        "-theme",
        "1-theme",
        "w theme",
        "w-theme=x",
        "w-theme>",
        "w-th\u{e8}me",
    ] {
        HtmlAttributesFixture::assert_refused(&HtmlAttributesFixture::named(name), "A name");
    }
    let long = format!("w-{}", "a".repeat(63));
    HtmlAttributesFixture::assert_refused(&HtmlAttributesFixture::named(&long), "A name");
}

#[test]
fn a_value_outside_the_rule_is_refused() {
    for value in [
        r#""javascript:alert(1)""#,
        r#"" JavaScript :alert(1)""#,
        r#""vbscript:x""#,
        r#""data:text/html,x""#,
    ] {
        HtmlAttributesFixture::assert_refused(
            &format!(r#"[{{"name":"w-theme","value":{value}}}]"#),
            "A value",
        );
    }
    let long = "a".repeat(HtmlAttributesFixture::LONGEST_VALUE + 1);
    HtmlAttributesFixture::assert_refused(
        &format!(r#"[{{"name":"w-theme","value":"{long}"}}]"#),
        "A value",
    );
}

#[test]
fn a_control_character_in_a_value_is_refused() {
    for value in [r#""a\nb""#, r#""a\u0000b""#] {
        let message =
            HtmlAttributesFixture::refusal(&format!(r#"[{{"name":"w-theme","value":{value}}}]"#));
        assert!(message.contains("control characters"), "{value}: {message}");
    }
}

#[test]
fn a_list_outside_the_rule_is_refused() {
    let many: Vec<String> = (0..=HtmlAttributesFixture::MOST_ATTRIBUTES)
        .map(|index| format!(r#"{{"name":"data-a{index}","value":"x"}}"#))
        .collect();
    let many = format!("[{}]", many.join(","));
    for attributes in [
        "\"auto\"",
        "{}",
        "true",
        r#"["w-theme"]"#,
        r#"[{"name":"w-theme"}]"#,
        r#"[{"name":"w-theme","value":true}]"#,
        r#"[{"name":"w-theme","value":null}]"#,
        r#"[{"name":"w-theme","value":"a","route":"/"}]"#,
        many.as_str(),
    ] {
        HtmlAttributesFixture::assert_refused(attributes, "a list of at most 16");
    }
}

#[test]
fn another_member_beside_the_list_is_refused() {
    for html in ["true", r#"{"attribute":[]}"#] {
        let project = HtmlAttributesFixture::project(&format!(r#"{{"html":{html}}}"#));
        let failure = build_default(project.path())
            .err()
            .map(|failure| failure.to_string());
        assert!(
            failure.is_some_and(|text| text.contains("KW1601")),
            "{html}"
        );
    }
}

#[test]
fn a_name_that_repeats_is_refused() {
    HtmlAttributesFixture::assert_refused(
        r#"[{"name":"w-theme","value":"a"},{"name":"w-theme","value":"b"}]"#,
        "once",
    );
}
