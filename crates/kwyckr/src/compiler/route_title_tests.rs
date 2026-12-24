use crate::compiler::tests::build_default;
use std::path::Path;

struct RouteTitleFixture;

impl RouteTitleFixture {
    const HOME: &'static str = "index.html";
    const TOPIC: &'static str = "docs/_topic/index.html";
    const PART: &'static str = "shop/_id/parts/_part/index.html";

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or(root))
            .unwrap_or_else(|error| panic!("directory: {error}"));
        std::fs::write(path, contents).unwrap_or_else(|error| panic!("file: {error}"));
    }

    fn project(metadata: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap_or_else(|error| panic!("project: {error}"));
        for page in ["", "docs/_topic/", "shop/_id/parts/_part/"] {
            Self::write(
                root.path(),
                &format!("client/pages/{page}view.html"),
                "<page-body />",
            );
        }
        Self::write(
            root.path(),
            "client/components/page/body/view.html",
            "<main><h1>Guide</h1><p>Path {page.path}</p></main>",
        );
        Self::write(
            root.path(),
            "client/manifest.json",
            &format!(r#"{{"tac":{{"metadata":{metadata}}}}}"#),
        );
        root
    }

    fn page(metadata: &str, page: &str) -> String {
        let root = Self::project(metadata);
        let built = build_default(root.path()).unwrap_or_else(|error| panic!("build: {error}"));
        std::fs::read_to_string(built.output_directory().join(page))
            .unwrap_or_else(|error| panic!("{page}: {error}"))
    }

    fn refused(metadata: &str) -> String {
        let root = Self::project(metadata);
        match build_default(root.path()) {
            Ok(_) => panic!("{metadata} was built"),
            Err(failure) => failure.to_string(),
        }
    }

    fn topic(title: &str) -> String {
        format!(r#"{{"routes":{{"/docs/_topic":{{"title":"{title}"}}}}}}"#)
    }
}

#[test]
fn a_route_title_keeps_the_place_of_its_path_value_for_the_page() {
    let page = RouteTitleFixture::page(
        &RouteTitleFixture::topic("{topic} | Docs"),
        RouteTitleFixture::TOPIC,
    );
    assert!(
        page.contains(r#"<title data-path-title="[0,&quot; | Docs&quot;]">topic | Docs</title>"#),
        "{page}"
    );
    assert!(
        page.contains(r#"<meta property="og:title" content="topic | Docs">"#),
        "{page}"
    );
    assert!(!page.contains("{topic}"), "{page}");
}

#[test]
fn the_default_title_is_the_title_for_readers_without_scripts() {
    let page = RouteTitleFixture::page(
        r#"{"defaults":{"title":"All guides"},"routes":{"/docs/_topic":{"title":"{topic} | Docs"}}}"#,
        RouteTitleFixture::TOPIC,
    );
    assert!(
        page.contains(r#"<title data-path-title="[0,&quot; | Docs&quot;]">All guides</title>"#),
        "{page}"
    );
    assert!(
        page.contains(r#"<meta name="twitter:title" content="All guides">"#),
        "{page}"
    );
    let text = page.split_once("<noscript>").map_or("", |(_, rest)| rest);
    assert!(text.contains("<h1>Guide</h1>"), "{page}");
    assert!(!text.contains("Path"), "{page}");
}

#[test]
fn a_title_with_two_path_values_counts_the_places_from_the_end() {
    let page = RouteTitleFixture::page(
        r#"{"routes":{"/shop/_id/parts/_part":{"title":"Part {part} of {id}"}}}"#,
        RouteTitleFixture::PART,
    );
    assert!(
        page.contains(
            r#"data-path-title="[&quot;Part &quot;,0,&quot; of &quot;,2]">Part part of id</title>"#
        ),
        "{page}"
    );
}

#[test]
fn a_title_with_markup_around_the_value_stays_text() {
    let page = RouteTitleFixture::page(
        &RouteTitleFixture::topic("</title><script>{topic}</script>"),
        RouteTitleFixture::TOPIC,
    );
    assert!(!page.contains("</title><script>"), "{page}");
    assert!(page.contains("&lt;/title&gt;&lt;script&gt;topic"), "{page}");
}

#[test]
fn a_title_without_a_path_value_is_written_as_before() {
    for (metadata, page) in [
        (r#"{"defaults":{"title":"Home"}}"#, RouteTitleFixture::HOME),
        (&*RouteTitleFixture::topic("Home"), RouteTitleFixture::TOPIC),
    ] {
        let page = RouteTitleFixture::page(metadata, page);
        assert!(page.contains("<title>Home</title>"), "{page}");
        assert!(!page.contains("data-path-title"), "{page}");
    }
    let page = RouteTitleFixture::page(
        &RouteTitleFixture::topic("Write { topic } or {}"),
        RouteTitleFixture::TOPIC,
    );
    assert!(
        page.contains("<title>Write { topic } or {}</title>"),
        "{page}"
    );
}

#[test]
fn a_title_with_a_name_that_the_route_does_not_have_stops_the_build() {
    for (metadata, route, known) in [
        (
            &*RouteTitleFixture::topic("{topc} | Docs"),
            "'/docs/_topic'",
            "{topic}",
        ),
        (
            r#"{"routes":{"/shop/_id/parts/_part":{"title":"{topic}"}}}"#,
            "'/shop/_id/parts/_part'",
            "{id}, {part}",
        ),
        (
            r#"{"routes":{"/":{"title":"{topic}"}}}"#,
            "'/'",
            "no path value",
        ),
    ] {
        let message = RouteTitleFixture::refused(metadata);
        assert!(message.contains("KW1601"), "{message}");
        assert!(message.contains("tac.metadata"), "{message}");
        assert!(message.contains(route), "{message}");
        assert!(message.contains(known), "{message}");
    }
}
