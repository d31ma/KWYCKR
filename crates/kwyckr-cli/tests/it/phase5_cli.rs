use crate::one_test_per_case::one_test_per_case;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type CheckResult = Result<(), Box<dyn Error>>;

struct NativeTargetProject;

impl NativeTargetProject {
    const BUILD: &'static str = "build";
    const TARGET: &'static str = "--target";
    const MACOS: &'static str = "macos";
    const IOS: &'static str = "ios";
    const LINUX: &'static str = "linux";
    const WINDOWS: &'static str = "windows";
    const ANDROID: &'static str = "android";
    const TARGETS: [&'static str; 5] = [
        Self::MACOS,
        Self::IOS,
        Self::LINUX,
        Self::WINDOWS,
        Self::ANDROID,
    ];
    const DIST: &'static str = "dist";
    const MANIFEST: &'static str = "client/manifest.json";
    const PAGE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/test/view1/view.html";
    const VIEW_PAGE: &'static str = "<test-view1 />";
    const VIEW_MARKUP: &'static str = r#"<main aria-label="Phase Five demo">
  <h1>Phase Five</h1>
  <p>Cross-platform native adapters.</p>
  <button aria-label="Increase count" data-tachyon-action="increment:count">Add one</button>
  <output aria-label="Count" data-tachyon-bind="count" data-tachyon-state="0">0</output>
  <input aria-label="Your name" data-tachyon-bind="name" data-tachyon-state="" placeholder="Name">
  <details aria-label="More detail"><summary>More detail</summary><p>Disclosure content.</p></details>
  <x-chart aria-label="Sales chart"><p>Chart fallback</p></x-chart>
</main>
"#;
    const UNREACHABLE_MANIFEST: &'static str = r#"{"name":"Invalid","start_url":"/nowhere","tac":{"application":{"id":"dev.example.invalid","version":"0.1.0"}}}"#;
    const UNREACHABLE_PAGE: &'static str = "<test-view2 />";
    const UNREACHABLE_VIEW: &'static str = "client/components/test/view2/view.html";
    const UNREACHABLE_MARKUP: &'static str = r#"<main aria-label="Home"><h1>Home</h1></main>"#;
    const UNREACHABLE_CODE: &'static str = "KW1601";
    const DIAGNOSTIC_FORMAT: &'static str = "--diagnostic-format";
    const JSON: &'static str = "json";
    const ARTIFACT_MANIFEST: &'static str = "artifact-manifest.json";
    const ISOLATION: &'static str = "Isolation";
    const ISOLATION_ID: &'static str = "dev.example.isolation";

    fn command() -> Command {
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
    }

    fn build(root: &Path, target: &str) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command()
            .arg(Self::BUILD)
            .arg(root)
            .args([Self::TARGET, target])
            .output()?)
    }

    fn build_with_json_diagnostics(root: &Path, target: &str) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command()
            .arg(Self::BUILD)
            .arg(root)
            .args([Self::TARGET, target, Self::DIAGNOSTIC_FORMAT, Self::JSON])
            .output()?)
    }

    fn write(root: &Path, relative: &str, contents: &str) -> CheckResult {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the fixture file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn write_project(root: &Path, name: &str, id: &str) -> CheckResult {
        let manifest = format!(
            r#"{{"name":"{name}","start_url":"/","tac":{{"application":{{"id":"{id}","version":"0.1.0"}}}}}}"#
        );
        Self::write(root, Self::MANIFEST, &manifest)?;
        Self::write(root, Self::PAGE, Self::VIEW_PAGE)?;
        Self::write(root, Self::VIEW, Self::VIEW_MARKUP)
    }

    fn write_unreachable_project(root: &Path) -> CheckResult {
        Self::write(root, Self::MANIFEST, Self::UNREACHABLE_MANIFEST)?;
        Self::write(root, Self::PAGE, Self::UNREACHABLE_PAGE)?;
        Self::write(root, Self::UNREACHABLE_VIEW, Self::UNREACHABLE_MARKUP)
    }

    fn published(root: &Path, target: &str) -> PathBuf {
        root.join(Self::DIST).join(target)
    }

    fn read(path: &Path) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(path)?)
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn publish_only_on_success(target: &str) -> CheckResult {
        let project = tempfile::tempdir()?;
        Self::write_project(project.path(), Self::ISOLATION, Self::ISOLATION_ID)?;
        let output = Self::build(project.path(), target)?;
        let published = Self::published(project.path(), target);
        let succeeded = output.status.success();
        assert_eq!(
            published.is_dir(),
            succeeded,
            "{target}: {}",
            Self::stderr(&output)
        );
        assert_eq!(
            published.exists(),
            succeeded,
            "{target}: {}",
            Self::stderr(&output)
        );
        Ok(())
    }

    fn refuse_the_unreachable_entry_route(target: &str) -> CheckResult {
        let project = tempfile::tempdir()?;
        Self::write_unreachable_project(project.path())?;
        let output = Self::build_with_json_diagnostics(project.path(), target)?;
        let text = Self::stderr(&output);
        assert!(
            !output.status.success(),
            "{target} accepted an unreachable entry route"
        );
        assert!(
            text.contains(Self::UNREACHABLE_CODE),
            "{target} diagnostic was {text}"
        );
        Ok(())
    }
}

#[cfg(target_os = "macos")]
struct NativeStaging;

#[cfg(target_os = "macos")]
impl NativeStaging {
    const NATIVE_INDEX: &'static str = "native-index.json";
    const HOST_DESCRIPTOR: &'static str = "tachyon.host.json";
    const WEB_INDEX: &'static str = "web/index.html";
    const SWIFT_HOST: &'static str = "project/TachyonHost.swift";
    const INFO_PLIST: &'static str = "Info.plist";
    const PHASE_FIVE: &'static str = "PhaseFive";
    const PHASE_FIVE_ID: &'static str = "dev.example.phase-five";
    const PARITY: &'static str = "Parity";
    const PARITY_ID: &'static str = "dev.example.parity";
    const ENTRY_ROUTE: &'static str = "/";
    const ENTRY_DOCUMENT: &'static str = "index.html";
    const INDEX_CONTRACT: u64 = 2;
    const RENDER_MODE: &'static str = "bundle";

    fn json(path: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    }

    fn built_project(
        name: &str,
        id: &str,
        target: &str,
    ) -> Result<tempfile::TempDir, Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        NativeTargetProject::write_project(project.path(), name, id)?;
        let output = NativeTargetProject::build(project.path(), target)?;
        assert!(
            output.status.success(),
            "{target}: {}",
            NativeTargetProject::stderr(&output)
        );
        Ok(project)
    }

    fn assert_contract(name: &str, instance: &serde_json::Value) -> CheckResult {
        let contract = yckr_contracts::find(name).ok_or("the contract is not registered")?;
        let schema = yckr_contracts::parse_schema(contract)?;
        let validator = jsonschema::validator_for(&schema)?;
        let errors: Vec<String> = validator
            .iter_errors(instance)
            .map(|error| error.to_string())
            .collect();
        assert!(errors.is_empty(), "{name} errors: {errors:?}");
        Ok(())
    }

    fn assert_common(root: &Path, target: &str) -> CheckResult {
        assert!(
            root.join(NativeTargetProject::ARTIFACT_MANIFEST).is_file(),
            "{target}"
        );
        assert!(root.join(NativeStaging::NATIVE_INDEX).is_file(), "{target}");
        assert!(root.join(NativeStaging::WEB_INDEX).is_file(), "{target}");
        let index = NativeStaging::json(&root.join(NativeStaging::NATIVE_INDEX))?;
        assert_eq!(
            index["contract_version"],
            NativeStaging::INDEX_CONTRACT,
            "{target}"
        );
        assert_eq!(index["entry_route"], NativeStaging::ENTRY_ROUTE, "{target}");
        assert_eq!(
            index["entry_document"],
            NativeStaging::ENTRY_DOCUMENT,
            "{target}"
        );
        let host = NativeStaging::json(&root.join(NativeStaging::HOST_DESCRIPTOR))?;
        assert_eq!(host["target"], target);
        assert_eq!(host["renderMode"], NativeStaging::RENDER_MODE);
        let artifact = NativeStaging::json(&root.join(NativeTargetProject::ARTIFACT_MANIFEST))?;
        Self::assert_contract("artifact-manifest", &artifact)?;
        let outputs = artifact["outputs"].as_array().map_or(0, Vec::len);
        assert!(outputs > 0, "{target}: {artifact}");
        Ok(())
    }
}

fn publishes_under_its_own_directory(target: &str) {
    let outcome = NativeTargetProject::publish_only_on_success(target);
    assert!(outcome.is_ok(), "{target}: {outcome:?}");
}

one_test_per_case!(
    every_native_target_publishes_under_its_own_directory,
    publishes_under_its_own_directory,
    all NativeTargetProject::TARGETS,
    [
        macos => NativeTargetProject::MACOS,
        ios => NativeTargetProject::IOS,
        linux => NativeTargetProject::LINUX,
        windows => NativeTargetProject::WINDOWS,
        android => NativeTargetProject::ANDROID,
    ]
);

fn rejects_an_unreachable_entry_route(target: &str) {
    let outcome = NativeTargetProject::refuse_the_unreachable_entry_route(target);
    assert!(outcome.is_ok(), "{target}: {outcome:?}");
}

one_test_per_case!(
    native_targets_reject_an_unreachable_entry_route_before_any_toolchain,
    rejects_an_unreachable_entry_route,
    all NativeTargetProject::TARGETS,
    [
        macos => NativeTargetProject::MACOS,
        ios => NativeTargetProject::IOS,
        linux => NativeTargetProject::LINUX,
        windows => NativeTargetProject::WINDOWS,
        android => NativeTargetProject::ANDROID,
    ]
);

#[cfg(target_os = "macos")]
#[test]
fn ios_bundle_is_launchable_and_hosts_the_application_web_bundle() -> CheckResult {
    let project = NativeStaging::built_project(
        NativeStaging::PHASE_FIVE,
        NativeStaging::PHASE_FIVE_ID,
        NativeTargetProject::IOS,
    )?;
    let root = NativeTargetProject::published(project.path(), NativeTargetProject::IOS);
    let bundle = root.join("PhaseFive.app");
    assert!(
        bundle.join(NativeStaging::PHASE_FIVE).is_file(),
        "missing executable"
    );
    assert!(bundle.join(NativeStaging::INFO_PLIST).is_file());
    assert!(bundle.join("NativeIndex.json").is_file());
    assert!(bundle.join("WebBundle/index.html").is_file());
    assert!(bundle.join("_CodeSignature").is_dir(), "bundle is unsigned");
    assert!(root.join(NativeStaging::SWIFT_HOST).is_file());
    NativeStaging::assert_common(&root, NativeTargetProject::IOS)?;
    let plist = NativeTargetProject::read(&bundle.join(NativeStaging::INFO_PLIST))?;
    assert!(
        plist.contains("<string>iPhoneSimulator</string>"),
        "{plist}"
    );
    assert!(plist.contains("<key>UILaunchScreen</key>"), "{plist}");
    assert!(plist.contains(NativeStaging::PHASE_FIVE_ID), "{plist}");
    let artifact = NativeStaging::json(&root.join(NativeTargetProject::ARTIFACT_MANIFEST))?;
    assert_eq!(artifact["target"]["os"], NativeTargetProject::IOS);
    assert_eq!(artifact["target"]["abi"], "wkwebview-simulator");
    let swift = NativeTargetProject::read(&root.join(NativeStaging::SWIFT_HOST))?;
    assert!(swift.contains("import UIKit"), "{swift}");
    assert!(!swift.contains("import AppKit"), "{swift}");
    assert!(swift.contains("WKScriptMessageHandlerWithReply"), "{swift}");
    assert!(swift.contains("tachyon-app://bundle/"), "{swift}");
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn ios_and_macos_host_the_same_bundle() -> CheckResult {
    let project = tempfile::tempdir()?;
    let root = project.path();
    NativeTargetProject::write_project(root, NativeStaging::PARITY, NativeStaging::PARITY_ID)?;
    let macos = NativeTargetProject::build(root, NativeTargetProject::MACOS)?;
    let ios = NativeTargetProject::build(root, NativeTargetProject::IOS)?;
    assert!(
        macos.status.success(),
        "{}",
        NativeTargetProject::stderr(&macos)
    );
    assert!(
        ios.status.success(),
        "{}",
        NativeTargetProject::stderr(&ios)
    );
    let macos_index = NativeStaging::json(
        &NativeTargetProject::published(root, NativeTargetProject::MACOS)
            .join(NativeStaging::NATIVE_INDEX),
    )?;
    let ios_index = NativeStaging::json(
        &NativeTargetProject::published(root, NativeTargetProject::IOS)
            .join(NativeStaging::NATIVE_INDEX),
    )?;
    assert_eq!(macos_index, ios_index);
    Ok(())
}

struct NativeServiceProject;

impl NativeServiceProject {
    const BUNDLE: &'static str = "bundle";
    const SKIP_PACKAGE: &'static str = "--skip-package";
    const OUT_DIR: &'static str = "--out-dir";
    const PUBLISHED: &'static str = "published";
    const WEB: &'static str = "web";
    const DOCTOR: &'static str = "doctor";
    const DOCTOR_JSON: &'static str = "--json";
    const READY: &'static str = "ready";
    const CONTINUOUS_INTEGRATION: &'static str = "CI";
    const PAGE: &'static str = "<counter-panel hydrate=\"load\" />";
    const PANEL: &'static str = "client/components/counter/panel/view.html";
    const PANEL_MARKUP: &'static str = "<main><button type=\"button\" on:click=\"counter.increment()\">Add one</button><output>{counter.count}</output></main>";
    const SERVICES: &'static str = "client/services";
    const SERVICE_MODULE: &'static str = ".tachyon/services/CounterService.js";

    fn write(root: &Path, manifest: &str, service: (&str, &str)) -> CheckResult {
        let (file, source) = service;
        NativeTargetProject::write(root, NativeTargetProject::MANIFEST, manifest)?;
        NativeTargetProject::write(root, NativeTargetProject::PAGE, Self::PAGE)?;
        NativeTargetProject::write(root, Self::PANEL, Self::PANEL_MARKUP)?;
        NativeTargetProject::write(root, &format!("{}/{file}", Self::SERVICES), source)
    }

    fn missing_toolchains(root: &Path, requirement: &str) -> Result<Vec<String>, Box<dyn Error>> {
        let output = NativeTargetProject::command()
            .arg(Self::DOCTOR)
            .arg(root)
            .arg(Self::DOCTOR_JSON)
            .output()?;
        let report: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        let rows = report["toolchains"].as_array().cloned().unwrap_or_default();
        Ok(rows
            .iter()
            .filter(|row| row["requirement"] == requirement)
            .filter(|row| row["state"]["state"] != Self::READY)
            .map(|row| row["command"].to_string())
            .collect())
    }

    fn toolchain_ready(
        root: &Path,
        requirement: &str,
        provided_by_ci: &str,
    ) -> Result<bool, Box<dyn Error>> {
        let missing = Self::missing_toolchains(root, requirement)?;
        let in_ci = std::env::var_os(Self::CONTINUOUS_INTEGRATION).is_some();
        assert!(
            missing.is_empty() || !in_ci,
            "{provided_by_ci}: {missing:?}"
        );
        Self::report_skip(&missing, requirement);
        Ok(missing.is_empty())
    }

    fn report_skip(missing: &[String], requirement: &str) {
        if !missing.is_empty() {
            eprintln!("skipping: {requirement} need {missing:?}");
        }
    }

    fn web(workspace: &Path, target: &str) -> PathBuf {
        workspace.join(Self::PUBLISHED).join(target).join(Self::WEB)
    }

    fn assert_bundles(
        workspace: &Path,
        project: &Path,
        target: &str,
        runtime: &str,
    ) -> CheckResult {
        let published = workspace.join(Self::PUBLISHED);
        let output = NativeTargetProject::command()
            .arg(Self::BUNDLE)
            .arg(project)
            .args([NativeTargetProject::TARGET, target, Self::SKIP_PACKAGE])
            .arg(Self::OUT_DIR)
            .arg(&published)
            .output()?;
        assert!(
            output.status.success(),
            "{target}: {}",
            NativeTargetProject::stderr(&output)
        );
        let web = Self::web(workspace, target);
        assert!(
            web.join(Self::SERVICE_MODULE).is_file(),
            "{target} bundled no service module"
        );
        assert!(
            web.join(runtime).is_file(),
            "{target} bundled no runtime at {runtime}"
        );
        assert!(
            published
                .join(target)
                .join(NativeTargetProject::ARTIFACT_MANIFEST)
                .is_file(),
            "{target} wrote no artifact manifest"
        );
        Ok(())
    }
}

struct RubyNativeProject;

impl RubyNativeProject {
    const FOLDER: &'static str = "ruby-native";
    const MANIFEST: &'static str = r#"{"name":"RubyNative","start_url":"/","tac":{"application":{"id":"dev.example.ruby-native","version":"0.1.0"}}}"#;
    const SERVICE: (&'static str, &'static str) = (
        "CounterService.rb",
        "#[Service]\nclass CounterService\n  # @return [Integer]\n  attr_reader :count\n\n  def initialize\n    @count = 0\n  end\n\n  def increment\n    @count += 1\n  end\nend\n",
    );
    const RUNTIME: &'static str = ".tachyon/services/ruby/ruby-runtime.wasm";
    const RUNTIME_REQUIREMENT: &'static str = "Ruby services on the web";
    const PROVIDED_BY_CI: &'static str = "CI installs Emscripten and Ruby to build the pinned mruby runtime, so the Ruby native bundles must run there";

    fn bundles_into(target: &str) -> CheckResult {
        let workspace = tempfile::tempdir()?;
        let project = workspace.path().join(Self::FOLDER);
        NativeServiceProject::write(&project, Self::MANIFEST, Self::SERVICE)?;
        let ready = NativeServiceProject::toolchain_ready(
            &project,
            Self::RUNTIME_REQUIREMENT,
            Self::PROVIDED_BY_CI,
        )?;
        Self::assert_when_ready(ready, workspace.path(), &project, target)
    }

    fn assert_when_ready(
        ready: bool,
        workspace: &Path,
        project: &Path,
        target: &str,
    ) -> CheckResult {
        if !ready {
            return Ok(());
        }
        NativeServiceProject::assert_bundles(workspace, project, target, Self::RUNTIME)
    }
}

fn ruby_service_bundles_into(target: &str) {
    let outcome = RubyNativeProject::bundles_into(target);
    assert!(outcome.is_ok(), "{target}: {outcome:?}");
}

one_test_per_case!(
    a_ruby_service_bundles_into_every_native_target,
    ruby_service_bundles_into,
    all NativeTargetProject::TARGETS,
    [
        macos => NativeTargetProject::MACOS,
        ios => NativeTargetProject::IOS,
        linux => NativeTargetProject::LINUX,
        windows => NativeTargetProject::WINDOWS,
        android => NativeTargetProject::ANDROID,
    ]
);

struct PythonNativeProject;

impl PythonNativeProject {
    const FOLDER: &'static str = "python-native";
    const MANIFEST: &'static str = r#"{"name":"PythonNative","start_url":"/","tac":{"application":{"id":"dev.example.python-native","version":"0.1.0"},"python":{"runtime":"pyodide-314.0.7","profile":"offline"}}}"#;
    const SERVICE: (&'static str, &'static str) = (
        "CounterService.py",
        "@service\nclass CounterService:\n    count: int = 0\n\n    def increment(self) -> None:\n        self.count += 1\n",
    );
    const RUNTIME: &'static str = ".tachyon/services/python/314.0.7/pyodide.asm.wasm";
    const PYODIDE: &'static str = "python-web/314.0.7/pyodide.asm.wasm";
    const PROVIDED_BY_CI: &'static str = "CI installs the pinned Pyodide with scripts/ci/install-toolchains.mjs, so the Python native bundles must run there";

    fn has_pyodide() -> bool {
        let cached = yckr_core::cache::root()
            .unwrap_or_else(|failure| panic!("cache root: {failure}"))
            .join(Self::PYODIDE)
            .is_file();
        let in_ci = std::env::var_os(NativeServiceProject::CONTINUOUS_INTEGRATION).is_some();
        assert!(cached || !in_ci, "{}", Self::PROVIDED_BY_CI);
        Self::report_skip(cached);
        cached
    }

    fn report_skip(cached: bool) {
        if !cached {
            eprintln!("skipping: the pinned Pyodide runtime is not in the runtime cache");
        }
    }

    fn bundles_into(target: &str) -> CheckResult {
        let workspace = tempfile::tempdir()?;
        let project = workspace.path().join(Self::FOLDER);
        NativeServiceProject::write(&project, Self::MANIFEST, Self::SERVICE)?;
        Self::assert_when_ready(Self::has_pyodide(), workspace.path(), &project, target)
    }

    fn assert_when_ready(
        ready: bool,
        workspace: &Path,
        project: &Path,
        target: &str,
    ) -> CheckResult {
        if !ready {
            return Ok(());
        }
        NativeServiceProject::assert_bundles(workspace, project, target, Self::RUNTIME)
    }
}

fn python_service_bundles_into(target: &str) {
    let outcome = PythonNativeProject::bundles_into(target);
    assert!(outcome.is_ok(), "{target}: {outcome:?}");
}

one_test_per_case!(
    a_python_service_bundles_into_every_native_target,
    python_service_bundles_into,
    all NativeTargetProject::TARGETS,
    [
        macos => NativeTargetProject::MACOS,
        ios => NativeTargetProject::IOS,
        linux => NativeTargetProject::LINUX,
        windows => NativeTargetProject::WINDOWS,
        android => NativeTargetProject::ANDROID,
    ]
);

struct FsharpNativeProject;

impl FsharpNativeProject {
    const FOLDER: &'static str = "fsharp-native";
    const MANIFEST: &'static str = r#"{"name":"FsharpNative","start_url":"/","tac":{"application":{"id":"dev.example.fsharp-native","version":"0.1.0"}}}"#;
    const SERVICE: (&'static str, &'static str) = (
        "CounterService.fs",
        "[<Service>]\ntype CounterService() =\n    member val Count = 0 with get, set\n\n    member this.Increment() : unit =\n        this.Count <- this.Count + 1\n",
    );
    const FRAMEWORK: &'static str = ".tachyon/services/dotnet/_framework";
    const RUNTIME: &'static str = ".tachyon/services/dotnet/_framework/dotnet.js";
    const RUNTIME_REQUIREMENT: &'static str = "C# services on the web";
    const PROVIDED_BY_CI: &'static str = "CI installs the .NET SDK with the wasm-tools workload, so the F# native bundles must run there";
    const SERVICES_ASSEMBLY: &'static str = "FsharpServices";
    const CORE_ASSEMBLY: &'static str = "FSharp.Core";
    const WASM: &'static str = "wasm";
    const BOOT_MANIFEST: &'static str = "blazor.boot.json";

    fn bundles_into(target: &str) -> CheckResult {
        let workspace = tempfile::tempdir()?;
        let project = workspace.path().join(Self::FOLDER);
        NativeServiceProject::write(&project, Self::MANIFEST, Self::SERVICE)?;
        let ready = NativeServiceProject::toolchain_ready(
            &project,
            Self::RUNTIME_REQUIREMENT,
            Self::PROVIDED_BY_CI,
        )?;
        Self::assert_when_ready(ready, workspace.path(), &project, target)
    }

    fn assert_when_ready(
        ready: bool,
        workspace: &Path,
        project: &Path,
        target: &str,
    ) -> CheckResult {
        if !ready {
            return Ok(());
        }
        NativeServiceProject::assert_bundles(workspace, project, target, Self::RUNTIME)?;
        Self::assert_companion(workspace, target)
    }

    fn framework_names(framework: &Path) -> Result<Vec<String>, Box<dyn Error>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(framework)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        Ok(names)
    }

    fn has_assembly(names: &[String], assembly: &str) -> bool {
        let prefix = format!("{assembly}.");
        names.iter().any(|name| {
            name.starts_with(&prefix)
                && Path::new(name)
                    .extension()
                    .is_some_and(|extension| extension == Self::WASM)
        })
    }

    fn assert_companion(workspace: &Path, target: &str) -> CheckResult {
        let framework = NativeServiceProject::web(workspace, target).join(Self::FRAMEWORK);
        let names = Self::framework_names(&framework)?;
        assert!(
            Self::has_assembly(&names, Self::SERVICES_ASSEMBLY),
            "{target} bundled no {} assembly: {names:?}",
            Self::SERVICES_ASSEMBLY
        );
        assert!(
            Self::has_assembly(&names, Self::CORE_ASSEMBLY),
            "{target} bundled no {} assembly: {names:?}",
            Self::CORE_ASSEMBLY
        );
        let boot = NativeTargetProject::read(&framework.join(Self::BOOT_MANIFEST))?;
        assert!(
            boot.contains("\"FsharpServices.wasm\""),
            "{target} does not load the F# services assembly: {boot}"
        );
        Ok(())
    }
}

fn fsharp_service_bundles_into(target: &str) {
    let outcome = FsharpNativeProject::bundles_into(target);
    assert!(outcome.is_ok(), "{target}: {outcome:?}");
}

one_test_per_case!(
    an_fsharp_service_bundles_into_every_native_target,
    fsharp_service_bundles_into,
    all NativeTargetProject::TARGETS,
    [
        macos => NativeTargetProject::MACOS,
        ios => NativeTargetProject::IOS,
        linux => NativeTargetProject::LINUX,
        windows => NativeTargetProject::WINDOWS,
        android => NativeTargetProject::ANDROID,
    ]
);
