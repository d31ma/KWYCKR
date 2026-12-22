use super::{ClientViewRenderer, ComponentRegistry, Scope, ServiceRegistry, TemplateFrontend};
use crate::Failure;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

struct NamedView;

impl NamedView {
    const VIEW: &'static str = "client/components/monitor/overview/view.html";
    const PAGE: &'static str = "<monitor-overview />";
    const MONITOR: &'static str = "use crate::models::DriveReading;\n\n#[Service]\nstruct MonitorService {\n    #[LocalState] cpu_text: String,\n    drives: Vec<DriveReading>,\n    main: Option<DriveReading>,\n}\n\nimpl MonitorService {\n    pub fn drive(&self) -> DriveReading { self.drives[0].clone() }\n}\n";
    const DRIVE: &'static str = "use crate::models::DriveOwner;\n\n#[derive(Clone)]\npub struct DriveReading {\n    pub name: String,\n    pub used_percent: f64,\n    pub owner: DriveOwner,\n}\n";
    const OWNER: &'static str =
        "#[derive(Clone)]\npub struct DriveOwner {\n    pub full_name: String,\n}\n";
    const GO_SERVICE: &'static str =
        "// @Service\ntype ShelfService struct {\n\tBooks []Book\n\tNovel Novel\n}\n";
    const GO_MODEL: &'static str = "type Book struct {\n\tTitle string `json:\"title\"`\n\tPageCount int `json:\"page_count\"`\n\tAuthorName string\n}\n";
    const GO_NOVEL: &'static str = "type Novel struct {\n\tBook\n\tPlot string\n}\n";

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, source).expect("source");
    }

    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in files {
            Self::write(root.path(), relative, source);
        }
        root
    }

    fn render_files(files: &[(&str, &str)], page: &str) -> Result<(), Failure> {
        let root = Self::project(files);
        let components = ComponentRegistry::discover(root.path()).expect("components");
        let services = ServiceRegistry::discover(root.path()).expect("services");
        let program =
            TemplateFrontend::compile(page, "client/pages/view.html", &components.names())
                .expect("page");
        ClientViewRenderer::new(&components, &services, &BTreeSet::new())
            .render(&program, "index.html", &Scope::new(), "/")
            .map(|_| ())
    }

    fn render(view: &str) -> Result<(), Failure> {
        Self::render_files(
            &[
                ("client/services/MonitorService.rs", Self::MONITOR),
                ("client/models/DriveReading.rs", Self::DRIVE),
                ("client/models/DriveOwner.rs", Self::OWNER),
                ("client/services/ShelfService.go", Self::GO_SERVICE),
                ("client/models/Book.go", Self::GO_MODEL),
                ("client/models/Novel.go", Self::GO_NOVEL),
                (
                    "client/components/drive/row/view.html",
                    "<p>{drive.usedPercent}</p>",
                ),
                (
                    "client/components/drive/line/view.html",
                    "<p>{drive.used_percent} {label}</p>",
                ),
                (Self::VIEW, view),
            ],
            Self::PAGE,
        )
    }

    fn refused(view: &str, parts: &[&str]) {
        let text = Self::render(view)
            .expect_err("an unknown name is refused")
            .to_string();
        Self::contains(&text, "KW1311");
        for part in parts {
            Self::contains(&text, part);
        }
    }

    fn contains(text: &str, part: &str) {
        assert!(text.contains(part), "missing {part:?} in: {text}");
    }

    fn render_language(file: &str, source: &str, view: &str) -> Result<(), Failure> {
        Self::render_files(&[(file, source), (Self::VIEW, view)], Self::PAGE)
    }

    fn refuses_an_absent_word(file: &str, source: &str) {
        let text = Self::render_language(file, source, "<p>{shop.nosuch}</p>")
            .expect_err("a word that the service never writes is refused")
            .to_string();
        Self::contains(&text, "nosuch is not a member of ShopService");
        let known = Self::render_language(file, source, "<p>{shop.total}</p>");
        assert!(known.is_ok(), "{file}: {known:?}");
    }

    fn accepts_an_absent_word(file: &str, source: &str) {
        let rendered = Self::render_language(file, source, "<p>{shop.nosuch}</p>");
        assert!(rendered.is_ok(), "{file}: {rendered:?}");
    }
}

#[test]
fn an_unknown_service_member_names_the_view_the_line_and_the_word() {
    NamedView::refused(
        "<section>\n  <p>{monitor.nosuch}</p>\n</section>",
        &[
            "client/components/monitor/overview/view.html line 2: The view reads monitor.nosuch, but nosuch is not a member of MonitorService.",
            "view.html:24..30",
            "MonitorService has cpuText, drive, drives, main.",
            "A member reaches the view only when its type is text",
        ],
    );
}

#[test]
fn a_service_member_in_snake_case_suggests_the_camel_case_name() {
    NamedView::refused(
        "<p>{monitor.cpu_text}</p>",
        &["did you mean cpuText?", "Write monitor.cpuText."],
    );
}

#[test]
fn a_misspelt_service_member_suggests_the_nearest_name() {
    NamedView::refused("<p>{monitor.cpuTxt}</p>", &["did you mean cpuText?"]);
}

#[test]
fn a_model_field_in_camel_case_suggests_the_json_name() {
    NamedView::refused(
        "<loop :for=\"drive of monitor.drives\">\n  <p>{drive.usedPercent}</p>\n</loop>",
        &[
            "line 2: The view reads drive.usedPercent, but usedPercent is not a field of the model DriveReading; did you mean used_percent?",
            "A view writes a model field exactly as its JSON name. Write drive.used_percent.",
        ],
    );
}

#[test]
fn an_unknown_model_field_lists_the_fields() {
    NamedView::refused(
        "<loop :for=\"drive of monitor.drives\"><p>{drive.zebra}</p></loop>",
        &["DriveReading has name, used_percent, owner."],
    );
}

#[test]
fn a_field_of_a_model_inside_a_model_is_checked() {
    NamedView::refused(
        "<loop :for=\"drive of monitor.drives\"><p>{drive.owner.fullName}</p></loop>",
        &["fullName is not a field of the model DriveOwner; did you mean full_name?"],
    );
}

#[test]
fn an_optional_model_field_is_checked() {
    NamedView::refused(
        "<p>{monitor.main.usedPercent}</p>",
        &["did you mean used_percent?"],
    );
}

#[test]
fn a_model_that_a_method_returns_is_checked() {
    NamedView::refused(
        "<p>{monitor.drive().usedPercent}</p>",
        &[
            "The view reads monitor.drive().usedPercent",
            "did you mean used_percent?",
        ],
    );
}

#[test]
fn an_indexed_model_is_checked() {
    NamedView::refused(
        "<p>{monitor.drives[0].usedPercent}</p>",
        &["did you mean used_percent?"],
    );
}

#[test]
fn a_model_passed_to_a_component_is_checked_in_the_view_of_that_component() {
    NamedView::refused(
        "<loop :for=\"drive of monitor.drives\"><drive-row :drive=\"drive\" /></loop>",
        &["client/components/drive/row/view.html line 1: The view reads drive.usedPercent"],
    );
}

#[test]
fn a_go_model_field_uses_its_json_name() {
    NamedView::refused(
        "<loop :for=\"book of shelf.books\"><p>{book.title} {book.pageCount}</p></loop>",
        &["pageCount is not a field of the model Book; did you mean page_count?"],
    );
}

#[test]
fn a_go_model_field_without_a_tag_lowers_only_its_first_letter() {
    NamedView::refused(
        "<loop :for=\"book of shelf.books\"><p>{book.authorName} {book.AuthorName}</p></loop>",
        &["AuthorName is not a field of the model Book; did you mean authorName?"],
    );
}

#[test]
fn a_go_model_that_embeds_another_keeps_unknown_fields() {
    NamedView::render("<p>{shelf.novel.plot} {shelf.novel.title} {shelf.novel.book.title}</p>")
        .expect("accepted");
}

#[test]
fn a_javascript_global_is_refused() {
    NamedView::refused(
        "<loop :for=\"drive of monitor.drives\">\n<p>{Math.round(drive.used_percent)}</p></loop>",
        &[
            "line 2: The view uses Math, but a view has no Math.",
            "Compute the value in a service",
        ],
    );
}

#[test]
fn a_call_of_a_bare_unknown_name_is_refused() {
    NamedView::refused(
        "<p>{parseInt(monitor.cpuText)}</p>",
        &["The view uses parseInt, but a view has no parseInt."],
    );
}

#[test]
fn conditions_attributes_and_events_are_checked() {
    for view in [
        "<logic :if=\"monitor.nosuch\"><p>Yes</p></logic>",
        "<p :title=\"monitor.nosuch\">Text</p>",
        "<button on:click=\"monitor.nosuch()\">Run</button>",
        "<button on:click=\"monitor.drive(monitor.nosuch)\">Run</button>",
        "<input aria-label=\"Text\" on:input=\"monitor.nosuch = $event.target.value\" />",
    ] {
        NamedView::refused(view, &["nosuch is not a member of MonitorService"]);
    }
}

#[test]
fn two_unknown_names_are_both_reported() {
    NamedView::refused(
        "<p>{monitor.zebra}</p>\n<p>{monitor.giraffe}</p>",
        &[
            "line 1: The view reads monitor.zebra",
            "line 2: The view reads monitor.giraffe",
        ],
    );
}

#[test]
fn names_that_exist_are_accepted() {
    for view in [
        "<p>{monitor.cpuText}</p>",
        "<p>{monitor.cpuText.length} {monitor.drives.length}</p>",
        "<loop :for=\"drive of monitor.drives\"><p>{drive.used_percent.toFixed(0)} {drive.owner.full_name}</p></loop>",
        "<loop :for=\"drive of monitor.drives\"><drive-line :drive=\"drive\" /></loop>",
        "<loop :for=\"monitor of shelf.books\"><p>{monitor.title}</p></loop>",
        "<p>{monitor.cpuText} {page.path}</p>",
    ] {
        let rendered = NamedView::render(view);
        assert!(rendered.is_ok(), "{view}: {rendered:?}");
    }
}

#[test]
fn other_compiled_languages_refuse_a_word_that_the_service_never_writes() {
    for (file, source) in [
        (
            "client/services/ShopService.cs",
            "[Service]\npublic class ShopService\n{\n    public int Total = 1;\n}\n",
        ),
        (
            "client/services/ShopService.fs",
            "[<Service>]\ntype ShopService() =\n    member val Total = 1 with get, set\n",
        ),
        (
            "client/services/ShopService.java",
            "@Service\nclass ShopService {\n    int total = 1;\n}\n",
        ),
        (
            "client/services/ShopService.kt",
            "@Service\nclass ShopService {\n    var total: Int = 1\n}\n",
        ),
        (
            "client/services/ShopService.swift",
            "@Service\nfinal class ShopService {\n  var total: Int = 1\n}\n",
        ),
        (
            "client/services/ShopService.dart",
            "@Service\nclass ShopService {\n  int total = 1;\n}\n",
        ),
        (
            "client/services/ShopService.py",
            "@service\nclass ShopService:\n    total: int\n",
        ),
        (
            "client/services/ShopService.rb",
            "#[Service]\nclass ShopService\n  # @return [Integer]\n  attr_reader :total\nend\n",
        ),
        (
            "client/services/ShopService.lua",
            "-- @Service\n---@class ShopService\nShopService = {}\nShopService.total = 1\n",
        ),
    ] {
        NamedView::refuses_an_absent_word(file, source);
    }
}

#[test]
fn script_services_keep_unknown_members_because_a_script_can_add_them_at_run_time() {
    NamedView::accepts_an_absent_word(
        "client/services/ShopService.js",
        "@Service\nexport default class ShopService { total = 1 }",
    );
    NamedView::accepts_an_absent_word(
        "client/services/ShopService.ts",
        "@Service\nexport default class ShopService { total: number = 1 }",
    );
}

#[test]
fn a_service_with_a_base_class_keeps_unknown_members() {
    NamedView::accepts_an_absent_word(
        "client/services/ShopService.cs",
        "[Service]\npublic class ShopService : ShopBase\n{\n    public int Total = 1;\n}\n",
    );
    NamedView::accepts_an_absent_word(
        "client/services/ShopService.dart",
        "@Service\nclass ShopService extends ShopBase {\n  int total = 1;\n}\n",
    );
}

#[test]
fn a_property_that_is_not_passed_stays_blank() {
    let rendered = NamedView::render("<drive-line :drive=\"monitor.main\" />");
    assert!(rendered.is_ok(), "{rendered:?}");
}
