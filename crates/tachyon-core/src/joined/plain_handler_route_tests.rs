use crate::HandlerSource;
use crate::MigrationFix;
use crate::MigrationFixPlan;
use kwyckr_migrate::test_support::migrate::VisibilityOff;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

struct PlainHandler {
    extension: &'static str,
    source: &'static str,
    expected: &'static str,
}

impl PlainHandler {
    const ALL: [Self; 9] = [
        Self {
            extension: "js",
            source: "// @ts-check\n\nexport class Handler {\n  static GET(request) {\n    return { id: request.path }\n  }\n\n  static POST() {\n    return Handler.saved()\n  }\n\n  static saved() {\n    return { saved: true }\n  }\n}\n",
            expected: "// @ts-check\n\n@RequestRoute(\"/orders/{id}\")\n@Public\nexport class OrdersIdController {\n  @GetRoute\n  get(request) {\n    return { id: request.path }\n  }\n\n  @PostRoute\n  post() {\n    return OrdersIdController.saved()\n  }\n\n  static saved() {\n    return { saved: true }\n  }\n}\n",
        },
        Self {
            extension: "py",
            source: "class Handler:\n    __label = \"order\"\n\n    @staticmethod\n    def GET(request):\n        return {\"label\": Handler.__label}\n\n    @staticmethod\n    def DELETE():\n        return {}\n",
            expected: "@request_route(\"/orders/{id}\")\n@public\nclass OrdersIdController:\n    __label = \"order\"\n\n    @get_route\n    def get(self, request):\n        return {\"label\": OrdersIdController.__label}\n\n    @delete_route\n    def delete(self):\n        return {}\n",
        },
        Self {
            extension: "php",
            source: "<?php\nclass Handler {\n    public static function GET($request) {\n        return ['id' => 1];\n    }\n}\n",
            expected: "<?php\n#[RequestRoute(\"/orders/{id}\")]\n#[Public]\nclass OrdersIdController {\n    #[GetRoute]\n    public function get() {\n        return ['id' => 1];\n    }\n}\n",
        },
        Self {
            extension: "java",
            source: "public class Handler {\n    public static Object GET(YonRequest request) {\n        return \"ok\";\n    }\n}\n",
            expected: "@RequestRoute(\"/orders/{id}\")\n@Public\npublic class OrdersIdController {\n    @GetRoute\n    public Object get() {\n        return \"ok\";\n    }\n}\n",
        },
        Self {
            extension: "kt",
            source: "object Handler {\n    @JvmStatic\n    fun GET(request: YonRequest): Any? {\n        return mapOf(\"id\" to 1)\n    }\n}\n",
            expected: "@RequestRoute(\"/orders/{id}\")\n@Public\nclass OrdersIdController {\n    @GetRoute\n    fun get(): Any? {\n        return mapOf(\"id\" to 1)\n    }\n}\n",
        },
        Self {
            extension: "cs",
            source: "static class Handler {\n    public static object GET(YonRequest request) {\n        return new { id = 1 };\n    }\n}\n",
            expected: "[RequestRoute(\"/orders/{id}\")]\n[Public]\nclass OrdersIdController {\n    [GetRoute]\n    public object Get() {\n        return new { id = 1 };\n    }\n}\n",
        },
        Self {
            extension: "dart",
            source: "class Handler {\n  static Object? GET(YonRequest request) {\n    return {'id': 1};\n  }\n}\n",
            expected: "@RequestRoute(\"/orders/{id}\")\n@Public\nclass OrdersIdController {\n  @GetRoute\n  Object? get() {\n    return {'id': 1};\n  }\n}\n",
        },
        Self {
            extension: "go",
            source: "type Handler struct{}\n\nfunc (Handler) GET(request *YonRequest) any {\n\treturn map[string]any{\"id\": 1}\n}\n",
            expected: "// @RequestRoute(\"/orders/{id}\")\n// @Public\ntype OrdersIdController struct{}\n\n// @GetRoute\nfunc (OrdersIdController) Get() any {\n\treturn map[string]any{\"id\": 1}\n}\n",
        },
        Self {
            extension: "cpp",
            source: "#include <string>\n\nclass Handler {\npublic:\n    static std::string GET() {\n        return Handler::label();\n    }\n\n    static void DELETE() {}\n\n    static std::string label() { return \"order\"; }\n};\n",
            expected: "#pragma once\n#include <string>\n\nclass [[RequestRoute(\"/orders/{id}\")]] [[Public]] OrdersIdController {\npublic:\n    [[GetRoute]]\n    std::string getOrdersId() {\n        return OrdersIdController::label();\n    }\n\n    [[DeleteRoute]]\n    void deleteOrdersId() {}\n\n    static std::string label() { return \"order\"; }\n};\n",
        },
    ];
}

fn project() -> TempDir {
    let project = tempfile::tempdir().expect("project");
    VisibilityOff::write(project.path());
    project
}

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("folders");
    fs::write(path, contents).expect("file");
}

fn read(root: &Path, relative: &str) -> String {
    fs::read_to_string(root.join(relative)).expect("file")
}

fn plan(root: &Path) -> MigrationFixPlan {
    MigrationFix::plan(root).expect("plan")
}

fn assert_routes(root: &Path, relative: &str, expected: &[(&str, &str)]) {
    let source = HandlerSource::discover(root, relative)
        .unwrap_or_else(|failure| panic!("{relative}: {failure}"));
    let routes: Vec<(String, String)> = source
        .routes()
        .iter()
        .map(|route| {
            (
                route.verb.clone(),
                route.pattern.clone().unwrap_or_default(),
            )
        })
        .collect();
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(verb, pattern)| (String::from(*verb), String::from(*pattern)))
        .collect();
    assert_eq!(routes, expected, "{relative}");
}

#[test]
fn a_plain_handler_becomes_a_controller_in_every_language_that_has_one() {
    for handler in PlainHandler::ALL {
        let project = project();
        let from = format!("server/routes/orders/_id/yon.{}", handler.extension);
        let written = [handler.extension, "hpp"][usize::from(handler.extension == "cpp")];
        let to = format!("server/controllers/OrdersIdController.{written}");
        write(project.path(), &from, handler.source);
        let plan = plan(project.path());
        let text = plan.to_text(false);
        assert!(text.contains(&format!("move     {from} -> {to}")), "{text}");
        plan.write(project.path()).expect("write");
        assert_eq!(read(project.path(), &to), handler.expected, "{text}");
        assert!(!project.path().join("server/routes").exists(), "{text}");
        if handler.extension == "cs" {
            let mut probe = std::process::Command::new("dotnet");
            probe.arg("--version");
            match yckr_core::external_command::run_sync(
                &mut probe,
                std::time::Duration::from_secs(10),
                4096,
            ) {
                Err(yckr_core::external_command::ToolError::Spawn(error))
                    if error.kind() == std::io::ErrorKind::NotFound =>
                {
                    eprintln!(
                        "deferring C# migrated controller native route discovery: dotnet is unavailable"
                    );
                    continue;
                }
                Err(error) => panic!("C# SDK availability probe failed: {error}"),
                Ok(result) => assert!(
                    result.status.success(),
                    "C# SDK availability probe failed:\n{}\n{}",
                    String::from_utf8_lossy(&result.stdout),
                    String::from_utf8_lossy(&result.stderr)
                ),
            }
        }
        let verbs: &[(&str, &str)] = match handler.extension {
            "js" => &[("GET", "/orders/_id"), ("POST", "/orders/_id")],
            "py" | "cpp" => &[("GET", "/orders/_id"), ("DELETE", "/orders/_id")],
            _ => &[("GET", "/orders/_id")],
        };
        assert_routes(project.path(), &to, verbs);
    }
}
