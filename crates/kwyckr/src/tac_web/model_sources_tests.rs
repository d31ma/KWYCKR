#![allow(clippy::expect_used)]

use super::{BuildJobs, WebLanguage, build_all};
use std::path::{Path, PathBuf};
use std::process::Command;
use yckr_core::node_driver::NodeDriver;

struct Sources;

impl Sources {
    const RUST_MODEL: &str = "#[derive(Clone, Debug)]\npub struct Guide {\n    pub title: String,\n    pub pages: i64,\n}\n";
    const RUST_SERVICE: &str = "use crate::models::Guide;\n\n#[Service()]\n#[derive(Default)]\nstruct GuideService {\n    pages: i64,\n}\n\nimpl GuideService {\n    pub fn read(&mut self) -> String {\n        let guide = Guide { title: String::from(\"Guide\"), pages: 3 };\n        self.pages = guide.pages;\n        format!(\"{} {}\", guide.title, guide.pages)\n    }\n}\n";
    const CSHARP_MODEL: &str = "public record Guide(string Title, int Pages);\n";
    const CSHARP_SHELF_MODEL: &str = "using System.Collections.Generic;\n\npublic class Shelf\n{\n    public List<Guide> Guides { get; init; } = new();\n}\n";
    const CSHARP_SERVICE: &str = "using Models;\n\n[Service()]\npublic class GuideService\n{\n    public int Pages = 0;\n\n    public string Read()\n    {\n        var shelf = new Shelf { Guides = { new Guide(\"Guide\", 3) } };\n        Pages = shelf.Guides[0].Pages;\n        return shelf.Guides[0].Title + \" \" + Pages;\n    }\n}\n";
    const GO_MODEL: &str = "type Guide struct {\n\tTitle string\n\tPages int\n}\n";
    const GO_SERVICE: &str = "package main\n\nimport \"strconv\"\n\n// @Service()\ntype GuideService struct {\n\tPages int\n}\n\nfunc (service *GuideService) Read() string {\n\tguide := Guide{Title: \"Guide\", Pages: 3}\n\tservice.Pages = guide.Pages\n\treturn guide.Title + \" \" + strconv.Itoa(guide.Pages)\n}\n";
    const RUBY_MODEL: &str = "# @!attribute [r] title\n#   @return [String]\n# @!attribute [r] pages\n#   @return [Integer]\nGuide = Data.define(:title, :pages)\n";
    const RUBY_SERVICE: &str = "#[Service]\nclass GuideService\n  attr_reader :pages\n\n  def read\n    guide = Guide.new(title: \"Guide\", pages: 3)\n    @pages = guide.pages\n    \"#{guide.title} #{guide.pages}\"\n  end\nend\n";
    const LUA_MODEL: &str =
        "---@class Guide\n---@field title string\n---@field pages integer\nGuide = {}\n";
    const PYTHON_MODEL: &str = "from dataclasses import dataclass\n\n@dataclass\nclass Guide:\n    title: str\n    pages: int\n";
    const PYTHON_SERVICE: &str = "from models import Guide\n\n@service\nclass GuideService:\n    pages: int = 0\n\n    def read(self) -> str:\n        guide = Guide(title='Guide', pages=3)\n        self.pages = guide.pages\n        return guide.title + ' ' + str(guide.pages)\n";
    const LUA_SERVICE: &str = "-- @Service\n---@class GuideService\nGuideService = {\n  ---@type integer\n  pages = 0,\n}\n\n---@return string\nfunction GuideService:read()\n  local guide = setmetatable({ title = \"Guide\", pages = 3 }, Guide)\n  self.pages = guide.pages\n  return guide.title .. \" \" .. guide.pages\nend\n";
    const CPP_MODEL: &str = "struct Guide {\n    std::string title;\n    int pages = 0;\n};\n";
    const CPP_SERVICE: &str = "class [[Service]] GuideService {\npublic:\n    int pages = 0;\n\n    std::string read() {\n        Guide guide{\"Guide\", 3};\n        pages = guide.pages;\n        return guide.title + \" \" + std::to_string(guide.pages);\n    }\n};\n";
    const KOTLIN_MODEL: &str = "data class Guide(val title: String, val pages: Int)\n";
    const KOTLIN_SERVICE: &str = "import models.Guide\n\n@Service\nclass GuideService {\n    var pages: Int = 0\n\n    fun read(): String {\n        val guide = Guide(\"Guide\", 3)\n        pages = guide.pages\n        return guide.title + \" \" + guide.pages\n    }\n}\n";
    const SWIFT_MODEL: &str = "struct Guide {\n    let title: String\n    let pages: Int\n}\n";
    const JAVA_MODEL: &str = "record Guide(String title, int pages) {}\n";
    const JAVA_SERVICE: &str = "import models.Guide;\n\n@Service\nclass GuideService {\n    int pages = 0;\n\n    String read() {\n        Guide guide = new Guide(\"Guide\", 3);\n        pages = guide.pages();\n        return guide.title() + \" \" + guide.pages();\n    }\n}\n";
    const SWIFT_SERVICE: &str = "@Service\nfinal class GuideService {\n    var pages: Int = 0\n\n    func read() -> String {\n        let guide = Guide(title: \"Guide\", pages: 3)\n        pages = guide.pages\n        return guide.title + \" \" + String(guide.pages)\n    }\n}\n";
    const FILE_FETCH: &str = "import { readFile } from 'node:fs/promises'\n\
         globalThis.fetch = async (url) => new Response(await readFile(url))\n";
    const DART_MODEL: &str = "class Guide {\n  final String title;\n  final int pages;\n\n  const Guide(this.title, this.pages);\n}\n";
    const DART_GUIDE_SERVICE: &str = "import 'models/Guide.dart';\n\n@Service()\nclass GuideService {\n  Guide guide() => const Guide('Guide', 3);\n}\n";
    const DART_SHELF_SERVICE: &str = "import 'models/Guide.dart';\n\n@Service()\nclass ShelfService {\n  late GuideService guide;\n  int pages = 0;\n\n  String read() {\n    final Guide shared = guide.guide();\n    pages = shared.pages;\n    return '${shared.title} ${shared.pages}';\n  }\n}\n";
    const WEB_DRIVER: &str = "import GuideService from './GuideService.js'\n\
         const service = new GuideService({})\n\
         const read = service.read()\n\
         console.log(JSON.stringify({ read, pages: service.pages }))\n\
         process.exit(0)\n";
    const DART_DRIVER: &str = "const { default: GuideService } = await import('./GuideService.js')\n\
         const { default: ShelfService } = await import('./ShelfService.js')\n\
         const shelf = new ShelfService({})\n\
         shelf.guide = new GuideService({})\n\
         const read = shelf.read()\n\
         console.log(JSON.stringify({ read, pages: shelf.pages }))\n";
}

struct ModelToolchains;

impl ModelToolchains {
    const NODE: &'static str = "node";
    const NODE_VERSION: &'static str = "--version";

    fn available(program: &str, flag: &str) -> bool {
        crate::program_probe::ProgramProbe::answers(program, flag)
    }

    fn node() -> bool {
        Self::available(Self::NODE, Self::NODE_VERSION)
    }

    fn skipped(ready: bool, reason: &str) -> bool {
        if !ready {
            eprintln!("skipping: {reason}");
        }
        !ready
    }

    fn required_in_ci(ready: bool, reason: &str) -> bool {
        assert!(
            ready || std::env::var_os("CI").is_none(),
            "CI must provide {reason}"
        );
        Self::skipped(ready, reason)
    }

    fn web_assembly_target_installed() -> bool {
        let Ok(output) = Command::new("rustc")
            .args(["--print", "target-libdir", "--target"])
            .arg(crate::native::RustCompanion::WEB_TARGET)
            .output()
        else {
            return false;
        };
        let directory = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        output.status.success() && Path::new(&directory).is_dir()
    }

    fn dotnet_web_workload_installed() -> bool {
        let Ok(output) = Command::new("dotnet").args(["workload", "list"]).output() else {
            return false;
        };
        String::from_utf8_lossy(&output.stdout).contains("wasm-tools")
    }

    fn rust_missing() -> bool {
        let ready = Self::web_assembly_target_installed() && Self::node();
        Self::skipped(ready, "the wasm32 Rust target or node is unavailable")
    }

    fn csharp_missing() -> bool {
        let ready = Self::dotnet_web_workload_installed() && Self::node();
        Self::skipped(ready, "the .NET wasm-tools workload or node is unavailable")
    }

    fn go_missing() -> bool {
        let ready = Self::available("go", "version") && Self::node();
        Self::required_in_ci(ready, "go and node")
    }

    fn ruby_missing() -> bool {
        let reason = crate::tac_ruby::RubyRuntimeBuild::unavailable_reason();
        Self::required_in_ci(Self::node(), Self::NODE)
            || Self::skipped(reason.is_none(), &reason.unwrap_or_default())
    }

    fn lua_missing() -> bool {
        let reason = crate::tac_lua::LuaRuntimeBuild::unavailable_reason();
        Self::required_in_ci(Self::node(), Self::NODE)
            || Self::skipped(reason.is_none(), &reason.unwrap_or_default())
    }

    fn cpp_missing() -> bool {
        let ready = Self::available("em++", "--version") && Self::node();
        Self::skipped(ready, "em++ (Emscripten) or node is unavailable")
    }

    fn kotlin_missing() -> bool {
        Self::skipped(
            super::kotlin_tests::kotlin_web_ready(),
            "kotlinc-js, the Kotlin/Wasm standard library or node is unavailable",
        )
    }

    fn swift_missing() -> bool {
        Self::skipped(
            super::swift_ready::swift_web_ready(),
            "the Swift SDK for WebAssembly or node is unavailable",
        )
    }

    fn java_missing() -> bool {
        let ready = crate::web_services::JavaWebServices::teavm_installed()
            && Self::available("javac", "-version")
            && Self::node();
        Self::skipped(ready, "TeaVM, javac or node is unavailable")
    }

    fn dart_missing() -> bool {
        let ready = Self::available("dart", "--version") && Self::node();
        Self::skipped(ready, "dart or node is unavailable")
    }
}

struct ModelProject;

impl ModelProject {
    const GUIDE_READ: &'static str = "Guide 3";
    const GUIDE_PAGES: i64 = 3;

    fn expected() -> serde_json::Value {
        serde_json::json!({"read": Self::GUIDE_READ, "pages": Self::GUIDE_PAGES})
    }

    fn write(root: &Path, relative: &str, source: &str) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(&path, source).expect("source");
        path
    }

    fn publish(root: &Path, published: Vec<(String, Vec<u8>)>) {
        for (name, bytes) in published {
            assert!(!name.contains("models"), "{name}");
            let path = root.join("dist").join(name);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
            std::fs::write(path, bytes).expect("publish");
        }
        let package = root.join("dist/package.json");
        std::fs::write(package, "{\"type\":\"module\"}").expect("package");
    }

    fn run_driver(root: &Path, driver: &str) -> serde_json::Value {
        let dist = root.join("dist");
        std::fs::write(dist.join("drive.js"), driver).expect("driver");
        let output = NodeDriver::output(NodeDriver::command().arg("drive.js").current_dir(&dist))
            .expect("node");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_str(stdout.trim()).expect("report")
    }

    fn sources(language: WebLanguage) -> (&'static str, &'static str) {
        match language {
            WebLanguage::Rust => (Sources::RUST_MODEL, Sources::RUST_SERVICE),
            WebLanguage::CSharp => (Sources::CSHARP_MODEL, Sources::CSHARP_SERVICE),
            WebLanguage::Go => (Sources::GO_MODEL, Sources::GO_SERVICE),
            WebLanguage::Ruby => (Sources::RUBY_MODEL, Sources::RUBY_SERVICE),
            WebLanguage::Kotlin => (Sources::KOTLIN_MODEL, Sources::KOTLIN_SERVICE),
            WebLanguage::Swift => (Sources::SWIFT_MODEL, Sources::SWIFT_SERVICE),
            WebLanguage::Java => (Sources::JAVA_MODEL, Sources::JAVA_SERVICE),
            WebLanguage::Lua => (Sources::LUA_MODEL, Sources::LUA_SERVICE),
            WebLanguage::Python => (Sources::PYTHON_MODEL, Sources::PYTHON_SERVICE),
            WebLanguage::Cpp => (Sources::CPP_MODEL, Sources::CPP_SERVICE),
        }
    }

    fn write_shelf_model(root: &Path, language: WebLanguage) {
        if matches!(language, WebLanguage::CSharp) {
            Self::write(root, "client/models/Shelf.cs", Sources::CSHARP_SHELF_MODEL);
        }
    }

    async fn build_web_service(root: &Path, language: WebLanguage, extension: &str) {
        let (model, service) = Self::sources(language);
        Self::write(root, &format!("client/models/Guide.{extension}"), model);
        Self::write_shelf_model(root, language);
        let source = Self::write(
            root,
            &format!("client/services/GuideService.{extension}"),
            service,
        );
        let services = [(
            String::from("guide"),
            String::from("GuideService"),
            language,
            source,
        )];
        let jobs = BuildJobs::new(1);
        let published = build_all(root, &services, &jobs, crate::BuildProfile::Release)
            .await
            .expect("the web service builds with its models");
        Self::publish(root, published.files);
    }

    async fn report(language: WebLanguage, extension: &str, driver: &str) -> serde_json::Value {
        let root = tempfile::tempdir().expect("project");
        Self::build_web_service(root.path(), language, extension).await;
        Self::run_driver(root.path(), driver)
    }

    fn fetching_driver() -> String {
        let driver = Sources::WEB_DRIVER.replace(
            "import GuideService from './GuideService.js'\n",
            "const { default: GuideService } = await import('./GuideService.js')\n",
        );
        format!("{}{driver}", Sources::FILE_FETCH)
    }

    async fn dart_report() -> serde_json::Value {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), "client/models/Guide.dart", Sources::DART_MODEL);
        let guide = Self::write(
            root.path(),
            "client/services/GuideService.dart",
            Sources::DART_GUIDE_SERVICE,
        );
        let shelf = Self::write(
            root.path(),
            "client/services/ShelfService.dart",
            Sources::DART_SHELF_SERVICE,
        );
        let services = [
            ("GuideService", guide.as_path()),
            ("ShelfService", shelf.as_path()),
        ];
        let instances = ["guide", "shelf"].map(String::from).into_iter().collect();
        let published = crate::tac_dart::build_all(
            root.path(),
            &services,
            &instances,
            crate::BuildProfile::Release,
        )
        .await
        .expect("the Dart services build with their models");
        Self::publish(root.path(), published);
        let driver = format!("{}{}", Sources::FILE_FETCH, Sources::DART_DRIVER);
        Self::run_driver(root.path(), &driver)
    }
}

#[tokio::test]
async fn a_rust_web_assembly_service_uses_a_model() {
    if ModelToolchains::rust_missing() {
        return;
    }
    let report = ModelProject::report(WebLanguage::Rust, "rs", Sources::WEB_DRIVER).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_csharp_web_assembly_service_uses_a_model() {
    if ModelToolchains::csharp_missing() {
        return;
    }
    let report = ModelProject::report(WebLanguage::CSharp, "cs", Sources::WEB_DRIVER).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_go_web_assembly_service_uses_a_model() {
    if ModelToolchains::go_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Go, "go", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_ruby_web_service_uses_a_model() {
    if ModelToolchains::ruby_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Ruby, "rb", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_lua_web_service_uses_a_model() {
    if ModelToolchains::lua_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Lua, "lua", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_cpp_web_assembly_service_uses_a_model() {
    if ModelToolchains::cpp_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Cpp, "hpp", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_kotlin_web_assembly_service_uses_a_model() {
    if ModelToolchains::kotlin_missing() {
        return;
    }
    let report = ModelProject::report(WebLanguage::Kotlin, "kt", Sources::WEB_DRIVER).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_swift_web_assembly_service_uses_a_model() {
    if ModelToolchains::swift_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Swift, "swift", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn a_java_web_assembly_service_uses_a_model() {
    if ModelToolchains::java_missing() {
        return;
    }
    let driver = ModelProject::fetching_driver();
    let report = ModelProject::report(WebLanguage::Java, "java", &driver).await;
    assert_eq!(report, ModelProject::expected());
}

#[tokio::test]
async fn dart_browser_services_share_a_model() {
    if ModelToolchains::dart_missing() {
        return;
    }
    let report = ModelProject::dart_report().await;
    assert_eq!(report, ModelProject::expected());
}
