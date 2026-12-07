use super::MigrationFix;
use std::fs;
use tempfile::TempDir;

struct GoController;

impl GoController {
    const PATH: &'static str = "server/controllers/OrdersController.go";
    const OLD_MARKERS_BESIDE_A_MARKER_SHAPED_LITERAL: &'static str = "package main\n#[RequestRoute(\"/orders\")]\n#[Public]\ntype OrdersController struct{}\n#[GetRoute]\nfunc (controller *OrdersController) GetOrder() string { return `#[Service]` }\n";
    const MARKER_SHAPED_TEXT_IN_COMMENTS_AND_STRINGS: &'static str = "package main\n\n// @RequestRoute(\"/orders\")\n// @Public\ntype OrdersController struct{}\n\n// @GetRoute(\"/{id}\")\nfunc (controller *OrdersController) GetOrder(\n\t// @FromPath\n\tid int,\n) int {\n\t/*\n\t// @UnknownBlock\n\t*/\n\ttext := `\n// @UnknownRaw\n#[Service]\n`\n\t_ = text\n\t_ = \"// @UnknownQuoted\"\n\t// @param id\n\treturn id\n}\n";
    const OLD_INLINE_PARAMETER_MARKERS: &'static str = "package main\n#[RequestRoute(\"/orders\")]\n#[Public]\ntype OrdersController struct{}\n#[GetRoute(\"/{id}\")]\nfunc (controller *OrdersController) GetOrder(#[FromPath] id int, #[FromQuery] limit int) int { return id + limit }\n";
    const MULTI_LINE_AND_GROUPED_OLD_MARKERS: &'static str = "package main\n\n#[RequestRoute(\n    \"/orders\"\n)]\n#[Public]\ntype OrdersController struct{}\n\n#[GetRoute(\"/{id}\"), ResponseStatus(201)]\nfunc (controller *OrdersController) GetOrder(#[FromPath] id int, #[FromQuery] limit int) int {\n\treturn id + limit\n}\n";
    const MULTI_LINE_SCHEDULE_ARGUMENT: &'static str = "package main\n\n#[Schedule({\n  \"cron\": \"* * * * *\",\n  \"zone\": \"UTC\"\n})]\ntype OrdersController struct{}\n";
    const RAW_STRING_SCHEDULE_ARGUMENT: &'static str =
        "package main\n\n#[Schedule(`\n* * * * *\n`)]\ntype OrdersController struct{}\n";

    fn create(source: &str) -> TempDir {
        let project = tempfile::tempdir().expect("project");
        let path = project.path().join(Self::PATH);
        fs::create_dir_all(path.parent().expect("parent")).expect("controllers");
        fs::write(path, source).expect("controller");
        project
    }

    fn migrated(source: &str) -> (TempDir, String) {
        let project = Self::create(source);
        MigrationFix::plan(project.path())
            .expect("migration plan")
            .write(project.path())
            .expect("migration");
        let text = fs::read_to_string(project.path().join(Self::PATH)).expect("migrated source");
        (project, text)
    }

    fn change_count(project: &TempDir) -> usize {
        MigrationFix::plan(project.path())
            .expect("plan")
            .change_count()
    }

    fn plan_text(source: &str) -> String {
        let project = Self::create(source);
        MigrationFix::plan(project.path())
            .expect("manual plan")
            .to_text(false)
    }
}

#[test]
fn go_old_markers_become_comment_lines_and_a_marker_shaped_literal_stays_text() {
    let (project, text) =
        GoController::migrated(GoController::OLD_MARKERS_BESIDE_A_MARKER_SHAPED_LITERAL);
    assert!(text.contains("// @RequestRoute(\"/orders\")"), "{text}");
    assert!(text.contains("`#[Service]`"), "{text}");
    assert_eq!(GoController::change_count(&project), 0);
}

#[test]
fn go_marker_shaped_text_inside_comments_and_strings_needs_no_migration() {
    let project = GoController::create(GoController::MARKER_SHAPED_TEXT_IN_COMMENTS_AND_STRINGS);
    assert_eq!(GoController::change_count(&project), 0);
}

#[test]
fn go_old_inline_parameter_markers_become_comment_lines() {
    let (project, text) = GoController::migrated(GoController::OLD_INLINE_PARAMETER_MARKERS);
    assert!(text.contains("// @FromPath\n"), "{text}");
    assert!(text.contains("// @FromQuery\n"), "{text}");
    assert!(!text.contains("#["), "{text}");
    assert_eq!(GoController::change_count(&project), 0);
}

#[test]
fn go_multi_line_and_grouped_old_markers_become_one_line_each() {
    let (project, text) = GoController::migrated(GoController::MULTI_LINE_AND_GROUPED_OLD_MARKERS);
    assert!(
        text.contains("\n// @RequestRoute(\"/orders\")\n// @Public\ntype OrdersController"),
        "{text}"
    );
    assert!(
        text.contains("\n// @GetRoute(\"/{id}\")\n// @ResponseStatus(201)\nfunc"),
        "{text}"
    );
    assert!(
        text.contains("GetOrder(\n\t// @FromPath\n\tid int,\n\t// @FromQuery\n\tlimit int) int {"),
        "{text}"
    );
    assert_eq!(GoController::change_count(&project), 0);
}

#[test]
fn go_multi_line_old_marker_arguments_join_one_comment_line() {
    let (_project, text) = GoController::migrated(GoController::MULTI_LINE_SCHEDULE_ARGUMENT);
    assert!(
        text.contains(
            "\n// @Schedule({\"cron\": \"* * * * *\", \"zone\": \"UTC\"})\ntype OrdersController"
        ),
        "{text}"
    );
}

#[test]
fn go_an_old_marker_with_a_multi_line_raw_string_argument_stays_a_manual_step() {
    let text = GoController::plan_text(GoController::RAW_STRING_SCHEDULE_ARGUMENT);
    assert!(
        text.contains("cannot become one `// @Name(...)` line"),
        "{text}"
    );
}
