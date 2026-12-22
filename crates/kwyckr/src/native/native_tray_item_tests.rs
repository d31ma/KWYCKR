#![allow(clippy::expect_used)]

use super::native_application_tests::ApplicationLifetimeTests;
use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct TrayItemTests;

impl TrayItemTests {
    const METER: &'static str = r#"
#[Service]
#[Lifetime({"value":"application"})]
struct CollectorService { tray: TrayItem }
impl CollectorService {
    fn new(tray: TrayItem) -> Self {
        Probe::answer(tray.set_title("starting"));
        Self { tray }
    }
}
"#;
    const OWN_TYPE: &'static str = r"
struct TrayItem { text: String }
impl TrayItem { fn new() -> Self { Self { text: String::new() } } }
";
    const CALLER: &'static str = r##"
impl Probe {
    fn answer(answer: Result<(), String>) {
        Self::record(&answer.map_or_else(|error| error, |()| String::from("changed")));
    }
}
fn show(part: &str, text: &str) -> Result<(), String> {
    change(TrayItem::default(), part, text)
}
fn change(tray: TrayItem, part: &str, text: &str) -> Result<(), String> {
    match part {
        "title" => tray.set_title(text),
        "tooltip" => tray.set_tooltip(text),
        "visible" => tray.set_visible(text == "true"),
        "width" => tray.set_title_width(text),
        _ => tray.set_icon(text),
    }
}
fn sent() -> &'static std::sync::Mutex<Vec<String>> {
    static SENT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    &SENT
}
fn host(operation: &str, payload: &str) -> String {
    sent().lock().unwrap().push(format!("{operation} {payload}"));
    match payload {
        r#"{"value":"shared/none.png"}"# => String::from(r#"{"error":"icon"}"#),
        r#"{"value":"nothing declared"}"# => String::from(r#"{"error":"undeclared"}"#),
        r#"{"value":"no text here"}"# => String::from(r#"{"error":"title"}"#),
        r#"{"value":"no text here","runs":"red:12"}"# => String::from(r#"{"error":"title"}"#),
        r#"{"value":"which one"}"# => String::from(r#"{"error":"unnamed"}"#),
        r#"{"value":"cold","id":"disk"}"# => String::from(r#"{"error":"unknown"}"#),
        r#"{"value":"other host"}"# => String::from(r#"{"ok":false,"error":"unknown call"}"#),
        _ => String::from(r#"{"ok":true}"#),
    }
}
fn refused(part: &str, text: &str, expected: &str) {
    let before = sent().lock().unwrap().len();
    let error = show(part, text).unwrap_err();
    assert!(error.contains(expected), "{part} {text}: {error}");
    assert_eq!(sent().lock().unwrap().len(), before, "a wrong value never reaches the host");
}
fn answered(part: &str, text: &str, expected: &str) {
    let error = show(part, text).unwrap_err();
    assert!(error.contains(expected), "{part} {text}: {error}");
}
fn check_runs() {
    let before = sent().lock().unwrap().len();
    let runs = [("yellow", "88%"), ("blue", " R:"), ("default", "1 é")];
    assert_eq!(TrayItem::default().set_title_runs(&runs), Ok(()));
    assert_eq!(TrayItem::default().named("memory").set_title_runs(&[("secondary", "8 GB")]), Ok(()));
    assert_eq!(show("width", "100% 12.0 cores"), Ok(()));
    assert_eq!(show("width", ""), Ok(()), "an empty sample lets the width follow the title");
    assert_eq!(sent().lock().unwrap()[before..], [
        r#"tray.runs {"value":"88% R:1 é","runs":"yellow:3,blue:3,default:3"}"#,
        r#"tray.runs {"value":"8 GB","runs":"secondary:4","id":"memory"}"#,
        r#"tray.width {"value":"100% 12.0 cores"}"#,
        r#"tray.width {"value":""}"#,
    ]);
    let before = sent().lock().unwrap().len();
    let many = vec![("red", "x"); 17];
    let long = "x".repeat(128);
    for (runs, expected) in [
        (vec![], "1 to 16 runs"),
        (many, "1 to 16 runs"),
        (vec![("pink", "1")], "default, yellow, red, blue, purple, orange, green or secondary"),
        (vec![("Red", "1")], "default, yellow, red, blue, purple, orange, green or secondary"),
        (vec![("red", "a\nb")], "at most 127 UTF-8 bytes"),
        (vec![("red", long.as_str())], "at most 127 UTF-8 bytes"),
        (vec![("red", "")], "never empty"),
    ] {
        let error = TrayItem::default().set_title_runs(&runs).unwrap_err();
        assert!(error.contains(expected), "{runs:?}: {error}");
    }
    refused("width", &long, "at most 127 UTF-8 bytes");
    assert_eq!(sent().lock().unwrap().len(), before, "wrong runs never reach the host");
    let error = TrayItem::default().set_title_runs(&[("red", "no text here")]).unwrap_err();
    assert!(error.contains("Use set_tooltip"), "{error}");
}
fn main() {
    NativeCapabilities::register(host);
    assert!(tac_native_application_start());
    assert_eq!(*sent().lock().unwrap(), [r#"tray.title {"value":"starting"}"#], "a constructor may set the first title");
    assert_eq!(show("title", "42% é"), Ok(()));
    assert_eq!(show("title", ""), Ok(()), "an empty title removes the text");
    assert_eq!(show("tooltip", "Processor 42%"), Ok(()));
    assert_eq!(show("icon", "/shared/hot.png"), Ok(()));
    assert_eq!(sent().lock().unwrap()[1..], [
        r#"tray.title {"value":"42% é"}"#,
        r#"tray.title {"value":""}"#,
        r#"tray.tooltip {"value":"Processor 42%"}"#,
        r#"tray.icon {"value":"shared/hot.png"}"#,
    ]);
    assert_eq!(show("visible", "false"), Ok(()));
    let memory = TrayItem::default().named("memory");
    assert_eq!(change(memory, "title", "8 GB"), Ok(()));
    assert_eq!(change(memory, "visible", "true"), Ok(()));
    assert_eq!(change(memory.named("processor"), "icon", "/hot.png"), Ok(()));
    assert_eq!(sent().lock().unwrap()[5..], [
        r#"tray.visible {"value":"false"}"#,
        r#"tray.title {"value":"8 GB","id":"memory"}"#,
        r#"tray.visible {"value":"true","id":"memory"}"#,
        r#"tray.icon {"value":"hot.png","id":"processor"}"#,
    ]);
    assert!(change(memory.named("disk"), "title", "cold").unwrap_err().contains("no tray item with this id"));
    answered("title", "which one", "Choose one with named");
    let before = sent().lock().unwrap().len();
    for id in ["", "two words", "line\nbreak", Box::leak("x".repeat(65).into_boxed_str())] {
        assert!(change(memory.named(id), "title", "1").unwrap_err().contains("no tray item with this id"), "{id}");
    }
    assert_eq!(sent().lock().unwrap().len(), before, "a wrong id never reaches the host");
    let long = "x".repeat(128);
    refused("title", &long, "at most 127 UTF-8 bytes");
    refused("title", "line\nbreak", "no control characters");
    refused("tooltip", " ", "1 to 127 UTF-8 bytes");
    refused("tooltip", &long, "1 to 127 UTF-8 bytes");
    for icon in ["", "tray.svg", "../tray.png", "shared//tray.png", "//cdn/tray.png", "C:\\tray.png", "/a\n.png"] {
        refused("icon", icon, "must be a PNG file in the client bundle");
    }
    answered("icon", "/shared/none.png", "must be a PNG file in the client bundle");
    answered("title", "nothing declared", "Declare tac.application.tray");
    answered("title", "no text here", "Use set_tooltip");
    answered("title", "other host", "has no tray item");
    let before = sent().lock().unwrap().len();
    let elsewhere = std::thread::spawn(|| TrayItem::default().set_title("thread")).join().unwrap();
    assert!(elsewhere.unwrap_err().contains("original host thread"));
    assert_eq!(sent().lock().unwrap().len(), before);
    check_runs();
    NativeCapabilities::set_adapter(NativeCapabilityAdapter::Unsupported);
    answered("title", "web", "has no tray item");
    tac_native_application_shutdown();
}
"##;
    async fn execute(service: &str, caller: &str) {
        let root = tempfile::tempdir().expect("fixture");
        let source = ApplicationLifetimeTests::stage(root.path(), service, None).expect("stage");
        super::native_page_graph_tests::NativePageGraphCheck::execute(
            &source,
            &(ApplicationLifetimeTests::PROBE.to_owned() + caller),
        )
        .await;
    }

    fn construction(source: &str) -> String {
        crate::rust_graph::RustGraph::instance(
            source,
            "client/services/CollectorService.rs",
            "CollectorService",
            &std::collections::BTreeSet::new(),
        )
        .expect("construction")
        .0
    }

    fn application(tray: &Value) -> NativeApplication {
        let root = tempfile::tempdir().expect("tray project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let manifest = json!({"name": "Meter Check", "tac": {"application": {"tray": tray}}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        NativeApplication::discover(root.path()).expect("valid tray")
    }

    fn mac_source() -> String {
        super::macos::swift_source(
            &Self::application(&json!({"icon": "/tray.png"})),
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }
}

#[tokio::test]
async fn an_application_service_changes_the_tray_item_through_the_host() {
    TrayItemTests::execute(TrayItemTests::METER, TrayItemTests::CALLER).await;
}

#[test]
fn a_type_of_the_application_named_tray_item_keeps_its_own_constructor() {
    let built_in = TrayItemTests::construction(TrayItemTests::METER);
    assert!(
        built_in.contains("<TrayItem as ::core::default::Default>::default()"),
        "{built_in}"
    );
    let own =
        TrayItemTests::construction(&(TrayItemTests::METER.to_owned() + TrayItemTests::OWN_TYPE));
    assert!(own.contains("TrayItem::new()"), "{own}");
}

#[test]
fn the_macos_host_refuses_a_tray_change_from_a_page() {
    let source = TrayItemTests::mac_source();
    let bridge = source
        .split("guard let webView = message.webView, owns(webView),")
        .nth(1)
        .expect("page entry");
    let refusal = bridge
        .find("if MacOsTrayCalls.handles(capability) {")
        .expect("tray refusal");
    let handled = bridge
        .find("replyHandler(handle(capability, canonicalPayload), nil)")
        .expect("host call");
    assert!(refusal < handled);
}

#[test]
fn the_macos_tray_exists_before_the_application_services_start() {
    let source = TrayItemTests::mac_source();
    let tray = source.find("trays.append(MacOsTray(").expect("tray");
    let start = source
        .find("guard tacRustNativeApplicationStart()")
        .expect("application start");
    assert!(tray < start);
    let connected = source
        .find("        tacRustNativeSetCapabilityAdapter(tacRustCapabilityCall, tacRustCapabilityFree)")
        .expect("capability call");
    assert!(
        tray < connected && connected < start,
        "a constructor can reach the host"
    );
}

#[test]
fn linux_takes_tray_changes_only_from_the_linked_services() {
    let source = super::linux::c_source(
        &TrayItemTests::application(&json!({"icon": "/tray.png"})),
        &super::linux_host_tests::LinuxHostTests::index(),
    );
    for expected in [
        "} else if (g_str_has_prefix(operation, \"tray.\")) {",
        "} else if (g_str_has_prefix(capability, \"window.\") || g_str_has_prefix(capability, \"filePicker.\")) {\n    answer = kwyckr_capability_page_call(capability, payload);",
        "\"XAyatanaNewLabel\"",
        "\"NewToolTip\"",
        "\"NewIcon\"",
        "\"NewStatus\"",
        "if (strcmp(part, \"title\") == 0 || strcmp(part, \"runs\") == 0) {",
        "g_variant_new_string(tray->guide != NULL ? tray->guide : \"\")",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}

#[test]
fn windows_takes_tray_changes_only_from_the_linked_services() {
    let source = super::windows::c_source(
        &TrayItemTests::application(&json!({"icon": "/tray.png"})),
        &super::linux_host_tests::LinuxHostTests::index(),
        &[],
    );
    let call = "strncmp(capability, \"tray.\", 5) == 0";
    assert_eq!(source.matches(call).count(), 1);
    let adapter = source
        .split("static unsigned char *tachyon_native_capability(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .expect("service entry");
    assert!(adapter.contains(call));
    assert!(source.contains("Shell_NotifyIconW(NIM_MODIFY, &tray->data)"));
    assert!(
        source.contains("strcmp(part, \"runs\") == 0 || strcmp(part, \"width\") == 0) return \"{\\\"error\\\":\\\"title\\\"}\";"),
        "runs and width return the title error on Windows"
    );
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "Requires a signed-in macOS session with a menu bar; shows a status item for a moment"]
async fn the_macos_status_item_shows_the_title_tooltip_and_icon_of_the_application() {
    let root = tempfile::tempdir().expect("fixture");
    let contents = root.path().join("TrayCheck.app/Contents");
    let shared = contents.join("Resources/WebBundle/shared");
    std::fs::create_dir_all(&shared).expect("shared");
    std::fs::create_dir_all(contents.join("MacOS")).expect("binary directory");
    let logo = include_bytes!("../../../../website/client/shared/assets/logo-192.png");
    std::fs::write(shared.join("tray.png"), logo).expect("first icon");
    std::fs::write(shared.join("hot.png"), logo).expect("second icon");
    std::fs::write(shared.join("text.png"), b"not a picture").expect("text");
    let host = root.path().join("TrayCheck.swift");
    let source = [
        include_str!("NativeTrayItemCheck.fixture.swift"),
        include_str!("apple_json.swift"),
        include_str!("menus/MacOsTrayItem.swift"),
        include_str!("menus/MacOsTrayRuns.swift"),
        include_str!("menus/MacOsTray.swift"),
        include_str!("menus/MacOsTrayWindow.swift"),
        include_str!("menus/MacOsTrayCalls.swift"),
    ]
    .join("\n");
    std::fs::write(&host, source).expect("host");
    let executable = contents.join("MacOS/TrayCheck");
    let paths = [&host, &executable].map(|path| path.to_str().expect("path"));
    super::host::run_tool(
        "/usr/bin/xcrun",
        &["swiftc", "-parse-as-library", paths[0], "-o", paths[1]],
    )
    .await
    .expect("tray host");
    let output = super::host::run_tool(paths[1], &[])
        .await
        .expect("tray check");
    assert!(output.contains("macos tray item passed"), "{output}");
}
