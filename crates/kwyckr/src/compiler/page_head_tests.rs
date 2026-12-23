use crate::compiler::tests::build_default;
use std::path::Path;

struct PageHeadFixture;

impl PageHeadFixture {
    const BLOCKING_SCRIPT: &'static str =
        r#"<script src="/shared/scripts/ThemeDefault.js" data-tachyon-runtime></script>"#;
    const RUNTIME_SCRIPT: &'static str =
        r#"<script type="module" src="/.tachyon/tac-client.js" data-tachyon-runtime></script>"#;
    const MODULE_SCRIPT: &'static str =
        r#"<script type="module" src="/shared/site.js" data-tachyon-runtime></script>"#;
    const STYLE_LINK: &'static str =
        r#"<link rel="stylesheet" href="/shared/site.css" data-tachyon-runtime>"#;

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap_or(root))
            .unwrap_or_else(|error| panic!("directory: {error}"));
        std::fs::write(path, contents).unwrap_or_else(|error| panic!("file: {error}"));
    }

    fn home(manifest: &str) -> String {
        let root = tempfile::tempdir().unwrap_or_else(|error| panic!("project: {error}"));
        Self::write(root.path(), "client/pages/view.html", "<page-home />");
        Self::write(
            root.path(),
            "client/components/page/home/view.html",
            "<main>Home</main>",
        );
        Self::write(root.path(), "client/manifest.json", manifest);
        Self::write(
            root.path(),
            "client/shared/scripts/ThemeDefault.js",
            "document.documentElement.setAttribute('w-theme', 'dark')\n",
        );
        Self::write(root.path(), "client/shared/site.css", "body { margin: 0; }");
        let built = build_default(root.path()).unwrap_or_else(|error| panic!("build: {error}"));
        std::fs::read_to_string(built.output_directory().join("index.html"))
            .unwrap_or_else(|error| panic!("home: {error}"))
    }

    fn position(html: &str, tag: &str) -> usize {
        html.find(tag)
            .unwrap_or_else(|| panic!("{tag} is missing from {html}"))
    }
}

#[test]
fn a_blocking_script_is_a_classic_script_placed_before_the_runtime() {
    let html = PageHeadFixture::home(
        r#"{"tac":{
            "blockingScripts":["/shared/scripts/ThemeDefault.js"],
            "scripts":["/shared/site.js"],
            "styles":["/shared/site.css"]
        }}"#,
    );
    let expected = format!(
        "{}{}",
        PageHeadFixture::BLOCKING_SCRIPT,
        PageHeadFixture::RUNTIME_SCRIPT
    );
    assert!(html.contains(&expected), "{html}");
    let blocking = PageHeadFixture::position(&html, PageHeadFixture::BLOCKING_SCRIPT);
    let runtime = PageHeadFixture::position(&html, PageHeadFixture::RUNTIME_SCRIPT);
    let style = PageHeadFixture::position(&html, PageHeadFixture::STYLE_LINK);
    let module = PageHeadFixture::position(&html, PageHeadFixture::MODULE_SCRIPT);
    let head_end = PageHeadFixture::position(&html, "</head>");
    assert!(blocking < runtime, "{html}");
    assert!(runtime < style, "{html}");
    assert!(style < module, "{html}");
    assert!(module < head_end, "{html}");
    assert_eq!(html.matches("<script src=").count(), 1, "{html}");
}

#[test]
fn blocking_scripts_keep_their_declared_order() {
    let html = PageHeadFixture::home(
        r#"{"tac":{"blockingScripts":["/shared/scripts/ThemeDefault.js","/shared/first.js?v=1&x=2"]}}"#,
    );
    let expected = format!(
        r#"{}<script src="/shared/first.js?v=1&amp;x=2" data-tachyon-runtime></script>{}"#,
        PageHeadFixture::BLOCKING_SCRIPT,
        PageHeadFixture::RUNTIME_SCRIPT
    );
    assert!(html.contains(&expected), "{html}");
}

#[test]
fn scripts_without_the_blocking_option_stay_deferred_modules() {
    let html = PageHeadFixture::home(r#"{"tac":{"scripts":["/shared/site.js"]}}"#);
    let runtime = PageHeadFixture::position(&html, PageHeadFixture::RUNTIME_SCRIPT);
    let module = PageHeadFixture::position(&html, PageHeadFixture::MODULE_SCRIPT);
    assert!(runtime < module, "{html}");
    assert!(!html.contains("<script src="), "{html}");
}

#[test]
fn the_manifest_theme_color_is_a_meta_in_the_page_head() {
    let html = PageHeadFixture::home(r##"{"theme_color":"#0b5fff","tac":{}}"##);
    let meta = PageHeadFixture::position(&html, r##"<meta name="theme-color" content="#0b5fff">"##);
    let head_end = PageHeadFixture::position(&html, "</head>");
    assert!(meta < head_end, "{html}");
    let plain = PageHeadFixture::home(r#"{"tac":{}}"#);
    assert!(!plain.contains("theme-color"), "{plain}");
}

#[test]
fn a_page_writes_its_keywords_author_and_language_links() {
    let html = PageHeadFixture::home(
        r#"{"tac":{"origin":"https://example.com","metadata":{
            "defaults":{"author":"Ada & Co","keywords":["shop","a \"new\" word"]},
            "routes":{"/":{"title":"Home","languages":{"fr":"/fr?a=1&b=2","x-default":"https://other.example/"}}}
        }}}"#,
    );
    let head_end = PageHeadFixture::position(&html, "</head>");
    for tag in [
        r#"<meta name="author" content="Ada &amp; Co">"#,
        r#"<meta name="keywords" content="shop, a &quot;new&quot; word">"#,
        r#"<link rel="alternate" hreflang="fr" href="https://example.com/fr?a=1&amp;b=2">"#,
        r#"<link rel="alternate" hreflang="x-default" href="https://other.example/">"#,
    ] {
        assert!(PageHeadFixture::position(&html, tag) < head_end, "{html}");
        assert_eq!(html.matches(tag).count(), 1, "{html}");
    }
}

#[test]
fn a_page_without_keywords_author_or_languages_gets_no_empty_tag() {
    let html = PageHeadFixture::home(r#"{"tac":{"metadata":{"defaults":{"title":"Home"}}}}"#);
    for name in ["\"keywords\"", "\"author\"", "hreflang"] {
        assert!(!html.contains(name), "{html}");
    }
}

#[test]
fn a_titled_page_without_an_image_gets_a_small_sharing_card() {
    let small = r#"<meta name="twitter:card" content="summary">"#;
    let large = r#"<meta name="twitter:card" content="summary_large_image">"#;
    let titled = PageHeadFixture::home(r#"{"tac":{"metadata":{"defaults":{"title":"Home"}}}}"#);
    assert!(titled.contains(small), "{titled}");
    let pictured = PageHeadFixture::home(
        r#"{"tac":{"metadata":{"defaults":{"title":"Home","image":"/shared/card.png"}}}}"#,
    );
    assert!(pictured.contains(large), "{pictured}");
    assert!(!pictured.contains(small), "{pictured}");
    let untitled = PageHeadFixture::home(r#"{"tac":{"metadata":{"defaults":{"lang":"fr"}}}}"#);
    assert!(!untitled.contains("twitter:card"), "{untitled}");
}

#[test]
fn the_manifest_viewport_fit_is_in_the_viewport_tag() {
    let standard = r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#;
    let cover = r#"<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">"#;
    let covered = PageHeadFixture::home(r#"{"tac":{"viewportFit":"cover"}}"#);
    assert!(covered.contains(cover), "{covered}");
    assert_eq!(covered.matches("name=\"viewport\"").count(), 1, "{covered}");
    let plain = PageHeadFixture::home(r#"{"tac":{}}"#);
    assert!(plain.contains(standard), "{plain}");
}
