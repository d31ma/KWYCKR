#![allow(clippy::expect_used)]

use super::managed_capability_tests::ManagedCapabilityCheck;
use super::registry::NativeCompanionInput;
use std::path::Path;
#[cfg(target_os = "macos")]
use std::path::PathBuf;
use yckr_core::native_companion::NativeCompanion;

struct LoginItemCheck;

impl LoginItemCheck {
    const RUST: &str = "#[Service]\n#[NeedsAll]\n#[derive(Default)]\nstruct StartupService {\n    item: LoginItem,\n}\nimpl StartupService {\n    pub fn add(&self) -> String { self.item.register().as_str().to_owned() }\n    pub fn remove(&self) -> String { self.item.unregister().as_str().to_owned() }\n    pub fn read(&self) -> String { self.item.status().as_str().to_owned() }\n}\n";
    const RUST_CALLER: &str = r#"
struct Caller;
impl Caller {
    const OWNER: &'static str = "6F9619FF-8B86-D011-B42D-00C04FC964FF";
    fn fake(capability: &str, request: &str) -> String {
        assert!(request.contains("\"owner\":"), "{request}");
        match capability {
            "loginItem.register" => String::from("{\"status\":\"requiresApproval\"}"),
            "loginItem.unregister" => String::from("{\"status\":\"disabled\"}"),
            "loginItem.status" => String::from("{\"status\":\"enabled\"}"),
            _ => String::from("{}"),
        }
    }
    fn send(operation: &str) -> String {
        tac_handle(&format!("{{\"route\":\"/\",\"owner\":\"{}\",\"service\":\"startup\",{operation}}}", Self::OWNER))
    }
    fn expect(name: &str, status: &str) {
        let answer = Self::send(&format!("\"op\":\"call\",\"name\":\"{name}\",\"args\":[]"));
        assert!(answer.contains(&format!("\"{status}\"")), "{name}: {answer}");
    }
    fn restart(adapter: fn(&str, &str) -> String) {
        Self::send("\"op\":\"dispose\"");
        NativeCapabilities::register(adapter);
        Self::send("\"op\":\"init\"");
    }
}
fn main() {
    Caller::send("\"op\":\"init\"");
    Caller::expect("read", "unsupported");
    Caller::restart(Caller::fake);
    Caller::expect("add", "requiresApproval");
    Caller::expect("remove", "disabled");
    Caller::expect("read", "enabled");
    Caller::restart(|_, _| String::from("{\"ok\":false,\"error\":\"unknown call\"}"));
    Caller::expect("read", "unsupported");
    Caller::restart(|_, _| String::from("{\"status\":\"surprise\"}"));
    Caller::expect("read", "unavailable");
    println!("PASS rust login item");
}
"#;
    #[cfg(target_os = "macos")]
    const SWIFT: &str = "@Service\n@NeedsAll\nfinal class StartupService {\n    private let item: LoginItem\n    func add() -> String { item.register().rawValue }\n    func read() -> String { item.status().rawValue }\n}\n";
    #[cfg(target_os = "macos")]
    const SWIFT_CALLER: &str = r#"import Foundation
@main struct Caller {
    static let prefix = "{\"route\":\"/\",\"owner\":\"6F9619FF-8B86-D011-B42D-00C04FC964FF\",\"service\":\"startup\","

    static func expect(_ name: String, _ status: String) {
        let answer = tacNativeInvoke(prefix + "\"op\":\"call\",\"name\":\"" + name + "\",\"args\":[]}")
        precondition(answer.contains("\"" + status + "\""), name + ": " + answer)
    }

    static func main() {
        var calls: [String] = []
        NativeCapabilities.call = { capability, _ in
            calls.append(capability)
            return capability == "loginItem.register" ? "{\"status\":\"enabled\"}" : "{\"ok\":false,\"error\":\"unknown call\"}"
        }
        _ = tacNativeInvoke(prefix + "\"op\":\"init\"}")
        expect("add", "enabled")
        expect("read", "unsupported")
        precondition(calls == ["loginItem.register", "loginItem.status"], "\(calls)")
        let retained = NativeCapabilities.create("retained") { NativeCapabilities.loginItem() }
        NativeCapabilities.dispose("retained")
        precondition(retained.register() == .disposed)
        precondition(LoginItemStatus.read("{\"status\":\"surprise\"}") == .unavailable)
        print("PASS swift login item")
    }
}
"#;
    #[cfg(target_os = "macos")]
    const HOST_CALLER: &str = r#"import Foundation

@MainActor final class FakeLoginService: MacOsLoginService {
    var current: LoginItemStatus = .disabled
    var afterRegister: LoginItemStatus = .enabled
    var afterUnregister: LoginItemStatus = .disabled
    var changes: [String] = []

    func status() -> LoginItemStatus { current }
    func register() { changes.append("register"); current = afterRegister }
    func unregister() { changes.append("unregister"); current = afterUnregister }
}

@main @MainActor struct LoginItemCases {
    static func expect(_ item: MacOsLoginItem, _ operation: String, _ status: LoginItemStatus) {
        let answer = item.call(operation)
        precondition(answer == "{\"status\":\"" + status.rawValue + "\"}", operation + ": " + answer)
    }

    static func refusesWithoutAGrant() {
        let service = FakeLoginService()
        let item = MacOsLoginItem(service: service)
        for operation in ["status", "register", "unregister"] { expect(item, operation, .denied) }
        precondition(service.changes.isEmpty, "a denied call must not reach the system")
        print("grant required")
    }

    static func registersAndRemoves() {
        let service = FakeLoginService()
        let item = MacOsLoginItem(service: service)
        item.granted = true
        expect(item, "status", .disabled)
        expect(item, "register", .enabled)
        expect(item, "status", .enabled)
        expect(item, "unregister", .disabled)
        precondition(service.changes == ["register", "unregister"], "\(service.changes)")
        print("registered and removed")
    }

    static func reportsApprovalAndFailure() {
        let service = FakeLoginService()
        let item = MacOsLoginItem(service: service)
        item.granted = true
        service.afterRegister = .requiresApproval
        expect(item, "register", .requiresApproval)
        service.afterRegister = .disabled
        expect(item, "register", .unavailable)
        service.current = .enabled
        service.afterUnregister = .enabled
        expect(item, "unregister", .unavailable)
        expect(item, "launch", .unavailable)
        print("approval and failure reported")
    }

    static func main() {
        refusesWithoutAGrant()
        registersAndRemoves()
        reportsApprovalAndFailure()
    }
}
"#;
    const CSHARP: &str = "[Service]\n[NeedsAll]\npublic class StartupService\n{\n    public readonly LoginItem Item;\n    public string Add() => Item.Register().ToString();\n}\n";
    const KOTLIN: &str = "@Service\n@NeedsAll\nclass StartupService {\n    val item: LoginItem\n    fun add(): String = item.register().wire\n}\n";
    const KOTLIN_CALLER: &str = r#"fun main() {
    NativeCapabilities.call = { capability, _ -> if (capability == "loginItem.register") "{\"status\":\"requiresApproval\"}" else "{\"ok\":false}" }
    val prefix = "{\"route\":\"/\",\"owner\":\"6F9619FF-8B86-D011-B42D-00C04FC964FF\",\"service\":\"startup\","
    tacInvokeOwned(prefix + "\"op\":\"init\"}")
    val added = tacInvokeOwned(prefix + "\"op\":\"call\",\"name\":\"add\",\"args\":[]}")
    check(added.contains("\"requiresApproval\"")) { added }
    val item = NativeCapabilities.create("retained") { LoginItem(NativeCapabilities.provider()) }
    check(item.status() == LoginItemStatus.UNSUPPORTED)
    NativeCapabilities.dispose("retained")
    check(item.unregister() == LoginItemStatus.DISPOSED)
    println("PASS kotlin login item")
}
"#;

    fn input(
        root: &Path,
        language: NativeCompanion,
        file: &str,
        source: &str,
    ) -> NativeCompanionInput {
        let path = root.join("client/services").join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(&path, source).expect("service");
        NativeCompanionInput {
            snapshot_root: root.to_path_buf(),
            language,
            source: path,
            service: String::from("startup"),
            class: String::from("StartupService"),
            web_assembly: false,
            application_provider: false,
        }
    }

    async fn compiled(tool: &str, arguments: &[&str], program: &Path) -> String {
        let binary = program.to_string_lossy();
        let mut all = arguments.to_vec();
        all.extend(["-o", &binary]);
        super::host::run_tool(tool, &all).await.expect("compile");
        super::host::run_tool(&binary, &[]).await.expect("execute")
    }

    async fn rust() -> String {
        let root = tempfile::tempdir().expect("project");
        let input = Self::input(
            root.path(),
            NativeCompanion::Rust,
            "StartupService.rs",
            Self::RUST,
        );
        let staged = super::rust::stage(&[input], root.path(), "login-item-test")
            .expect("stage")
            .expect("Rust companion");
        let source = std::fs::read_to_string(&staged).expect("source");
        std::fs::write(&staged, source + Self::RUST_CALLER).expect("caller");
        let arguments = ["--edition=2024", &staged.to_string_lossy()];
        Self::compiled("rustc", &arguments, &root.path().join("caller")).await
    }

    #[cfg(target_os = "macos")]
    fn swift_companion(root: &Path) -> PathBuf {
        let input = Self::input(
            root,
            NativeCompanion::Swift,
            "StartupService.swift",
            Self::SWIFT,
        );
        super::macos::stage_swift_companion(&[input], root, None)
            .expect("stage")
            .expect("Swift companion")
    }

    #[cfg(target_os = "macos")]
    async fn swift_program(root: &Path, sources: &[(&str, &str)], staged: &[PathBuf]) -> String {
        let mut paths: Vec<String> = staged
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        paths.extend(sources.iter().map(|(name, source)| {
            let path = root.join(name);
            std::fs::write(&path, source).expect("swift source");
            path.to_string_lossy().into_owned()
        }));
        let mut arguments = vec!["swiftc", "-parse-as-library"];
        arguments.extend(paths.iter().map(String::as_str));
        Self::compiled("/usr/bin/xcrun", &arguments, &root.join("program")).await
    }

    #[cfg(target_os = "macos")]
    fn host(grants: &[&str], companion: Option<&Path>) -> String {
        let mut application = super::linux_host_tests::LinuxHostTests::application(
            yckr_core::native_menu_config::NativeMenuConfig::default(),
        );
        application.native_capabilities = grants.iter().map(ToString::to_string).collect();
        super::macos::swift_source(
            &application,
            super::macos::companion_call(companion, None),
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }

    #[cfg(target_os = "macos")]
    async fn host_type_checks(companion: Option<PathBuf>, root: &Path) -> String {
        let source = root.join("Host.swift");
        std::fs::write(&source, Self::host(&["loginItem"], companion.as_deref())).expect("host");
        let mut paths = vec![source.to_string_lossy().into_owned()];
        paths.extend(companion.map(|path| path.to_string_lossy().into_owned()));
        let mut arguments = vec!["swiftc", "-parse-as-library", "-typecheck"];
        arguments.extend(paths.iter().map(String::as_str));
        super::host::run_tool("/usr/bin/xcrun", &arguments)
            .await
            .expect("type check the host")
    }

    fn registry(language: NativeCompanion, file: &str, source: &str) -> String {
        let root = tempfile::tempdir().expect("project");
        let input = Self::input(root.path(), language, file, source);
        super::registry::source(&[input], language)
            .expect("registry")
            .expect("source")
    }
}

#[tokio::test]
async fn a_linked_rust_service_registers_the_app_through_a_fake_host() {
    assert!(
        LoginItemCheck::rust()
            .await
            .contains("PASS rust login item")
    );
}

#[tokio::test]
#[cfg(target_os = "macos")]
async fn a_linked_swift_service_registers_the_app_through_a_fake_host() {
    let root = tempfile::tempdir().expect("project");
    let staged = LoginItemCheck::swift_companion(root.path());
    let sources = [
        (
            "json.swift",
            super::macos::MacOsHostGenerator::APPLE_JSON_REQUEST,
        ),
        ("caller.swift", LoginItemCheck::SWIFT_CALLER),
    ];
    let output = LoginItemCheck::swift_program(root.path(), &sources, &[staged]).await;
    assert!(output.contains("PASS swift login item"), "{output}");
}

#[tokio::test]
#[cfg(target_os = "macos")]
async fn the_macos_host_changes_the_login_item_only_with_a_grant() {
    let root = tempfile::tempdir().expect("project");
    let sources = [
        (
            "LoginItemStatus.swift",
            concat!(
                "import Foundation\n",
                include_str!("capabilities/LoginItemStatus.swift")
            ),
        ),
        (
            "MacOsLoginService.swift",
            include_str!("capabilities/MacOsLoginService.swift"),
        ),
        (
            "MacOsLoginItem.swift",
            include_str!("capabilities/MacOsLoginItem.swift"),
        ),
        ("LoginItemCases.swift", LoginItemCheck::HOST_CALLER),
    ];
    let output = LoginItemCheck::swift_program(root.path(), &sources, &[]).await;
    for line in [
        "grant required",
        "registered and removed",
        "approval and failure reported",
    ] {
        assert!(output.contains(line), "{output}");
    }
}

#[tokio::test]
#[cfg(target_os = "macos")]
async fn the_generated_macos_host_with_a_login_item_type_checks_for_pages_and_for_swift() {
    let root = tempfile::tempdir().expect("project");
    assert!(
        LoginItemCheck::host_type_checks(None, root.path())
            .await
            .is_empty()
    );
    let staged = LoginItemCheck::swift_companion(root.path());
    let output = LoginItemCheck::host_type_checks(Some(staged), root.path()).await;
    assert!(output.is_empty(), "{output}");
}

#[test]
#[cfg(target_os = "macos")]
fn the_macos_host_carries_the_login_item_grant_of_the_manifest() {
    let granted = "MacOsMainAppLoginService.item.granted = true";
    assert!(LoginItemCheck::host(&["loginItem"], None).contains(granted));
    let without = LoginItemCheck::host(&["filePicker"], None);
    assert!(without.contains("MacOsMainAppLoginService.item.granted = false"));
    assert!(!without.contains("__NATIVE_LOGIN_ITEM"));
}

#[test]
fn a_csharp_service_receives_a_login_item_provider() {
    let source = LoginItemCheck::registry(
        NativeCompanion::CSharp,
        "StartupService.cs",
        LoginItemCheck::CSHARP,
    );
    assert!(
        source.contains("new LoginItem(NativeCapabilities.Provider())"),
        "{source}"
    );
    let page = crate::web_services::FilePickerSources::kotlin_page();
    assert!(page.contains("class LoginItem internal constructor"));
}

#[test]
fn a_kotlin_service_registers_the_app_through_a_fake_host() {
    if !ManagedCapabilityCheck::available("kotlinc", "-version") {
        return;
    }
    let registry = LoginItemCheck::registry(
        NativeCompanion::Kotlin,
        "StartupService.kt",
        LoginItemCheck::KOTLIN,
    );
    let root = tempfile::tempdir().expect("project");
    let output = ManagedCapabilityCheck::kotlin_jvm(
        root.path(),
        &registry,
        LoginItemCheck::KOTLIN_CALLER,
        false,
    );
    assert!(output.contains("PASS kotlin login item"), "{output}");
}

#[test]
fn the_page_runtime_answers_login_item_calls() {
    if !yckr_core::node_driver::NodeDriver::available() {
        return;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/native/login-item-runtime-test.mjs");
    let output = yckr_core::node_driver::NodeDriver::output(
        yckr_core::node_driver::NodeDriver::command().arg(script),
    )
    .expect("node runs the login item runtime check");
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{printed}{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
