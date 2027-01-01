#![allow(clippy::expect_used)]

use super::ClientToolchains;
use super::known_toolchains::KnownToolchains;
use crate::tac_lua::LuaRuntimeBuild;
use crate::tac_ruby::RubyRuntimeBuild;
use crate::wasm_optimizer::WasmOptimizer;
use std::collections::BTreeSet;
use std::path::Path;
use tempfile::TempDir;
use yckr_source::go_version::GoVersion;
use yckr_source::toolchain::Toolchain;
use yckr_source::toolchain_state::ToolchainState;

struct DoctorProject;

impl DoctorProject {
    const PAGE: (&'static str, &'static str) = ("client/pages/view.html", "<main>x</main>");
    const ANDROID: (&'static str, &'static str) =
        ("package.json", "{\"scripts\": {\"bundle:android\": \"\"}}");
    const RUST_SERVICE: (&'static str, &'static str) = (
        "client/services/CatalogService.rs",
        "#[Service]\npub struct CatalogService {}\n",
    );
    const KOTLIN_SERVICE: (&'static str, &'static str) = (
        "client/services/CatalogService.kt",
        "@Service\nclass CatalogService\n",
    );
    const ALL_PLATFORMS: &'static str = "macos, windows, linux, ios, android";
    const RUSTC: &'static str = "rustc";
    const ANDROID_NDK: &'static str = "Android NDK";
    const ANDROID_RUST: &'static str = "android Rust services";
    const LUA_REQUIREMENT: &'static str = "Lua services on the web";
    const RUBY_REQUIREMENT: &'static str = "Ruby services on the web";
    const GO_REQUIREMENT: &'static str = "Go services on the web";
    const JAVA_REQUIREMENT: &'static str = "Java services on the web";
    const KOTLIN_WEB_REQUIREMENT: &'static str = "Kotlin services on the web";
    const KOTLIN_WEB_COMMAND: &'static str = "kotlinc-js + toolchains.kotlinWasmStdlib";
    const KOTLIN_WEB_REQUIRED: &'static str = "KWYCKR_TEST_KOTLIN_WEB_REQUIRE_TOOLCHAINS";
    const SWIFT_SDK: &'static str = "toolchains.swiftWasmSdk";
    const EMSCRIPTEN: &'static str = "emcc";
    const BUILT_LUA_RUNTIME: &'static str = "lua-runtime.wasm";
    const BUILT_RUBY_RUNTIME: &'static str = "ruby-runtime.wasm";
    const RELEASE_GROUPS: usize = 6;
    const RELEASES_SUFFIX: &'static str = " releases";
    const LUA_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.lua",
        "-- @Service\n---@class BasketService\nBasketService = {\n  ---@type integer\n  count = 0,\n}\n",
    );
    const RUBY_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.rb",
        "#[Service]\nclass BasketService\n  attr_reader :count\nend\n",
    );
    const GO_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.go",
        "// @Service\ntype BasketService struct{ Count int }\n",
    );
    const CSHARP_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.cs",
        "[Service]\npublic class BasketService\n{\n    public int Count = 0;\n}\n",
    );
    const FSHARP_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.fs",
        "[<Service>]\ntype BasketService() =\n    member val Count = 0 with get, set\n",
    );
    const JAVA_SERVICE: (&'static str, &'static str) = (
        "client/services/BasketService.java",
        "@Service\nclass BasketService {\n    int count = 0;\n}\n",
    );
    const SWIFT_SERVICE: (&'static str, &'static str) = (
        "client/services/TallyService.swift",
        "@Service\nfinal class TallyService {\n    var count: Int = 0\n}\n",
    );
    const KOTLIN_WEB_SERVICE: (&'static str, &'static str) = (
        "client/services/TallyService.kt",
        "@Service\nclass TallyService {\n    var total: Long = 0\n}\n",
    );
    const DESKTOP_TARGETS: (&'static str, &'static str) = (
        "package.json",
        "{\"scripts\": {\n    \"bundle:windows\": \"yckr --kw bundle --target windows\",\n    \"bundle:linux\": \"yckr --kw bundle --target linux\"\n}}",
    );
    const RELEASE_TARGETS: (&'static str, &'static str) = (
        "package.json",
        "{\"scripts\": {\"bundle:windows\": \"\", \"bundle:linux\": \"\", \"bundle:android\": \"\"}}",
    );
    const APPLE_AND_ANDROID_TARGETS: (&'static str, &'static str) = (
        "package.json",
        "{\"scripts\": {\"bundle:macos\": \"\", \"bundle:ios\": \"\", \"bundle:android\": \"\"}}",
    );
    const GO_ROW: usize = 0;
    const TINYGO_ROW: usize = 1;
    const GO_OPTIMIZER_ROW: usize = 2;
    const JAVA_COMPILER_ROW: usize = 0;
    const TEAVM_ROW: usize = 1;
    const CSHARP_WORKLOAD_ROW: usize = 1;
    const FSHARP_WORKLOAD_ROW: usize = 0;

    fn project(files: &[(&str, &str)]) -> TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, contents) in files {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
            std::fs::write(path, contents).expect("source");
        }
        root
    }

    fn rows_for(files: &[(&str, &str)], release: bool) -> Vec<Toolchain> {
        let project = Self::project(files);
        let root = std::fs::canonicalize(project.path()).expect("project folder");
        let client = ClientToolchains::discover(&root).expect("client toolchains");
        let mut toolchains = client.services(&root).expect("service toolchains");
        toolchains.extend(client.targets(&root, release));
        toolchains
    }

    fn rows(files: &[(&str, &str)]) -> Vec<Toolchain> {
        Self::rows_for(files, false)
    }

    fn row(files: &[(&str, &str)], index: usize) -> Toolchain {
        Self::rows(files).swap_remove(index)
    }

    fn row_named(files: &[(&str, &str)], command: &str) -> Toolchain {
        Self::rows(files)
            .into_iter()
            .find(|entry| entry.command == command)
            .expect("the toolchain is reported")
    }

    fn row_for_requirement(files: &[(&str, &str)], requirement: &str) -> Toolchain {
        Self::rows(files)
            .into_iter()
            .find(|entry| entry.requirement == requirement)
            .expect("the requirement is reported")
    }

    fn commands(rows: &[Toolchain]) -> Vec<&str> {
        rows.iter().map(|entry| entry.command.as_str()).collect()
    }

    fn requirements(rows: &[Toolchain]) -> Vec<(&str, &str)> {
        rows.iter()
            .map(|entry| (entry.requirement.as_str(), entry.command.as_str()))
            .collect()
    }

    fn requirement_names(rows: &[Toolchain]) -> BTreeSet<&str> {
        rows.iter()
            .map(|entry| entry.requirement.as_str())
            .collect()
    }

    fn required_flags(rows: &[Toolchain]) -> BTreeSet<bool> {
        rows.iter().map(|entry| entry.required).collect()
    }

    fn command_required(rows: &[Toolchain]) -> Vec<(&str, bool)> {
        rows.iter()
            .map(|entry| (entry.command.as_str(), entry.required))
            .collect()
    }

    fn rows_without_install(rows: &[Toolchain]) -> Vec<&Toolchain> {
        rows.iter()
            .filter(|entry| entry.install.is_empty())
            .collect()
    }

    fn blocking(rows: &[Toolchain]) -> Vec<&Toolchain> {
        rows.iter()
            .filter(|entry| entry.blocks_the_project())
            .collect()
    }

    fn required_not_ready(rows: &[Toolchain]) -> Vec<&Toolchain> {
        rows.iter()
            .filter(|entry| entry.required && !entry.is_ready())
            .collect()
    }

    fn release_rows(rows: &[Toolchain]) -> usize {
        rows.iter()
            .filter(|entry| entry.requirement.ends_with(Self::RELEASES_SUFFIX))
            .count()
    }

    fn built_here(requirement: &str) -> bool {
        [
            requirement.starts_with("windows") && cfg!(windows),
            requirement.starts_with("linux") && cfg!(target_os = "linux"),
            requirement.starts_with("android"),
        ]
        .contains(&true)
    }

    fn wrongly_required(rows: &[Toolchain]) -> Vec<&Toolchain> {
        rows.iter()
            .filter(|entry| entry.required != Self::built_here(&entry.requirement))
            .collect()
    }

    fn ndk_rows(files: &[(&str, &str)], release: bool) -> Vec<(String, bool)> {
        Self::rows_for(files, release)
            .into_iter()
            .filter(|entry| entry.command == Self::ANDROID_NDK)
            .map(|entry| (entry.requirement, entry.required))
            .collect()
    }

    fn state_is_described(state: &ToolchainState) -> bool {
        match state {
            ToolchainState::Ready(version) => !version.is_empty(),
            ToolchainState::Incomplete(reason) => !reason.is_empty(),
            ToolchainState::Missing => true,
        }
    }

    fn ready_version_is_supported(state: &ToolchainState) -> bool {
        let ToolchainState::Ready(version) = state else {
            return true;
        };
        GoVersion::supported(version)
    }

    fn ready_version_contains(state: &ToolchainState, text: &str) -> bool {
        matches!(state, ToolchainState::Ready(version) if version.contains(text))
    }

    fn package_checks_away_from_windows() -> Vec<(&'static str, &'static str)> {
        let checks = vec![
            ("windows package checks", "makemsix"),
            ("windows package checks", "osslsigncode"),
        ];
        checks.into_iter().filter(|_| !cfg!(windows)).collect()
    }

    fn desktop_rows() -> Vec<(&'static str, &'static str)> {
        let mut rows = vec![
            ("windows apps", "cl"),
            ("windows apps", "rc.exe"),
            ("windows apps", "WebView2 SDK"),
            ("linux apps", "cc"),
            ("linux apps", "pkg-config gtk4"),
            ("linux apps", "pkg-config webkitgtk-6.0"),
            ("windows releases", "makeappx.exe"),
            ("windows releases", "signtool.exe"),
            ("linux releases", "dpkg-deb"),
            ("linux releases", "mksquashfs"),
        ];
        rows.extend(Self::package_checks_away_from_windows());
        rows
    }

    fn skipped(ready: bool, reason: &str) -> bool {
        if !ready {
            eprintln!("skipping: {reason}");
        }
        !ready
    }

    fn dotnet_web_workload_missing() -> bool {
        let ready = KnownToolchains::dotnet_web().state != ToolchainState::Missing;
        assert!(
            ready || std::env::var_os("CI").is_none(),
            "CI must provide the .NET wasm-tools workload"
        );
        Self::skipped(ready, "the .NET wasm-tools workload is unavailable")
    }

    fn expected_dotnet_workload() -> Toolchain {
        Toolchain {
            requirement: String::from("C# services on the web"),
            command: String::from("dotnet workload wasm-tools"),
            state: ToolchainState::Ready(String::from("wasm-tools")),
            install: String::from("dotnet workload install wasm-tools"),
            required: true,
        }
    }

    fn swift_web_missing() -> bool {
        let ready = crate::tac_web::swift_ready::swift_web_ready() && WasmOptimizer::is_installed();
        Self::skipped(
            ready,
            "the Swift SDK for WebAssembly, swiftc, node or wasm-opt is unavailable",
        )
    }

    fn kotlin_web_library_missing() -> bool {
        let no_optimizer =
            || (!WasmOptimizer::is_installed()).then(|| String::from("wasm-opt is missing"));
        let problem =
            crate::kotlin_web_tools::KotlinWebTools::installed_problem().or_else(no_optimizer);
        assert!(
            problem.is_none() || std::env::var_os(Self::KOTLIN_WEB_REQUIRED).is_none(),
            "{} is set, so this test must run, but {problem:?}",
            Self::KOTLIN_WEB_REQUIRED
        );
        Self::skipped(problem.is_none(), &problem.unwrap_or_default())
    }

    fn lua_runtime_built() -> bool {
        LuaRuntimeBuild::cached_path().is_ok_and(|cached| cached.is_file())
    }

    fn ruby_runtime_built() -> bool {
        RubyRuntimeBuild::cached_path().is_ok_and(|cached| cached.is_file())
    }

    fn rows_through_dot_dot(root: &Path) -> Vec<Toolchain> {
        let named = root.join("client").join("..");
        let folder = std::fs::canonicalize(named).expect("project folder");
        let client = ClientToolchains::discover(&folder).expect("client toolchains");
        client.services(&folder).expect("service toolchains")
    }
}

#[test]
fn a_page_only_project_needs_no_client_toolchain() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE]);
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn a_native_service_names_every_platform_in_its_requirement() {
    let entry = DoctorProject::row_named(&[DoctorProject::RUST_SERVICE], DoctorProject::RUSTC);
    assert!(
        entry.requirement.contains(DoctorProject::ALL_PLATFORMS),
        "{entry:?}"
    );
}

#[test]
fn a_native_service_says_its_toolchain_is_for_services() {
    let entry = DoctorProject::row_named(&[DoctorProject::RUST_SERVICE], DoctorProject::RUSTC);
    assert!(entry.requirement.contains("services"), "{entry:?}");
}

#[test]
fn a_native_service_points_at_rustup_to_install_rust() {
    let entry = DoctorProject::row_named(&[DoctorProject::RUST_SERVICE], DoctorProject::RUSTC);
    assert!(entry.install.contains("rustup.rs"), "{entry:?}");
}

#[test]
fn a_native_service_describes_the_state_of_its_toolchain() {
    let entry = DoctorProject::row_named(&[DoctorProject::RUST_SERVICE], DoctorProject::RUSTC);
    assert!(DoctorProject::state_is_described(&entry.state), "{entry:?}");
}

#[test]
fn browser_services_report_the_compiler_their_language_needs() {
    let rows = DoctorProject::rows(&[
        (
            "client/services/BasketService.ts",
            "@Service\nexport default class BasketService {}\n",
        ),
        (
            "client/services/ClockService.js",
            "@Service\nexport default class ClockService {}\n",
        ),
        (
            "client/services/TallyService.dart",
            "@Service\nclass TallyService {}\n",
        ),
    ]);
    assert_eq!(
        DoctorProject::requirements(&rows),
        [
            ("TypeScript services", "tsc"),
            ("Dart browser services", "dart")
        ],
        "{rows:?}"
    );
}

#[test]
fn a_swift_web_service_reports_the_swift_wasm_sdk_and_wasm_opt() {
    let rows = DoctorProject::rows(&[DoctorProject::SWIFT_SERVICE]);
    assert_eq!(
        DoctorProject::requirements(&rows),
        [
            ("Swift services for macos, ios", "swiftc"),
            ("smaller release WebAssembly", "wasm-opt"),
            (
                "Swift services on the web",
                "swiftc + toolchains.swiftWasmSdk"
            ),
        ],
        "{rows:?}"
    );
}

#[test]
fn a_swift_web_service_needs_the_swift_wasm_sdk() {
    let web = DoctorProject::rows(&[DoctorProject::SWIFT_SERVICE])
        .pop()
        .expect("Swift on the web");
    assert!(web.required, "{web:?}");
}

#[test]
fn a_swift_web_service_says_how_to_point_at_the_swift_wasm_sdk() {
    let web = DoctorProject::rows(&[DoctorProject::SWIFT_SERVICE])
        .pop()
        .expect("Swift on the web");
    assert!(web.install.contains(DoctorProject::SWIFT_SDK), "{web:?}");
}

#[test]
fn a_swift_web_service_is_ready_when_the_sdk_and_wasm_opt_are_installed() {
    if DoctorProject::swift_web_missing() {
        return;
    }
    let web = DoctorProject::rows(&[DoctorProject::SWIFT_SERVICE])
        .pop()
        .expect("Swift on the web");
    assert!(
        DoctorProject::ready_version_contains(&web.state, "Swift version"),
        "{web:?}"
    );
}

#[test]
fn a_kotlin_web_service_reports_kotlinc_js_and_the_wasm_stdlib() {
    let entry = DoctorProject::row_for_requirement(
        &[DoctorProject::KOTLIN_WEB_SERVICE],
        DoctorProject::KOTLIN_WEB_REQUIREMENT,
    );
    assert_eq!(entry.command, DoctorProject::KOTLIN_WEB_COMMAND);
}

#[test]
fn a_kotlin_web_service_needs_kotlinc_js_and_the_wasm_stdlib() {
    let entry = DoctorProject::row_for_requirement(
        &[DoctorProject::KOTLIN_WEB_SERVICE],
        DoctorProject::KOTLIN_WEB_REQUIREMENT,
    );
    assert!(entry.required, "{entry:?}");
}

#[test]
fn a_kotlin_web_service_names_the_wasm_stdlib_version_to_install() {
    let entry = DoctorProject::row_for_requirement(
        &[DoctorProject::KOTLIN_WEB_SERVICE],
        DoctorProject::KOTLIN_WEB_REQUIREMENT,
    );
    assert!(
        entry.install.contains("kotlin-stdlib-wasm-js 2.1.10"),
        "{entry:?}"
    );
}

#[test]
fn a_kotlin_web_service_is_ready_when_the_wasm_stdlib_is_installed() {
    if DoctorProject::kotlin_web_library_missing() {
        return;
    }
    let entry = DoctorProject::row_for_requirement(
        &[DoctorProject::KOTLIN_WEB_SERVICE],
        DoctorProject::KOTLIN_WEB_REQUIREMENT,
    );
    assert!(
        DoctorProject::ready_version_contains(&entry.state, "kotlinc-js"),
        "{entry:?}"
    );
}

#[test]
fn a_retired_companion_beside_a_view_reports_nothing() {
    let rows = DoctorProject::rows(&[
        ("client/pages/view.html", "<div>x</div>"),
        ("client/pages/view.rs", "fn main() {}"),
    ]);
    assert!(rows.is_empty(), "{rows:?}");
}

#[test]
fn a_lua_web_service_without_its_built_runtime_reports_emscripten_first() {
    if DoctorProject::lua_runtime_built() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::LUA_SERVICE]);
    assert!(
        rows[0].command.starts_with(DoctorProject::EMSCRIPTEN),
        "{rows:?}"
    );
}

#[test]
fn a_lua_web_service_with_its_built_runtime_reports_the_runtime_first() {
    if !DoctorProject::lua_runtime_built() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::LUA_SERVICE]);
    assert!(
        rows[0]
            .command
            .starts_with(DoctorProject::BUILT_LUA_RUNTIME),
        "{rows:?}"
    );
}

#[test]
fn a_lua_web_service_reports_lua_to_test_it() {
    let rows = DoctorProject::rows(&[DoctorProject::LUA_SERVICE]);
    assert!(DoctorProject::commands(&rows).contains(&"lua"), "{rows:?}");
}

#[test]
fn every_lua_web_service_row_names_lua_services_on_the_web() {
    let rows = DoctorProject::rows(&[DoctorProject::LUA_SERVICE]);
    assert_eq!(
        DoctorProject::requirement_names(&rows),
        BTreeSet::from([DoctorProject::LUA_REQUIREMENT]),
        "{rows:?}"
    );
}

#[test]
fn every_lua_web_service_row_is_required() {
    let rows = DoctorProject::rows(&[DoctorProject::LUA_SERVICE]);
    assert_eq!(
        DoctorProject::required_flags(&rows),
        BTreeSet::from([true]),
        "{rows:?}"
    );
}

#[test]
fn a_ruby_web_service_with_its_built_runtime_reports_only_the_runtime() {
    if !DoctorProject::ruby_runtime_built() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::RUBY_SERVICE]);
    assert_eq!(
        DoctorProject::commands(&rows),
        [DoctorProject::BUILT_RUBY_RUNTIME],
        "{rows:?}"
    );
}

#[test]
fn a_ruby_web_service_without_its_built_runtime_reports_emscripten() {
    if DoctorProject::ruby_runtime_built() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::RUBY_SERVICE]);
    assert!(
        DoctorProject::commands(&rows)
            .iter()
            .any(|command| command.starts_with(DoctorProject::EMSCRIPTEN)),
        "{rows:?}"
    );
}

#[test]
fn a_ruby_web_service_without_its_built_runtime_reports_ruby() {
    if DoctorProject::ruby_runtime_built() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::RUBY_SERVICE]);
    assert!(DoctorProject::commands(&rows).contains(&"ruby"), "{rows:?}");
}

#[test]
fn every_ruby_web_service_row_names_ruby_services_on_the_web() {
    let rows = DoctorProject::rows(&[DoctorProject::RUBY_SERVICE]);
    assert_eq!(
        DoctorProject::requirement_names(&rows),
        BTreeSet::from([DoctorProject::RUBY_REQUIREMENT]),
        "{rows:?}"
    );
}

#[test]
fn every_ruby_web_service_row_is_required() {
    let rows = DoctorProject::rows(&[DoctorProject::RUBY_SERVICE]);
    assert_eq!(
        DoctorProject::required_flags(&rows),
        BTreeSet::from([true]),
        "{rows:?}"
    );
}

#[test]
fn a_go_web_service_reports_go_tinygo_and_wasm_opt() {
    let rows = DoctorProject::rows(&[DoctorProject::GO_SERVICE]);
    assert_eq!(
        DoctorProject::commands(&rows),
        ["go", "tinygo", "wasm-opt"],
        "{rows:?}"
    );
}

#[test]
fn a_go_web_service_reports_tinygo_as_optional() {
    let row = DoctorProject::row(&[DoctorProject::GO_SERVICE], DoctorProject::TINYGO_ROW);
    assert!(!row.required, "{row:?}");
}

#[test]
fn a_go_web_service_says_the_standard_go_compiler_is_used_without_tinygo() {
    let row = DoctorProject::row(&[DoctorProject::GO_SERVICE], DoctorProject::TINYGO_ROW);
    assert!(row.install.contains("standard Go compiler"), "{row:?}");
}

#[test]
fn a_go_web_service_reports_wasm_opt_as_optional() {
    let row = DoctorProject::row(
        &[DoctorProject::GO_SERVICE],
        DoctorProject::GO_OPTIMIZER_ROW,
    );
    assert!(!row.required, "{row:?}");
}

#[test]
fn a_go_web_service_names_go_services_on_the_web() {
    let row = DoctorProject::row(&[DoctorProject::GO_SERVICE], DoctorProject::GO_ROW);
    assert_eq!(row.requirement, DoctorProject::GO_REQUIREMENT);
}

#[test]
fn a_go_web_service_names_the_oldest_go_it_accepts() {
    let row = DoctorProject::row(&[DoctorProject::GO_SERVICE], DoctorProject::GO_ROW);
    assert!(row.install.contains("Go 1.27 or newer"), "{row:?}");
}

#[test]
fn a_ready_go_toolchain_has_a_supported_version() {
    let row = DoctorProject::row(&[DoctorProject::GO_SERVICE], DoctorProject::GO_ROW);
    assert!(
        DoctorProject::ready_version_is_supported(&row.state),
        "{row:?}"
    );
}

#[test]
fn a_csharp_web_service_reports_dotnet_and_its_wasm_workload() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::CSHARP_SERVICE]);
    assert_eq!(
        DoctorProject::commands(&rows),
        ["dotnet", "dotnet workload wasm-tools"],
        "{rows:?}"
    );
}

#[test]
fn a_csharp_web_service_reports_the_dotnet_wasm_workload() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let row = DoctorProject::row(
        &[DoctorProject::CSHARP_SERVICE],
        DoctorProject::CSHARP_WORKLOAD_ROW,
    );
    assert_eq!(row, DoctorProject::expected_dotnet_workload());
}

#[test]
fn a_csharp_web_service_with_the_workload_is_ready() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::CSHARP_SERVICE]);
    assert!(DoctorProject::blocking(&rows).is_empty(), "{rows:?}");
}

#[test]
fn an_fsharp_web_service_reports_only_the_dotnet_wasm_workload() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::FSHARP_SERVICE]);
    assert_eq!(
        DoctorProject::commands(&rows),
        ["dotnet workload wasm-tools"],
        "{rows:?}"
    );
}

#[test]
fn an_fsharp_web_service_reports_the_dotnet_wasm_workload() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let row = DoctorProject::row(
        &[DoctorProject::FSHARP_SERVICE],
        DoctorProject::FSHARP_WORKLOAD_ROW,
    );
    assert_eq!(row, DoctorProject::expected_dotnet_workload());
}

#[test]
fn an_fsharp_web_service_with_the_workload_is_ready() {
    if DoctorProject::dotnet_web_workload_missing() {
        return;
    }
    let rows = DoctorProject::rows(&[DoctorProject::FSHARP_SERVICE]);
    assert!(DoctorProject::blocking(&rows).is_empty(), "{rows:?}");
}

#[test]
fn a_java_web_service_reports_javac_teavm_and_binaryen() {
    let rows = DoctorProject::rows(&[DoctorProject::JAVA_SERVICE]);
    assert_eq!(
        DoctorProject::commands(&rows),
        ["javac", "teavm", "wasm-opt"],
        "{rows:?}"
    );
}

#[test]
fn a_java_web_service_names_java_services_on_the_web_for_javac() {
    let row = DoctorProject::row(
        &[DoctorProject::JAVA_SERVICE],
        DoctorProject::JAVA_COMPILER_ROW,
    );
    assert_eq!(row.requirement, DoctorProject::JAVA_REQUIREMENT);
}

#[test]
fn a_java_web_service_names_the_jdk_to_install() {
    let row = DoctorProject::row(
        &[DoctorProject::JAVA_SERVICE],
        DoctorProject::JAVA_COMPILER_ROW,
    );
    assert!(row.install.contains("JDK 21"), "{row:?}");
}

#[test]
fn a_java_web_service_names_java_services_on_the_web_for_teavm() {
    let row = DoctorProject::row(&[DoctorProject::JAVA_SERVICE], DoctorProject::TEAVM_ROW);
    assert_eq!(row.requirement, DoctorProject::JAVA_REQUIREMENT);
}

#[test]
fn a_java_web_service_needs_teavm() {
    let row = DoctorProject::row(&[DoctorProject::JAVA_SERVICE], DoctorProject::TEAVM_ROW);
    assert!(row.required, "{row:?}");
}

#[test]
fn a_java_web_service_says_the_doctor_can_install_teavm() {
    let row = DoctorProject::row(&[DoctorProject::JAVA_SERVICE], DoctorProject::TEAVM_ROW);
    assert!(row.install.contains("doctor --install"), "{row:?}");
}

#[test]
fn a_java_web_service_names_the_pinned_teavm_version() {
    let row = DoctorProject::row(&[DoctorProject::JAVA_SERVICE], DoctorProject::TEAVM_ROW);
    assert!(row.install.contains("TeaVM 0.15.0"), "{row:?}");
}

#[test]
fn native_target_toolchains_are_optional_and_server_files_add_no_client_row() {
    let rows = DoctorProject::rows(&[
        DoctorProject::KOTLIN_SERVICE,
        (
            "client/services/CatalogService.js",
            "@Service\nexport default class CatalogService {}\n",
        ),
        ("server/controllers/AController.py", "source"),
    ]);
    assert_eq!(
        DoctorProject::command_required(&rows),
        [("kotlinc", false)],
        "{rows:?}"
    );
}

#[test]
fn declared_native_targets_report_their_host_toolchains() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::DESKTOP_TARGETS]);
    assert_eq!(
        DoctorProject::requirements(&rows),
        DoctorProject::desktop_rows(),
        "{rows:?}"
    );
}

#[test]
fn declared_native_target_toolchains_are_information_only() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::DESKTOP_TARGETS]);
    assert_eq!(
        DoctorProject::required_flags(&rows),
        BTreeSet::from([false]),
        "{rows:?}"
    );
}

#[test]
fn every_declared_native_target_toolchain_says_how_to_install_it() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::DESKTOP_TARGETS]);
    assert!(
        DoctorProject::rows_without_install(&rows).is_empty(),
        "{rows:?}"
    );
}

#[test]
fn declared_native_target_toolchains_never_block_the_project() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::DESKTOP_TARGETS]);
    assert!(DoctorProject::blocking(&rows).is_empty(), "{rows:?}");
}

#[test]
fn a_release_check_needs_only_the_tools_of_targets_this_machine_builds() {
    let rows =
        DoctorProject::rows_for(&[DoctorProject::PAGE, DoctorProject::RELEASE_TARGETS], true);
    assert!(
        DoctorProject::wrongly_required(&rows).is_empty(),
        "{rows:?}"
    );
}

#[test]
fn a_release_check_lists_the_release_tools_of_every_declared_target() {
    let rows =
        DoctorProject::rows_for(&[DoctorProject::PAGE, DoctorProject::RELEASE_TARGETS], true);
    assert_eq!(
        DoctorProject::release_rows(&rows),
        DoctorProject::RELEASE_GROUPS,
        "{rows:?}"
    );
}

#[test]
fn a_release_check_is_blocked_only_by_required_tools_that_are_not_ready() {
    let rows =
        DoctorProject::rows_for(&[DoctorProject::PAGE, DoctorProject::RELEASE_TARGETS], true);
    assert_eq!(
        DoctorProject::blocking(&rows),
        DoctorProject::required_not_ready(&rows),
        "{rows:?}"
    );
}

#[test]
fn without_release_the_target_tools_never_block_the_project() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::RELEASE_TARGETS]);
    assert!(DoctorProject::blocking(&rows).is_empty(), "{rows:?}");
}

#[test]
fn every_native_target_names_its_host_toolchain() {
    let rows = DoctorProject::rows(&[
        DoctorProject::PAGE,
        DoctorProject::APPLE_AND_ANDROID_TARGETS,
    ]);
    assert_eq!(
        DoctorProject::commands(&rows),
        [
            "xcrun",
            "xcodebuild",
            "xcrun --sdk iphonesimulator",
            "ANDROID_HOME",
            "gradle",
            "javac",
            "xcrun notarytool",
            "Developer ID Application",
            "xcrun --sdk iphoneos",
            "Apple Distribution",
            "apksigner",
            "zipalign"
        ]
    );
}

#[test]
fn an_android_app_with_rust_services_reports_the_android_ndk_as_information() {
    assert_eq!(
        DoctorProject::ndk_rows(
            &[DoctorProject::ANDROID, DoctorProject::RUST_SERVICE],
            false
        ),
        [(String::from(DoctorProject::ANDROID_RUST), false)]
    );
}

#[test]
fn an_android_release_with_rust_services_needs_the_android_ndk() {
    assert_eq!(
        DoctorProject::ndk_rows(&[DoctorProject::ANDROID, DoctorProject::RUST_SERVICE], true),
        [(String::from(DoctorProject::ANDROID_RUST), true)]
    );
}

#[test]
fn an_android_release_without_rust_services_needs_no_android_ndk() {
    assert!(DoctorProject::ndk_rows(&[DoctorProject::ANDROID], true).is_empty());
}

#[test]
fn a_project_named_through_dot_dot_reports_its_services() {
    let project = DoctorProject::project(&[DoctorProject::KOTLIN_SERVICE]);
    let rows = DoctorProject::rows_through_dot_dot(project.path());
    assert!(
        DoctorProject::commands(&rows).contains(&"kotlinc"),
        "{rows:?}"
    );
}

#[test]
fn the_install_steps_of_the_desktop_targets_name_the_launcher_command() {
    let rows = DoctorProject::rows(&[DoctorProject::PAGE, DoctorProject::RELEASE_TARGETS]);
    let old: Vec<&Toolchain> = rows
        .iter()
        .filter(|row| row.install.to_lowercase().contains("run ty "))
        .collect();
    assert!(old.is_empty(), "{old:?}");
}
