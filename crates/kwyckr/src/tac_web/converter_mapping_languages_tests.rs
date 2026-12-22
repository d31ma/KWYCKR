#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use crate::required_toolchain::RequiredToolchain;
use crate::tac_lua::LuaRuntimeBuild;
use crate::{BuildOptions, WebCompiler};
use std::path::{Path, PathBuf};
use std::process::Command;
use yckr_core::node_driver::NodeDriver;

struct MappingLanguage {
    extension: &'static str,
    files: &'static [(&'static str, &'static str)],
    provider_check: &'static str,
    ready: fn() -> bool,
}

struct ConverterMapping;

impl ConverterMapping {
    const DRIVER: &'static str = r"import { readFile } from 'node:fs/promises'
globalThis.fetch = async (url) => new Response(await readFile(url))
const { default: CatalogService } = await import('./CatalogService.js')
const service = new CatalogService({})
const result = await service.read()
console.log(JSON.stringify(result))
process.exit(0)
";
    const READ_CALL: &'static str = "const result = await service.read()";
    const NO_PROVIDER_CHECK: &'static str = "";
    const LUA_PROVIDER_CHECK: &'static str = "if (Object.keys(service).some(key => ['converter', 'productConverter'].includes(key))) throw new Error('Converter provider exposed as a page field')\n";
    const PAGE: [(&'static str, &'static str); 2] = [
        ("client/pages/view.html", "<catalog-panel />"),
        (
            "client/components/catalog/panel/view.html",
            "<button on:click=\"catalog.read()\">Map</button>",
        ),
    ];
    const KOTLIN: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.kt",
            "import models.Detail\ndata class Product(val id: Int, val name: String, val detail: Detail, val items: List<Detail>, val secret: String)\n",
        ),
        (
            "client/models/Detail.kt",
            "data class Detail(val name: String, val secret: String)\n",
        ),
        (
            "client/models/Summary.kt",
            "import models.ShortDetail\ndata class Summary(val id: Int, val name: String, val detail: ShortDetail, val items: List<ShortDetail>, val kind: String)\n",
        ),
        (
            "client/models/ShortDetail.kt",
            "data class ShortDetail(val name: String)\n",
        ),
        (
            "client/converters/ProductConverter.kt",
            "import models.Product\nimport models.Summary\n@Converter\ninterface ProductConverter {\n@Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})\nfun map(product: Product): Summary\nfun copy(product: Product): Product\n}\n",
        ),
        (
            "client/services/CatalogService.kt",
            "import models.Product\nimport models.Detail\nimport models.Summary\n@Service\nclass CatalogService {\n@Needs\nval converter: ProductConverter\nfun read(): Summary {\nval detail = Detail(\"detail\", \"inner\")\nreturn converter.map(converter.copy(Product(7, \"Anvil\", detail, listOf(detail), \"hidden\")))\n}\n}\n",
        ),
    ];
    const CSHARP: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.cs",
            "public record Product(int id, string name, Detail detail, Detail[] items, string secret);\n",
        ),
        (
            "client/models/Detail.cs",
            "public record Detail(string name, string secret);\n",
        ),
        (
            "client/models/Summary.cs",
            "public record Summary(int id, string name, ShortDetail detail, ShortDetail[] items, string kind);\n",
        ),
        (
            "client/models/ShortDetail.cs",
            "public record ShortDetail(string name);\n",
        ),
        (
            "client/converters/ProductConverter.cs",
            "using Models;\n[Converter]\npublic interface ProductConverter {\n[Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})]\nSummary map(Product product);\nProduct copy(Product product);\n}\n",
        ),
        (
            "client/services/CatalogService.cs",
            "using Models;\n[Service]\npublic class CatalogService {\n[Needs]\nProductConverter _converter;\npublic Summary Read() {\nvar detail = new Detail(\"detail\", \"inner\");\nreturn _converter.map(_converter.copy(new Product(7, \"Anvil\", detail, new[] {detail}, \"hidden\")));\n}\n}\n",
        ),
    ];
    const FSHARP: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.fs",
            "type Product = { id: int; name: string; detail: Detail; items: Detail list; secret: string }\n",
        ),
        (
            "client/models/Detail.fs",
            "type Detail = { name: string; secret: string }\n",
        ),
        (
            "client/models/Summary.fs",
            "type Summary = { id: int; name: string; detail: ShortDetail; items: ShortDetail list; kind: string }\n",
        ),
        (
            "client/models/ShortDetail.fs",
            "type ShortDetail = { name: string }\n",
        ),
        (
            "client/converters/ProductConverter.fs",
            "open Models\n[<Converter>]\ntype ProductConverter =\n    [<Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})>]\n    abstract map: product: Product -> Summary\n    abstract copy: product: Product -> Product\n",
        ),
        (
            "client/services/CatalogService.fs",
            "open Models\n[<Service>]\n[<NeedsAll>]\ntype CatalogService(converter: ProductConverter) =\n    member this.Read() : Summary =\n        let detail : Detail = { name = \"detail\"; secret = \"hidden\" }\n        let source : Product = { id = 7; name = \"Anvil\"; detail = detail; items = [detail]; secret = \"hidden\" }\n        converter.map(converter.copy(source))\n",
        ),
    ];
    const GO: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.go",
            "type Product struct {\nID int `json:\"id\"`\nName string `json:\"name\"`\nDetail Detail `json:\"detail\"`\nItems []Detail `json:\"items\"`\nSecret string `json:\"secret\"`\n}\n",
        ),
        (
            "client/models/Detail.go",
            "type Detail struct {\nName string `json:\"name\"`\nSecret string `json:\"secret\"`\n}\n",
        ),
        (
            "client/models/Summary.go",
            "type Summary struct {\nID int `json:\"id\"`\nName string `json:\"name\"`\nDetail ShortDetail `json:\"detail\"`\nItems []ShortDetail `json:\"items\"`\nKind string `json:\"kind\"`\n}\n",
        ),
        (
            "client/models/ShortDetail.go",
            "type ShortDetail struct {\nName string `json:\"name\"`\n}\n",
        ),
        (
            "client/converters/ProductConverter.go",
            "// @Converter\ntype ProductConverter interface {\n// @Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})\nMap(product Product) (Summary, error)\nCopy(product Product) (Product, error)\n}\n",
        ),
        (
            "client/services/CatalogService.go",
            "// @Service\ntype CatalogService struct {\n// @Needs\nconverter *ProductConverter\n}\nfunc (service *CatalogService) Read() (Summary, error) { return service.readMapped() }\nfunc (service *CatalogService) readMapped() (Summary, error) {\ndetail := Detail{Name: \"detail\", Secret: \"hidden\"}\nproduct, failure := service.converter.Copy(Product{ID: 7, Name: \"Anvil\", Detail: detail, Items: []Detail{detail}, Secret: \"hidden\"})\nif failure != nil { return Summary{}, failure }\nreturn service.converter.Map(product)\n}\n",
        ),
    ];
    const RUST: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.rs",
            "use crate::models::Detail;\n#[derive(Clone)]\npub struct Product {\npub id: i64,\npub name: String,\npub detail: Detail,\npub items: Vec<Detail>,\npub secret: String,\n}\n",
        ),
        (
            "client/models/Detail.rs",
            "#[derive(Clone)]\npub struct Detail {\npub name: String,\npub secret: String,\n}\n",
        ),
        (
            "client/models/Summary.rs",
            "use crate::models::ShortDetail;\n#[derive(Clone)]\npub struct Summary {\npub id: i64,\npub name: String,\npub detail: ShortDetail,\npub items: Vec<ShortDetail>,\npub kind: String,\n}\n",
        ),
        (
            "client/models/ShortDetail.rs",
            "#[derive(Clone)]\npub struct ShortDetail {\npub name: String,\n}\n",
        ),
        (
            "client/converters/ProductConverter.rs",
            "use crate::models::*;\n#[Converter]\ntrait ProductConverter {\n#[Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})]\nfn map(&self, product: Product) -> BehaviorResult<Summary>;\nfn copy(&self, product: Product) -> BehaviorResult<Product>;\n}\n",
        ),
        (
            "client/services/CatalogService.rs",
            "use crate::models::{Product, Detail, Summary};\n#[Service]\n#[derive(Default)]\nstruct CatalogService {\n#[Needs]\nconverter: std::sync::Arc<ProductConverter>,\n}\nimpl CatalogService {\npub fn read(&self) -> Summary { self.read_mapped().expect(\"mapping\") }\nfn read_mapped(&self) -> BehaviorResult<Summary> {\nlet detail = Detail{name: \"detail\".into(), secret: \"hidden\".into()};\nlet source = self.converter.copy(Product{id:7, name:\"Anvil\".into(), detail:detail.clone(), items:vec![detail], secret:\"hidden\".into()})?;\nself.converter.map(source)\n}\n}\n",
        ),
    ];
    const JAVA: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.java",
            "import models.Detail;\nrecord Product(int id, String name, Detail detail, java.util.List<Detail> items, String secret) {}\n",
        ),
        (
            "client/models/Detail.java",
            "record Detail(String name, String secret) {}\n",
        ),
        (
            "client/models/Summary.java",
            "import models.ShortDetail;\nrecord Summary(int id, String name, ShortDetail detail, java.util.List<ShortDetail> items, String kind) {}\n",
        ),
        (
            "client/models/ShortDetail.java",
            "record ShortDetail(String name) {}\n",
        ),
        (
            "client/converters/ProductConverter.java",
            "import models.Product;\nimport models.Summary;\n@Converter\ninterface ProductConverter {\n@Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})\nSummary map(Product product);\nProduct copy(Product product);\n}\n",
        ),
        (
            "client/services/CatalogService.java",
            "import models.Product;\nimport models.Detail;\nimport models.Summary;\n@Service\nclass CatalogService {\n@Needs\nProductConverter converter;\npublic Summary read() {\nDetail detail = new Detail(\"detail\", \"inner\");\nreturn converter.map(converter.copy(new Product(7, \"Anvil\", detail, java.util.List.of(detail), \"hidden\")));\n}\n}\n",
        ),
    ];
    const DART: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.dart",
            "import 'Detail.dart';\nclass Product {\nfinal int id;\nfinal String name;\nfinal Detail detail;\nfinal List<Detail> items;\nfinal String secret;\nconst Product(this.id, this.name, this.detail, this.items, this.secret);\n}\n",
        ),
        (
            "client/models/Detail.dart",
            "class Detail {\nfinal String name;\nfinal String secret;\nconst Detail(this.name, this.secret);\n}\n",
        ),
        (
            "client/models/Summary.dart",
            "import 'ShortDetail.dart';\nclass Summary {\nfinal int id;\nfinal String name;\nfinal ShortDetail detail;\nfinal List<ShortDetail> items;\nfinal String kind;\nconst Summary(this.id, this.name, this.detail, this.items, this.kind);\n}\n",
        ),
        (
            "client/models/ShortDetail.dart",
            "class ShortDetail {\nfinal String name;\nconst ShortDetail(this.name);\n}\n",
        ),
        (
            "client/converters/ProductConverter.dart",
            "import 'models/Product.dart';\nimport 'models/Summary.dart';\n@Converter\nabstract interface class ProductConverter {\n@Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})\nSummary map(Product product);\nProduct copy(Product product);\n}\n",
        ),
        (
            "client/services/CatalogService.dart",
            "import \"models/Product.dart\";\nimport \"models/Detail.dart\";\nimport \"models/Summary.dart\";\n@Service\nclass CatalogService {\n@Needs\nfinal ProductConverter converter;\nSummary read() {\nconst detail = Detail(\"detail\", \"inner\");\nreturn converter.map(converter.copy(Product(7, \"Anvil\", detail, [detail], \"hidden\")));\n}\n}\n",
        ),
    ];
    const LUA: [(&'static str, &'static str); 6] = [
        (
            "client/models/Product.lua",
            "---@class Product\n---@field id integer\n---@field name string\n---@field detail Detail\n---@field items Detail[]\n---@field secret string\nProduct = {}\n",
        ),
        (
            "client/models/Detail.lua",
            "---@class Detail\n---@field name string\n---@field secret string\nDetail = {}\n",
        ),
        (
            "client/models/Summary.lua",
            "---@class Summary\n---@field id number\n---@field name string\n---@field detail ShortDetail\n---@field items ShortDetail[]\n---@field kind string\nSummary = {}\n",
        ),
        (
            "client/models/ShortDetail.lua",
            "---@class ShortDetail\n---@field name string\nShortDetail = {}\n",
        ),
        (
            "client/converters/ProductConverter.lua",
            "-- @Converter\nProductConverter = {}\n---@param product Product\n---@return Summary\n-- @Convert({\"fields\":[{\"target\":\"kind\",\"constant\":\"product\"}]})\nfunction ProductConverter:map(product)\nend\n---@param product Product\n---@return Product\nfunction ProductConverter:copy(product)\nend\n",
        ),
        (
            "client/services/CatalogService.lua",
            "-- @Service\nCatalogService = {\n-- @Needs\n---@type ProductConverter\nconverter = nil,\n}\n---@return Summary\nfunction CatalogService:read()\n  local detail = setmetatable({name = \"detail\", secret = \"detail-private\"}, Detail)\n  local product = setmetatable({id = 7, name = \"Anvil\", detail = detail, items = {detail}, secret = \"product-private\"}, Product)\n  return self.converter:map(self.converter:copy(product))\nend\n",
        ),
    ];
    const LANGUAGES: [MappingLanguage; 8] = [
        MappingLanguage {
            extension: "java",
            files: &Self::JAVA,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: super::java_tests::java_web_ready,
        },
        MappingLanguage {
            extension: "kt",
            files: &Self::KOTLIN,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: super::kotlin_tests::kotlin_web_ready,
        },
        MappingLanguage {
            extension: "cs",
            files: &Self::CSHARP,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: Self::dotnet_ready,
        },
        MappingLanguage {
            extension: "fs",
            files: &Self::FSHARP,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: Self::dotnet_ready,
        },
        MappingLanguage {
            extension: "go",
            files: &Self::GO,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: Self::go_ready,
        },
        MappingLanguage {
            extension: "rs",
            files: &Self::RUST,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: super::rust_marker_proof_tests::RustPage::ready,
        },
        MappingLanguage {
            extension: "dart",
            files: &Self::DART,
            provider_check: Self::NO_PROVIDER_CHECK,
            ready: Self::dart_ready,
        },
        MappingLanguage {
            extension: "lua",
            files: &Self::LUA,
            provider_check: Self::LUA_PROVIDER_CHECK,
            ready: Self::lua_ready,
        },
    ];

    fn named(extension: &str) -> &'static MappingLanguage {
        Self::LANGUAGES
            .iter()
            .find(|language| language.extension == extension)
            .unwrap_or_else(|| panic!("no mapping language uses .{extension}"))
    }

    fn extensions() -> Vec<&'static str> {
        Self::LANGUAGES
            .iter()
            .map(|language| language.extension)
            .collect()
    }

    fn write(root: &Path, relative: &str, source: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(path, source).expect("fixture");
    }

    fn write_all(root: &Path, files: &[(&str, &str)]) {
        for (relative, source) in files {
            Self::write(root, relative, source);
        }
    }

    fn dotnet_ready() -> bool {
        let workloads = Command::new("dotnet").args(["workload", "list"]).output();
        let has_workload = workloads
            .is_ok_and(|output| String::from_utf8_lossy(&output.stdout).contains("wasm-tools"));
        RequiredToolchain::checked(
            "the .NET wasm-tools workload and node",
            [has_workload, NodeDriver::available()] == [true, true],
        )
    }

    fn go_ready() -> bool {
        let tools = [
            crate::program_probe::ProgramProbe::answers("go", "version"),
            NodeDriver::available(),
        ];
        RequiredToolchain::checked("go and node", tools == [true, true])
    }

    fn dart_ready() -> bool {
        let tools = [
            crate::program_probe::ProgramProbe::answers("dart", "--version"),
            NodeDriver::available(),
        ];
        RequiredToolchain::checked("dart and node", tools == [true, true])
    }

    fn lua_ready() -> bool {
        let tools = [
            LuaRuntimeBuild::unavailable_reason().is_none(),
            NodeDriver::available(),
        ];
        RequiredToolchain::checked("the Lua runtime build and node", tools == [true, true])
    }

    fn output(root: &Path) -> PathBuf {
        root.join("dist/.tachyon/services")
    }

    fn driver(provider_check: &str) -> String {
        Self::DRIVER.replacen(
            Self::READ_CALL,
            &format!("{provider_check}{}", Self::READ_CALL),
            1,
        )
    }

    fn execute(root: &Path, provider_check: &str) -> serde_json::Value {
        let output = Self::output(root);
        std::fs::write(output.join("package.json"), "{\"type\":\"module\"}").expect("package");
        std::fs::write(output.join("drive.mjs"), Self::driver(provider_check)).expect("driver");
        let result =
            NodeDriver::output(NodeDriver::command().arg("drive.mjs").current_dir(&output))
                .expect("node driver");
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice(&result.stdout).expect("JSON")
    }

    async fn check(language: &MappingLanguage) {
        let root = tempfile::tempdir().expect("project");
        Self::write_all(root.path(), language.files);
        Self::write_all(root.path(), &Self::PAGE);
        let options = BuildOptions {
            output_directory: root.path().join("dist"),
            incremental: false,
            ..BuildOptions::default()
        };
        WebCompiler::build_async(root.path(), &options)
            .await
            .unwrap_or_else(|failure| panic!("{}: {failure}", language.extension));
        let actual = Self::execute(root.path(), language.provider_check);
        assert_eq!(
            actual,
            serde_json::json!({"id":7,"name":"Anvil","kind":"product","detail":{"name":"detail"},"items":[{"name":"detail"}]}),
            "{}",
            language.extension
        );
    }
}

async fn implicit_mapping_compiles_and_executes_in(extension: &str) {
    let language = ConverterMapping::named(extension);
    if !(language.ready)() {
        return;
    }
    ConverterMapping::check(language).await;
}

one_test_per_case!(
    tac_implicit_mapping_compiles_and_executes,
    async implicit_mapping_compiles_and_executes_in,
    all ConverterMapping::extensions(),
    [
        java => "java",
        kotlin => "kt",
        csharp => "cs",
        fsharp => "fs",
        go => "go",
        rust => "rs",
        dart => "dart",
        lua => "lua",
    ]
);
