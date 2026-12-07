use super::MigrationFix;
use super::visibility_off::VisibilityOff;
use std::fs;
use std::path::Path;
use yckr_core::one_test_per_case;

struct RouteFile;

impl RouteFile {
    const ROUTES: &'static str = "server/routes";
    const OLD_ROOT_ROUTE: &'static str = "server/routes/yon.js";
    const HOME_CONTROLLER: &'static str = "HomeController.js\n";
    const ORDER_ROUTE: &'static str = "server/routes/orders/_id/yon";
    const ORDER_CONTROLLER: &'static str = "server/controllers/OrdersIdController";
    const PLAIN_HANDLERS: [(&'static str, &'static str, &'static str, &'static str); 9] = [
        (
            "js",
            "js",
            "// @ts-check\n\nexport class Handler {\n  static GET(request) {\n    return { id: request.path }\n  }\n\n  static POST() {\n    return Handler.saved()\n  }\n\n  static saved() {\n    return { saved: true }\n  }\n}\n",
            "// @ts-check\n\n@RequestRoute(\"/orders/{id}\")\n@Public\nexport class OrdersIdController {\n  @GetRoute\n  get(request) {\n    return { id: request.path }\n  }\n\n  @PostRoute\n  post() {\n    return OrdersIdController.saved()\n  }\n\n  static saved() {\n    return { saved: true }\n  }\n}\n",
        ),
        (
            "py",
            "py",
            "class Handler:\n    __label = \"order\"\n\n    @staticmethod\n    def GET(request):\n        return {\"label\": Handler.__label}\n\n    @staticmethod\n    def DELETE():\n        return {}\n",
            "@request_route(\"/orders/{id}\")\n@public\nclass OrdersIdController:\n    __label = \"order\"\n\n    @get_route\n    def get(self, request):\n        return {\"label\": OrdersIdController.__label}\n\n    @delete_route\n    def delete(self):\n        return {}\n",
        ),
        (
            "php",
            "php",
            "<?php\nclass Handler {\n    public static function GET($request) {\n        return ['id' => 1];\n    }\n}\n",
            "<?php\n#[RequestRoute(\"/orders/{id}\")]\n#[Public]\nclass OrdersIdController {\n    #[GetRoute]\n    public function get() {\n        return ['id' => 1];\n    }\n}\n",
        ),
        (
            "java",
            "java",
            "public class Handler {\n    public static Object GET(YonRequest request) {\n        return \"ok\";\n    }\n}\n",
            "@RequestRoute(\"/orders/{id}\")\n@Public\npublic class OrdersIdController {\n    @GetRoute\n    public Object get() {\n        return \"ok\";\n    }\n}\n",
        ),
        (
            "kt",
            "kt",
            "object Handler {\n    @JvmStatic\n    fun GET(request: YonRequest): Any? {\n        return mapOf(\"id\" to 1)\n    }\n}\n",
            "@RequestRoute(\"/orders/{id}\")\n@Public\nclass OrdersIdController {\n    @GetRoute\n    fun get(): Any? {\n        return mapOf(\"id\" to 1)\n    }\n}\n",
        ),
        (
            "cs",
            "cs",
            "static class Handler {\n    public static object GET(YonRequest request) {\n        return new { id = 1 };\n    }\n}\n",
            "[RequestRoute(\"/orders/{id}\")]\n[Public]\nclass OrdersIdController {\n    [GetRoute]\n    public object Get() {\n        return new { id = 1 };\n    }\n}\n",
        ),
        (
            "dart",
            "dart",
            "class Handler {\n  static Object? GET(YonRequest request) {\n    return {'id': 1};\n  }\n}\n",
            "@RequestRoute(\"/orders/{id}\")\n@Public\nclass OrdersIdController {\n  @GetRoute\n  Object? get() {\n    return {'id': 1};\n  }\n}\n",
        ),
        (
            "go",
            "go",
            "type Handler struct{}\n\nfunc (Handler) GET(request *YonRequest) any {\n\treturn map[string]any{\"id\": 1}\n}\n",
            "// @RequestRoute(\"/orders/{id}\")\n// @Public\ntype OrdersIdController struct{}\n\n// @GetRoute\nfunc (OrdersIdController) Get() any {\n\treturn map[string]any{\"id\": 1}\n}\n",
        ),
        (
            "cpp",
            "hpp",
            "#include <string>\n\nclass Handler {\npublic:\n    static std::string GET() {\n        return Handler::label();\n    }\n\n    static void DELETE() {}\n\n    static std::string label() { return \"order\"; }\n};\n",
            "#pragma once\n#include <string>\n\nclass [[RequestRoute(\"/orders/{id}\")]] [[Public]] OrdersIdController {\npublic:\n    [[GetRoute]]\n    std::string getOrdersId() {\n        return OrdersIdController::label();\n    }\n\n    [[DeleteRoute]]\n    void deleteOrdersId() {}\n\n    static std::string label() { return \"order\"; }\n};\n",
        ),
    ];
    const LANGUAGES: [&'static str; 9] =
        ["js", "py", "php", "java", "kt", "cs", "dart", "go", "cpp"];
    const MANUAL_ROUTES: [(&'static str, &'static str); 2] = [
        (
            "@Controller\nexport class RootController {\n  static GET() {\n    return this.found()\n  }\n}\n",
            "Its static methods use 'this'",
        ),
        (
            "export class RootController {\n  static GET() {\n    return {}\n  }\n}\n",
            "no one class marked @Controller",
        ),
    ];

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, contents).expect("file");
    }

    fn migrated(relative: &str, source: &str, to: &str) -> (String, bool) {
        let project = tempfile::tempdir().expect("project");
        Self::write(project.path(), relative, source);
        let plan = MigrationFix::plan(project.path()).expect("plan");
        plan.write(project.path()).expect("write");
        let written = fs::read_to_string(project.path().join(to))
            .unwrap_or_else(|_| panic!("{to}: {}", plan.to_text(true)));
        (written, project.path().join(relative).exists())
    }

    fn plain_handler(extension: &str) -> (&'static str, &'static str, &'static str) {
        let (_, written, source, expected) = Self::PLAIN_HANDLERS
            .into_iter()
            .find(|handler| handler.0 == extension)
            .expect("a plain handler for the language");
        (written, source, expected)
    }
}

#[test]
fn the_26_36_01_scaffold_route_becomes_the_current_home_controller() {
    let (written, old_left) = RouteFile::migrated(
        RouteFile::OLD_ROOT_ROUTE,
        "@Controller\nexport class RootController {\n  static async GET() {\n    return { ok: true, framework: 'Tachyon' }\n  }\n}\n",
        "server/controllers/HomeController.js",
    );
    assert_eq!(
        written,
        "@RequestRoute(\"/\")\n@Public\nexport class HomeController {\n  @GetRoute\n  async get() {\n    return { ok: true, framework: 'Tachyon' }\n  }\n}\n"
    );
    assert!(!old_left);
}

#[test]
fn a_controller_class_keeps_its_helpers_and_takes_the_route_class_name() {
    let (written, old_left) = RouteFile::migrated(
        "server/routes/orders/_id/yon.ts",
        "@Controller\nexport class OrderController {\n  static GET() {\n    return OrderController.found()\n  }\n\n  static DELETE() {\n    return {}\n  }\n\n  static found() {\n    return { found: true }\n  }\n}\n",
        "server/controllers/OrdersIdController.ts",
    );
    assert_eq!(
        written,
        "@RequestRoute(\"/orders/{id}\")\n@Public\nexport class OrdersIdController {\n  @GetRoute\n  get() {\n    return OrdersIdController.found()\n  }\n\n  @DeleteRoute\n  delete() {\n    return {}\n  }\n\n  static found() {\n    return { found: true }\n  }\n}\n"
    );
    assert!(!old_left);
}

fn assert_a_route_stays_with_a_manual_step(route: (&str, &str)) {
    let (source, problem) = route;
    let project = tempfile::tempdir().expect("project");
    RouteFile::write(project.path(), RouteFile::OLD_ROOT_ROUTE, source);
    let text = MigrationFix::plan(project.path())
        .expect("plan")
        .to_text(false);
    assert!(text.contains(problem), "{text}");
    assert!(!text.contains(RouteFile::HOME_CONTROLLER), "{text}");
}

one_test_per_case!(
    a_controller_route_that_uses_this_or_has_no_marked_class_stays_with_a_manual_step,
    assert_a_route_stays_with_a_manual_step,
    all RouteFile::MANUAL_ROUTES,
    [
        a_static_method_uses_this => RouteFile::MANUAL_ROUTES[0],
        no_class_is_marked_as_a_controller => RouteFile::MANUAL_ROUTES[1],
    ]
);

fn assert_a_plain_handler_becomes_a_controller(extension: &str) {
    let (written_extension, source, expected) = RouteFile::plain_handler(extension);
    let project = tempfile::tempdir().expect("project");
    VisibilityOff::write(project.path());
    let from = format!("{}.{extension}", RouteFile::ORDER_ROUTE);
    let to = format!("{}.{written_extension}", RouteFile::ORDER_CONTROLLER);
    RouteFile::write(project.path(), &from, source);
    let plan = MigrationFix::plan(project.path()).expect("plan");
    let text = plan.to_text(false);
    plan.write(project.path()).expect("write");
    let written = fs::read_to_string(project.path().join(&to)).expect("controller");
    assert!(text.contains(&format!("move     {from} -> {to}")), "{text}");
    assert_eq!(written, expected, "{text}");
    assert!(!project.path().join(RouteFile::ROUTES).exists(), "{text}");
}

one_test_per_case!(
    a_plain_handler_becomes_a_controller_in_every_language_that_has_one,
    assert_a_plain_handler_becomes_a_controller,
    all RouteFile::PLAIN_HANDLERS.map(|handler| handler.0),
    [
        javascript => RouteFile::LANGUAGES[0],
        python => RouteFile::LANGUAGES[1],
        php => RouteFile::LANGUAGES[2],
        java => RouteFile::LANGUAGES[3],
        kotlin => RouteFile::LANGUAGES[4],
        csharp => RouteFile::LANGUAGES[5],
        dart => RouteFile::LANGUAGES[6],
        go => RouteFile::LANGUAGES[7],
        cpp => RouteFile::LANGUAGES[8],
    ]
);
