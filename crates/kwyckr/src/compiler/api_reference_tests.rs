#![allow(clippy::expect_used)]

mod csharp;
mod dart;
mod fsharp_markers;
mod go;
mod groovy;
mod java;
mod javascript;
mod kotlin;
mod php;
mod python;
mod ruby;
mod rust;
mod typescript;

use super::ApiReference;
use crate::ProjectDiscovery;
use crate::one_test_per_case::one_test_per_case;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

struct ApiDocument;

impl ApiDocument {
    const FILE: &'static str = "api.json";
    const ROUTES: &'static str = "routes";
    const MODELS: &'static str = "models";
    const METHODS: &'static str = "methods";
    const GET: &'static str = "GET";
    const ERRORS: &'static str = "errors";
    const POINTER_MARKS: [char; 2] = ['&', '*'];

    fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, contents).expect("file");
    }

    fn written(root: &Path) -> Value {
        let project = ProjectDiscovery::discover(root).expect("discovery");
        let files = ApiReference::published_files(project.route_graph()).expect("api reference");
        let bytes = files
            .into_iter()
            .find(|(path, _)| path == Path::new(Self::FILE))
            .map(|(_, bytes)| bytes)
            .expect("api.json");
        serde_json::from_slice(&bytes).expect("api.json is JSON")
    }

    fn get_errors(document: &Value) -> Vec<(String, u64)> {
        let mut published = Vec::new();
        for route in document[Self::ROUTES].as_array().expect("routes") {
            let errors = route[Self::METHODS][Self::GET][Self::ERRORS].as_array();
            published.extend(errors.into_iter().flatten().map(Self::named_status));
        }
        published
    }

    fn named_status(error: &Value) -> (String, u64) {
        let name = error["type"].as_str().expect("error type");
        let bare = name.trim_start_matches(Self::POINTER_MARKS).to_owned();
        (bare, error["status"].as_u64().expect("error status"))
    }

    fn missing(published: &[(String, u64)], expected: &[(&str, u64)]) -> Vec<String> {
        expected
            .iter()
            .filter(|wanted| !Self::lists(published, wanted))
            .map(|(name, status)| format!("{name} {status}"))
            .collect()
    }

    fn lists(published: &[(String, u64)], wanted: &(&str, u64)) -> bool {
        let (name, status) = *wanted;
        published
            .iter()
            .any(|(found, found_status)| found.ends_with(name) && *found_status == status)
    }

    fn route<'document>(document: &'document Value, path: &str) -> &'document Value {
        document[Self::ROUTES]
            .as_array()
            .expect("routes")
            .iter()
            .find(|route| route["path"] == path)
            .unwrap_or_else(|| panic!("no {path} route in {document}"))
    }
}

struct ErrorProject {
    name: &'static str,
    extension: &'static str,
    files: &'static [(&'static str, &'static str)],
    replacements: &'static [(&'static str, &'static str)],
    published: &'static [(&'static str, u64)],
}

impl ErrorProject {
    const NOT_FOUND: (&'static str, u64) = ("OrderNotFound", 404);
    const GONE: (&'static str, u64) = ("OrderGone", 410);
    const HANDLED: [(&'static str, u64); 2] = [Self::NOT_FOUND, Self::GONE];
    const CATCH_ALL_FIRST_HANDLED: [(&'static str, u64); 3] =
        [Self::NOT_FOUND, Self::GONE, ("error", 400)];
    const ASYNCHRONOUS_PYTHON: [(&'static str, &'static str); 2] = [
        ("    def ", "    async def "),
        (
            "return self.orders.find()",
            "return await self.orders.find()",
        ),
    ];
    const PYTHON_EXTENSION: &'static str = "py";
    const GO_EXTENSION: &'static str = "go";

    const ALL: [Self; 14] = [
        Self::plain("cs", Self::CSHARP_FILES),
        Self::plain("dart", Self::DART_FILES),
        Self::plain("groovy", Self::GROOVY_FILES),
        Self::plain("java", Self::JAVA_FILES),
        Self::plain("js", Self::JAVASCRIPT_FILES),
        Self::plain("kt", Self::KOTLIN_FILES),
        Self::plain("php", Self::PHP_FILES),
        Self::plain("rb", Self::RUBY_FILES),
        Self::plain("ts", Self::TYPESCRIPT_FILES),
        Self::plain(Self::PYTHON_EXTENSION, Self::PYTHON_FILES),
        Self {
            name: "py-async",
            extension: Self::PYTHON_EXTENSION,
            files: Self::PYTHON_FILES,
            replacements: &Self::ASYNCHRONOUS_PYTHON,
            published: &Self::HANDLED,
        },
        Self::plain(Self::GO_EXTENSION, &Self::GO_FILES),
        Self {
            name: "go-catch-all-first",
            extension: Self::GO_EXTENSION,
            files: &Self::GO_CATCH_ALL_FIRST_FILES,
            replacements: &[],
            published: &Self::CATCH_ALL_FIRST_HANDLED,
        },
        Self::plain("rs", &Self::RUST_FILES),
    ];

    const fn plain(
        extension: &'static str,
        files: &'static [(&'static str, &'static str)],
    ) -> Self {
        Self {
            name: extension,
            extension,
            files,
            replacements: &[],
            published: &Self::HANDLED,
        }
    }

    fn named(name: &str) -> &'static Self {
        Self::ALL
            .iter()
            .find(|project| project.name == name)
            .expect("error project")
    }

    fn write(&self, root: &Path) {
        for (name, source) in self.files {
            let relative = format!("server/{name}.{}", self.extension);
            ApiDocument::write(root, &relative, &self.changed(source));
        }
    }

    fn changed(&self, source: &str) -> String {
        let mut changed = source.to_owned();
        for (from, to) in self.replacements {
            changed = changed.replace(from, to);
        }
        changed
    }
}

fn assert_get_routes_list_the_handled_errors(name: &str) {
    let project = ErrorProject::named(name);
    let root = tempfile::tempdir().expect("project");
    project.write(root.path());
    let document = ApiDocument::written(root.path());
    let published = ApiDocument::get_errors(&document);
    let missing = ApiDocument::missing(&published, project.published);
    assert!(
        missing.is_empty(),
        "{name}: missing {missing:?} in {document}"
    );
}

one_test_per_case!(
    error_handlers_publish_their_errors_in_api_json,
    assert_get_routes_list_the_handled_errors,
    all ErrorProject::ALL.map(|project| project.name),
    [
        csharp => "cs",
        dart => "dart",
        groovy => "groovy",
        java => "java",
        javascript => "js",
        kotlin => "kt",
        php => "php",
        ruby => "rb",
        typescript => "ts",
        python => "py",
        python_asynchronous => "py-async",
        go => "go",
        go_concrete_handlers_win_over_a_catch_all_declared_first => "go-catch-all-first",
        rust => "rs",
    ]
);

struct SchemaProject {
    extension: &'static str,
    files: [(&'static str, &'static str); 2],
}

impl SchemaProject {
    const ALL: [Self; 2] = [Self::FSHARP, Self::LUA];

    const FSHARP: Self = Self {
        extension: "fs",
        files: [
            (
                "server/models/Item.fs",
                "type Item = { Name: string; Level: int64; Note: string option }\n",
            ),
            (
                "server/controllers/ItemsController.fs",
                "open Models\n\n[<RequestRoute(\"/items\")>]\n[<Public>]\ntype ItemsController() =\n    [<GetRoute(\"/{id}\")>]\n    member this.GetItems([<FromPath>] id: int64, [<FromQuery(\"tag\")>] label: string option) : Item list =\n        [ { Name = \"read\"; Level = id; Note = label } ]\n\n    [<PutRoute(\"/{id}\")>]\n    member this.PutItem([<FromPath>] id: int64, [<FromBody>] item: Item) : Item =\n        { item with Level = id }\n",
            ),
        ],
    };

    const LUA: Self = Self {
        extension: "lua",
        files: [
            (
                "server/models/Item.lua",
                "---@class Item\n---@field name string\n---@field level integer\n---@field note string?\nItem = {}\n",
            ),
            (
                "server/controllers/ItemsController.lua",
                "-- @RequestRoute(\"/items\")\n-- @Public\n---@class ItemsController\nItemsController = {}\n\n---@param id integer\n---@param label string?\n---@return Item[]\n-- @GetRoute(\"/{id}\")\nfunction ItemsController:get_items(\n  -- @FromPath\n  id,\n  -- @FromQuery(\"tag\")\n  label\n)\n  return { { name = \"read\", level = id, note = label } }\nend\n\n---@param id integer\n---@param item Item\n---@return Item\n-- @PutRoute(\"/{id}\")\nfunction ItemsController:put_item(\n  -- @FromPath\n  id,\n  -- @FromBody\n  item\n)\n  item.level = id\n  return item\nend\n",
            ),
        ],
    };

    fn named(extension: &str) -> &'static Self {
        Self::ALL
            .iter()
            .find(|project| project.extension == extension)
            .expect("schema project")
    }

    fn write(&self, root: &Path) {
        for (relative, source) in self.files {
            ApiDocument::write(root, relative, source);
        }
    }

    fn methods() -> Value {
        json!({
            "GET": {
                "request": {
                    "parameters": {"id": {"type": "integer"}},
                    "query": {"tag?": {"anyOf": [{"type": "string"}, {"type": "null"}]}}
                },
                "status": 200,
                "ok": {"type": "array", "items": {"$ref": "#/models/Item"}}
            },
            "PUT": {
                "request": {
                    "parameters": {"id": {"type": "integer"}},
                    "body": {"$ref": "#/models/Item"}
                },
                "status": 200,
                "ok": {"$ref": "#/models/Item"}
            }
        })
    }

    fn item() -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "level": {"type": "integer"},
                "note": {"anyOf": [{"type": "string"}, {"type": "null"}]}
            },
            "required": ["name", "level"],
            "additionalProperties": false
        })
    }

    fn expected() -> Value {
        json!({
            "routes": [{
                "route": "/items/_id",
                "path": "/items/{id}",
                "parameters": ["id"],
                "methods": Self::methods(),
            }],
            "models": {"Item": Self::item()},
        })
    }
}

fn assert_api_json_has_the_route_schema_and_models(extension: &str) {
    let project = SchemaProject::named(extension);
    let root = tempfile::tempdir().expect("project");
    project.write(root.path());
    let document = ApiDocument::written(root.path());
    let written = json!({
        "routes": document[ApiDocument::ROUTES],
        "models": document[ApiDocument::MODELS],
    });
    assert_eq!(written, SchemaProject::expected(), "{document}");
}

one_test_per_case!(
    a_route_writes_its_schema_into_api_json,
    assert_api_json_has_the_route_schema_and_models,
    all SchemaProject::ALL.map(|project| project.extension),
    [
        fsharp => "fs",
        lua => "lua",
    ]
);

struct MarkerProject;

impl MarkerProject {
    const RECEIPTS_PATH: &'static str = "/receipts";

    fn write(root: &Path) {
        for (relative, source) in Self::FILES.into_iter().chain([Self::RECEIPTS]) {
            ApiDocument::write(root, relative, source);
        }
    }

    fn receipts_errors(document: &Value) -> String {
        let receipts = ApiDocument::route(document, Self::RECEIPTS_PATH);
        receipts[ApiDocument::METHODS][ApiDocument::GET][ApiDocument::ERRORS].to_string()
    }
}

#[test]
fn fsharp_markers_publish_the_receipts_errors_in_api_json() {
    let root = tempfile::tempdir().expect("project");
    MarkerProject::write(root.path());
    let document = ApiDocument::written(root.path());
    let errors = MarkerProject::receipts_errors(&document);
    assert!(errors.contains(ErrorProject::NOT_FOUND.0), "{document}");
    assert!(errors.contains("404"), "{document}");
}
