use std::error::Error;
use std::path::Path;
use std::process::{Command, Output, Stdio};

struct NativeViewProject;

impl NativeViewProject {
    const BUILD: &'static str = "build";
    const PAGE: &'static str = "client/pages/view.html";
    const PAGE_VIEW: &'static str = "<basket-counter /><basket-total />";
    const TOTAL_COMPONENT: &'static str = "client/components/basket/total/view.html";
    const TOTAL_VIEW: &'static str =
        r#"<p>{basket.total}</p><button on:click="basket.add()">Add</button>"#;
    const PLAIN_PAGE_VIEW: &'static str = "<plain-greeting />";
    const PLAIN_COMPONENT: &'static str = "client/components/plain/greeting/view.html";
    const COMPONENT: &'static str = "client/components/basket/counter/view.html";
    const COMPONENT_VIEW: &'static str = r#"<native-view view="basket.summary"><p>Total: {basket.total}</p><button on:click="basket.add()">Add one</button></native-view>"#;
    const SERVICE: &'static str = "client/services/BasketService.ts";
    const SERVICE_SOURCE: &'static str = "@Service\nexport default class BasketService {\n  total = 0;\n  add(): void {\n    this.total += 1;\n  }\n  summary(view: NativeViewBuilder): NativeView {\n    return view.verticalStack(\"root\", [\n      view.text(\"total\", `Total: ${this.total}`),\n      view.button(\"addOne\", \"Add one\").onTap(\"add\"),\n    ]);\n  }\n}\n";
    const PLAIN_SERVICE_SOURCE: &'static str = "@Service\nexport default class BasketService {\n  total = 0;\n  add(): void {\n    this.total += 1;\n  }\n}\n";
    const TYPESCRIPT: &'static str = "tsc";
    const CONTINUOUS_INTEGRATION: &'static str = "CI";
    const SCRIPT: &'static str = "dist/.tachyon/native-view.js";
    const KEYS: &'static str = "dist/.tachyon/native-view-keys.json";
    const INDEX: &'static str = "dist/index.html";
    const SCRIPT_TAG: &'static str = r#"src="/.tachyon/native-view.js""#;
    const UNKNOWN_SERVICE_CODE: &'static str = "KW1412";
    const UNKNOWN_METHOD_CODE: &'static str = "KW1413";
    const NO_CONTENT_CODE: &'static str = "KW1414";
    const CODE_BESIDE_COMPONENT: &'static str = "1310";
    const PLAIN_PAGE_CODE: &'static str = "1309";
    const PLAIN_VIEW: &'static str = "<p>Hello</p>";

    fn write(root: &Path, relative: &str, contents: &str) -> Result<(), Box<dyn Error>> {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the fixture file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn project(root: &Path, component: &str, service: &str) -> Result<(), Box<dyn Error>> {
        Self::write(root, Self::PAGE, Self::PAGE_VIEW)?;
        Self::write(root, Self::COMPONENT, component)?;
        Self::write(root, Self::TOTAL_COMPONENT, Self::TOTAL_VIEW)?;
        Self::write(root, Self::SERVICE, service)
    }

    fn typescript_ready() -> bool {
        let ready = Command::new(Self::TYPESCRIPT)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|output| output.status.success());
        let in_ci = std::env::var_os(Self::CONTINUOUS_INTEGRATION).is_some();
        assert!(
            ready || !in_ci,
            "CI is set, so the TypeScript compiler (tsc) must be on PATH and this test must run"
        );
        ready
    }

    fn build(root: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg(Self::BUILD)
            .arg(root)
            .output()?)
    }

    fn text(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn refusal(component: &str) -> Result<(bool, String), Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        Self::project(project.path(), component, Self::PLAIN_SERVICE_SOURCE)?;
        let output = Self::build(project.path())?;
        Ok((output.status.success(), Self::text(&output)))
    }

    fn read(root: &Path, relative: &str) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(root.join(relative))?)
    }
}

#[test]
fn a_component_with_a_native_view_builds_for_the_web_without_a_view_script()
-> Result<(), Box<dyn Error>> {
    if !NativeViewProject::typescript_ready() {
        return Ok(());
    }
    let project = tempfile::tempdir()?;
    let root = project.path();
    NativeViewProject::project(
        root,
        NativeViewProject::COMPONENT_VIEW,
        NativeViewProject::SERVICE_SOURCE,
    )?;
    let output = NativeViewProject::build(root)?;
    assert!(
        output.status.success(),
        "{}",
        NativeViewProject::text(&output)
    );
    assert!(!root.join(NativeViewProject::SCRIPT).exists());
    assert!(!root.join(NativeViewProject::KEYS).exists());
    let index = NativeViewProject::read(root, NativeViewProject::INDEX)?;
    assert!(!index.contains(NativeViewProject::SCRIPT_TAG), "{index}");
    Ok(())
}

#[test]
fn a_native_view_written_in_a_page_still_fails_with_1309() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    NativeViewProject::project(
        root,
        NativeViewProject::COMPONENT_VIEW,
        NativeViewProject::SERVICE_SOURCE,
    )?;
    NativeViewProject::write(
        root,
        NativeViewProject::PAGE,
        NativeViewProject::COMPONENT_VIEW,
    )?;
    let output = NativeViewProject::build(root)?;
    let message = NativeViewProject::text(&output);
    assert!(!output.status.success(), "{message}");
    assert!(
        message.contains(NativeViewProject::PLAIN_PAGE_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn an_app_without_native_views_ships_no_view_script() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    NativeViewProject::write(
        root,
        NativeViewProject::PAGE,
        NativeViewProject::PLAIN_PAGE_VIEW,
    )?;
    NativeViewProject::write(
        root,
        NativeViewProject::PLAIN_COMPONENT,
        NativeViewProject::PLAIN_VIEW,
    )?;
    let output = NativeViewProject::build(root)?;
    assert!(
        output.status.success(),
        "{}",
        NativeViewProject::text(&output)
    );
    assert!(!root.join(NativeViewProject::SCRIPT).exists());
    assert!(!root.join(NativeViewProject::KEYS).exists());
    let index = NativeViewProject::read(root, NativeViewProject::INDEX)?;
    assert!(!index.contains(NativeViewProject::SCRIPT_TAG), "{index}");
    Ok(())
}

#[test]
fn a_native_view_naming_a_missing_service_fails() -> Result<(), Box<dyn Error>> {
    let component = NativeViewProject::COMPONENT_VIEW.replace("basket.summary", "cart.summary");
    let (succeeded, message) = NativeViewProject::refusal(&component)?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(NativeViewProject::UNKNOWN_SERVICE_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_native_view_naming_a_missing_method_fails() -> Result<(), Box<dyn Error>> {
    let component = NativeViewProject::COMPONENT_VIEW.replace("basket.summary", "basket.details");
    let (succeeded, message) = NativeViewProject::refusal(&component)?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(NativeViewProject::UNKNOWN_METHOD_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_native_view_without_content_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        NativeViewProject::refusal(r#"<native-view view="basket.summary"></native-view>"#)?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(NativeViewProject::NO_CONTENT_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_code_file_beside_a_native_view_component_still_fails() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    NativeViewProject::project(
        root,
        NativeViewProject::COMPONENT_VIEW,
        NativeViewProject::SERVICE_SOURCE,
    )?;
    NativeViewProject::write(
        root,
        "client/components/basket/counter/view.ts",
        "export {};\n",
    )?;
    let output = NativeViewProject::build(root)?;
    let message = NativeViewProject::text(&output);
    assert!(!output.status.success(), "{message}");
    assert!(
        message.contains(NativeViewProject::CODE_BESIDE_COMPONENT),
        "{message}"
    );
    Ok(())
}
