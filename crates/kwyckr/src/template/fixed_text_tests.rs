use crate::compiler::{BuildOptions, WebCompiler};
use std::fs;
use std::path::Path;

struct FixedTextFixture;

impl FixedTextFixture {
    const NOTICE: &'static str = "<p>This page needs JavaScript.</p>";
    const ONLY_NOTICE: &'static str = "This page needs JavaScript.";
    const PAGE: &'static str = "client/pages/view.html";
    const START: &'static str = "<noscript>";
    const END: &'static str = "</noscript>";

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, contents).expect("file");
    }

    fn build(files: &[(&str, &str)]) -> String {
        let root = tempfile::tempdir().expect("project");
        for (path, contents) in files {
            Self::write(root.path(), path, contents);
        }
        let result = WebCompiler::build(root.path(), &BuildOptions::default()).expect("build");
        fs::read_to_string(result.output_directory().join("index.html")).expect("page")
    }

    fn without_scripts(page: &str) -> String {
        let (_, after) = page.split_once(Self::START).expect("noscript start");
        let (text, _) = after.split_once(Self::END).expect("noscript end");
        String::from(text)
    }

    fn of_files(files: &[(&str, &str)]) -> String {
        let text = Self::without_scripts(&Self::build(files));
        String::from(text.strip_suffix(Self::NOTICE).unwrap_or(&text))
    }

    fn of_view(view: &str) -> String {
        Self::of_files(&[
            (Self::PAGE, "<page-home />"),
            ("client/components/page/home/view.html", view),
        ])
    }
}

#[test]
fn nested_components_give_their_text_once_and_in_order() {
    let page = FixedTextFixture::build(&[
        (
            FixedTextFixture::PAGE,
            "<site-shell><page-title slot=\"title\" /><page-body /></site-shell>",
        ),
        (
            "client/components/site/shell/view.html",
            "<div><header><slot name=\"title\"></slot></header><main><slot></slot></main><footer>Open every day</footer></div>",
        ),
        (
            "client/components/page/title/view.html",
            "<h1>Bread and cakes</h1>",
        ),
        (
            "client/components/page/body/view.html",
            "<section><p>We bake <strong>every</strong> morning.</p><page-links /></section>",
        ),
        (
            "client/components/page/links/view.html",
            "<ul>\n  <li><a href=\"/shop\">Shop</a></li>\n  <li><a href=\"/contact\">Contact</a></li>\n</ul>",
        ),
    ]);

    assert_eq!(
        FixedTextFixture::without_scripts(&page),
        "<h1>Bread and cakes</h1> <p>We bake every morning.</p> \
         <ul><li><a href=\"/shop\">Shop</a></li> <li><a href=\"/contact\">Contact</a></li></ul> \
         <div>Open every day</div><p>This page needs JavaScript.</p>"
    );
}

#[test]
fn text_and_link_targets_are_escaped() {
    let text = FixedTextFixture::of_view(
        "<main><p>Salt &amp; pepper &lt;script&gt;alert(1)&lt;/script&gt; &lt;/noscript&gt;</p><a href=\"/find?a=1&amp;b=&quot;2&quot;\">Find</a></main>",
    );

    assert_eq!(
        text,
        "<p>Salt &amp; pepper &lt;script&gt;alert(1)&lt;/script&gt; &lt;/noscript&gt;</p> \
         <a href=\"/find?a=1&amp;b=&quot;2&quot;\">Find</a>"
    );
}

#[test]
fn a_sentence_with_a_bound_part_is_left_out_whole() {
    let text = FixedTextFixture::of_view(
        "<main><h1>Shop</h1><p>Hello <b>{name}</b>, welcome.</p><p>{note}</p><div>Total: {total}<p>Paid by card</p></div></main>",
    );

    assert_eq!(text, "<h1>Shop</h1> <p>Paid by card</p>");
}

#[test]
fn a_bound_link_does_not_remove_the_links_beside_it() {
    let text = FixedTextFixture::of_view(
        "<nav aria-label=\"Site\"><a href=\"/\">Home</a><a href=\"/user\">{name}</a><a href=\"/help\">Help</a></nav>",
    );

    assert_eq!(
        text,
        "<div><a href=\"/\">Home</a> <a href=\"/help\">Help</a></div>"
    );
}

#[test]
fn a_link_with_a_bound_target_gives_its_text_only() {
    let text = FixedTextFixture::of_view("<main><p>Read <a :href=\"target\">more</a></p></main>");

    assert_eq!(text, "<p>Read more</p>");
}

#[test]
fn a_custom_element_with_a_fixed_target_is_written_as_a_link() {
    let text = FixedTextFixture::of_view(
        "<main><x-button href=\"/start\">Start</x-button><x-button>Search</x-button><x-button :href=\"target\">More</x-button></main>",
    );

    assert_eq!(text, "<div><a href=\"/start\">Start</a> Search More</div>");
}

#[test]
fn text_in_conditions_loops_and_switches_is_left_out() {
    let text = FixedTextFixture::of_view(
        "<main><h1>Fruit</h1>\
         <logic :if=\"open\"><p>We are open</p></logic><logic else><p>We are closed</p></logic>\
         <loop :for=\"item of items\"><p>One fruit</p></loop>\
         <loop :for=\"let index = 0; index < 3; index++\"><p>Again</p></loop>\
         <switch :value=\"kind\"><case :when=\"'a'\"><p>Kind A</p></case></switch>\
         <p>You have <logic :if=\"none\">no</logic> fruit.</p>\
         <p>Thank you</p></main>",
    );

    assert_eq!(text, "<h1>Fruit</h1> <p>Thank you</p>");
}

#[test]
fn a_condition_without_text_does_not_remove_the_sentence_around_it() {
    let text = FixedTextFixture::of_view(
        "<main><a href=\"/next\">Next page <logic :if=\"wide\"><svg viewBox=\"0 0 1 1\"><title>Arrow</title></svg></logic></a></main>",
    );

    assert_eq!(text, "<div><a href=\"/next\">Next page </a></div>");
}

#[test]
fn a_slot_that_a_condition_also_holds_still_gives_its_text() {
    let text = FixedTextFixture::of_files(&[
        (FixedTextFixture::PAGE, "<page-home />"),
        (
            "client/components/page/home/view.html",
            "<main><text-box><p>Kept</p></text-box></main>",
        ),
        (
            "client/components/text/box/view.html",
            "<div><logic :if=\"big\"><slot></slot></logic><section><slot></slot></section></div>",
        ),
    ]);

    assert_eq!(text, "<p>Kept</p>");
}

#[test]
fn hidden_elements_and_elements_without_page_text_are_left_out() {
    let text = FixedTextFixture::of_view(
        "<main><!-- A note --><p hidden>Secret</p><p :hidden=\"closed\">Later</p>\
         <dialog aria-label=\"Question\"><p>Sure?</p></dialog><p>Shown</p></main>",
    );

    assert_eq!(text, "<p>Shown</p>");
}

#[test]
fn a_picture_in_a_link_gives_its_alternative_text() {
    let text = FixedTextFixture::of_view(
        "<main><a href=\"/\"><img src=\"/logo.svg\" alt=\"Home &amp; shop\"></a></main>",
    );

    assert_eq!(text, "<div><a href=\"/\">Home &amp; shop</a></div>");
}

#[test]
fn a_page_without_fixed_text_keeps_only_the_notice() {
    let page = FixedTextFixture::build(&[
        (FixedTextFixture::PAGE, "<page-home />"),
        (
            "client/components/page/home/view.html",
            "<main><h1>{title}</h1><p></p></main>",
        ),
    ]);

    assert_eq!(
        FixedTextFixture::without_scripts(&page),
        FixedTextFixture::ONLY_NOTICE
    );
}

#[test]
fn the_layout_text_stands_around_the_page_text() {
    let files = [
        (
            "client/manifest.json",
            r#"{"name":"Site","tac":{"layout":"app-shell"}}"#,
        ),
        (FixedTextFixture::PAGE, "<page-home />"),
        ("client/components/page/home/view.html", "<h1>Home</h1>"),
    ];
    for (layout, expected) in [
        (
            "<div><header>Top</header><main><outlet /></main><footer>End</footer></div>",
            "<div>Top</div> <h1>Home</h1> <div>End</div>",
        ),
        (
            "<div><header>Top</header><logic :if=\"ready\"><outlet /></logic></div>",
            "<div>Top</div> <h1>Home</h1>",
        ),
    ] {
        let mut files = files.to_vec();
        files.push(("client/components/app/shell/view.html", layout));
        assert_eq!(FixedTextFixture::of_files(&files), expected);
    }
}

#[test]
fn preformatted_text_keeps_its_spaces_and_other_text_does_not() {
    let text =
        FixedTextFixture::of_view("<main><p>\n  One\n      two\n</p><pre>a\n    b</pre></main>");

    assert_eq!(text, "<p>One\ntwo</p> <pre>a\n    b</pre>");
}

#[test]
fn the_text_part_is_the_same_in_every_build() {
    let files = [
        (FixedTextFixture::PAGE, "<page-home />"),
        (
            "client/components/page/home/view.html",
            "<main><h1>Home</h1></main>",
        ),
    ];

    assert_eq!(
        FixedTextFixture::build(&files),
        FixedTextFixture::build(&files)
    );
}
