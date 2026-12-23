use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

struct PhaseThreeProject;

impl PhaseThreeProject {
    const BUILD: &'static str = "build";
    const DIAGNOSTIC_FORMAT: &'static str = "--diagnostic-format";
    const JSON: &'static str = "json";
    const PAGE: &'static str = "client/pages/view.html";
    const INDEX: &'static str = "dist/index.html";
    const CLIENT_SCRIPT: &'static str = r#"src="/.tachyon/tac-client.js""#;
    const CLIENT_RUNTIME: &'static str = "dist/.tachyon/tac-client.js";
    const FIRST_BUILD: &'static str = "compiled=1 reused=0";
    const REUSED_BUILD: &'static str = "compiled=0 reused=1";
    const CARD: &'static str = "client/components/shared/card/view.html";
    const BUILD_STATE: &'static str = "dist/.tachyon/build-state.json";
    const SERVICE_PAGE: &'static str = "<test-view11 />";
    const SERVICE_VIEW: &'static str = "client/components/test/view11/view.html";
    const SAFE_VIEW: &'static str = "<main>safe</main>";
    const SIZE_LIMIT: usize = 1_048_576;
    const VIEW_CODE: &'static str = "KW1301";
    const SCRIPT_CODE: &'static str = "KW1310";
    const SLOT_CODE: &'static str = "KW1404";
    const MOUNT_PAGE: &'static str = r#"
<demo-interactive label="SSR" hydrate="interaction"></demo-interactive>
<demo-idle label="Idle" hydrate="idle"></demo-idle>
<demo-visible label="Visible" hydrate="visible"></demo-visible>
<demo-load label="Load" hydrate="load"></demo-load>
<demo-default label="Default"></demo-default>
<demo-never label="Never" hydrate="never"></demo-never>
"#;
    const IDLE: &'static str = "idle";
    const VISIBLE: &'static str = "visible";
    const LOAD: &'static str = "load";
    const INTERACTIVE: (&'static str, &'static str, &'static str) =
        ("interactive", "demoInteractive", "DemoInteractiveService");
    const IDLE_SERVICE: (&'static str, &'static str, &'static str) =
        (Self::IDLE, "demoIdle", "DemoIdleService");
    const VISIBLE_SERVICE: (&'static str, &'static str, &'static str) =
        (Self::VISIBLE, "demoVisible", "DemoVisibleService");
    const LOAD_SERVICE: (&'static str, &'static str, &'static str) =
        (Self::LOAD, "demoLoad", "DemoLoadService");
    const DEFAULT_SERVICE: (&'static str, &'static str, &'static str) =
        ("default", "demoDefault", "DemoDefaultService");
    const SERVICES: [(&'static str, &'static str, &'static str); 5] = [
        Self::INTERACTIVE,
        Self::IDLE_SERVICE,
        Self::VISIBLE_SERVICE,
        Self::LOAD_SERVICE,
        Self::DEFAULT_SERVICE,
    ];
    const PLAIN_VIEW: &'static str = "<main>page</main>";
    const SHAPES_PAGE: &'static str = "<test-view8 />";
    const SHAPES_VIEW: &'static str = "client/components/test/view8/view.html";
    const PATH_CODE: &'static str = "YC1310";
    const BROKEN_PAGE: &'static str = "<test-view6 />";
    const BROKEN_VIEW: &'static str = "client/components/test/view6/view.html";
    #[cfg(unix)]
    const OUTSIDE: &'static str = "outside.html";

    fn command() -> Command {
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
    }

    fn build(root: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command().arg(Self::BUILD).arg(root).output()?)
    }

    fn build_with(root: &Path, extra: &str) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command()
            .arg(Self::BUILD)
            .arg(root)
            .arg(extra)
            .output()?)
    }

    fn json_codes(root: &Path) -> Result<(bool, Vec<String>), Box<dyn Error>> {
        let output = Self::command()
            .args([Self::DIAGNOSTIC_FORMAT, Self::JSON, Self::BUILD])
            .arg(root)
            .output()?;
        let report: serde_json::Value = serde_json::from_slice(&output.stderr)?;
        Ok((output.status.success(), Self::codes(&report)))
    }

    fn codes(report: &serde_json::Value) -> Vec<String> {
        report["diagnostics"]
            .as_array()
            .map(|diagnostics| Self::code_texts(diagnostics))
            .unwrap_or_default()
    }

    fn code_texts(diagnostics: &[serde_json::Value]) -> Vec<String> {
        diagnostics
            .iter()
            .filter_map(|value| value["code"].as_str())
            .map(str::to_owned)
            .collect()
    }

    fn refusal(root: &Path) -> Result<(bool, String), Box<dyn Error>> {
        let output = Self::build(root)?;
        Ok((output.status.success(), Self::stderr(&output)))
    }

    fn write(
        root: &Path,
        relative: &str,
        contents: impl AsRef<[u8]>,
    ) -> Result<(), Box<dyn Error>> {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the fixture file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn read(root: &Path, relative: &str) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(root.join(relative))?)
    }

    fn service_refusal(relative: &str, contents: &[u8]) -> Result<(bool, String), Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        Self::write(project.path(), Self::PAGE, Self::SERVICE_PAGE)?;
        Self::write(project.path(), Self::SERVICE_VIEW, Self::SAFE_VIEW)?;
        Self::write(project.path(), relative, contents)?;
        Self::refusal(project.path())
    }

    fn view_refusal(contents: &[u8]) -> Result<(bool, String), Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        Self::write(project.path(), Self::PAGE, contents)?;
        Self::refusal(project.path())
    }

    fn write_mount_policy_project(root: &Path) -> Result<(), Box<dyn Error>> {
        Self::write(root, Self::PAGE, Self::MOUNT_PAGE)?;
        Self::write(root, "client/pages/fragment/view.html", "<test-view2 />")?;
        Self::write(
            root,
            "client/components/test/view2/view.html",
            r#"<section><demo-load label="Fragment" hydrate="load"></demo-load></section>"#,
        )?;
        for (second, instance, class) in Self::SERVICES {
            Self::write_mount_service(root, second, instance, class)?;
        }
        Self::write(
            root,
            "client/components/demo/never/view.html",
            "<button data-kind=\"never\">{label}</button>",
        )
    }

    fn write_mount_service(
        root: &Path,
        second: &str,
        instance: &str,
        class: &str,
    ) -> Result<(), Box<dyn Error>> {
        Self::write(
            root,
            &format!("client/components/demo/{second}/view.html"),
            format!("<button data-kind=\"{second}\">{{{instance}.label}}</button>"),
        )?;
        Self::write(
            root,
            &format!("client/services/{class}.js"),
            format!(
                r#"
@Service()
@Lifetime({{"value":"prototype"}})
export default class {class} {{
  @Needs
  view
  label = ''
  constructor(props) {{ this.label = props.label }}
  @OnStart()
  async initialize() {{ this.view.dataset.activated = this.label }}
}}
"#
            ),
        )
    }

    fn built_mount_policy_project() -> Result<(tempfile::TempDir, String), Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        Self::write_mount_policy_project(project.path())?;
        let output = Self::build(project.path())?;
        assert!(output.status.success(), "{}", Self::stderr(&output));
        Ok((project, Self::stdout(&output)))
    }

    fn mounts(html: &str, policy: &str) -> bool {
        html.contains(&format!(r#""mount":"{policy}""#))
    }

    fn service_published(root: &Path, service: (&str, &str, &str)) -> bool {
        let (_folder, _instance, class) = service;
        root.join(format!("dist/.tachyon/services/{class}.js"))
            .is_file()
    }

    fn instance_listed(html: &str, service: (&str, &str, &str)) -> bool {
        let (_folder, instance, class) = service;
        html.contains(&format!(
            r#""{instance}":{{"module":"/.tachyon/services/{class}.js","native":false,"scope":"prototype"}}"#
        ))
    }

    fn write_incremental_project(root: &Path) -> Result<(), Box<dyn Error>> {
        Self::write(root, Self::PAGE, "<test-view3 />")?;
        Self::write(
            root,
            "client/components/test/view3/view.html",
            "<main><shared-card label=\"One\"></shared-card></main>",
        )?;
        Self::write(root, Self::CARD, "<p>{label}</p>")
    }

    fn built_report(root: &Path) -> Result<String, Box<dyn Error>> {
        let output = Self::build(root)?;
        assert!(output.status.success(), "{}", Self::stderr(&output));
        Ok(Self::stdout(&output))
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn client_shared_assets_are_published_at_the_stable_shared_path() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    let mark = "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n";
    let data = "{\"ready\":true}\n";
    let style = "body { color: teal; }\n";
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<test-view1 />")?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view1/view.html",
        r#"<main><img src="/shared/assets/mark.svg" alt="mark"></main>"#,
    )?;
    PhaseThreeProject::write(root, "client/shared/assets/mark.svg", mark)?;
    PhaseThreeProject::write(root, "client/shared/data/example.json", data)?;
    PhaseThreeProject::write(
        root,
        "client/shared/scripts/imports.js",
        "import '../styles/site.css'\nimport './runtime.js'\n",
    )?;
    PhaseThreeProject::write(root, "client/shared/styles/site.css", style)?;
    let output = PhaseThreeProject::build(root)?;
    assert!(
        output.status.success(),
        "{}",
        PhaseThreeProject::stderr(&output)
    );
    assert_eq!(
        PhaseThreeProject::read(root, "dist/shared/assets/mark.svg")?,
        mark
    );
    assert_eq!(
        PhaseThreeProject::read(root, "dist/shared/data/example.json")?,
        data
    );
    assert_eq!(
        PhaseThreeProject::read(root, "dist/shared/scripts/imports.js")?,
        "import './runtime.js'\n"
    );
    assert_eq!(
        PhaseThreeProject::read(root, "dist/shared/styles/site.css")?,
        style
    );
    Ok(())
}

#[test]
fn every_mount_policy_reaches_the_page_plan() -> Result<(), Box<dyn Error>> {
    let (project, printed) = PhaseThreeProject::built_mount_policy_project()?;
    let html = PhaseThreeProject::read(project.path(), PhaseThreeProject::INDEX)?;
    assert!(printed.contains("compiled=2 reused=0"), "{printed}");
    assert!(PhaseThreeProject::mounts(&html, "interaction"), "{html}");
    assert!(
        PhaseThreeProject::mounts(&html, PhaseThreeProject::IDLE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::mounts(&html, PhaseThreeProject::VISIBLE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::mounts(&html, PhaseThreeProject::LOAD),
        "{html}"
    );
    assert!(PhaseThreeProject::mounts(&html, "never"), "{html}");
    assert!(!html.contains("<button data-kind="), "{html}");
    Ok(())
}

#[test]
fn the_client_runtime_and_every_service_module_are_published() -> Result<(), Box<dyn Error>> {
    let (project, _printed) = PhaseThreeProject::built_mount_policy_project()?;
    let root = project.path();
    let html = PhaseThreeProject::read(root, PhaseThreeProject::INDEX)?;
    assert!(html.contains(PhaseThreeProject::CLIENT_SCRIPT), "{html}");
    assert!(root.join(PhaseThreeProject::CLIENT_RUNTIME).is_file());
    assert!(!root.join("dist/.tachyon/islands.js").exists());
    assert!(!root.join("dist/.tachyon/components").exists());
    assert!(PhaseThreeProject::service_published(
        root,
        PhaseThreeProject::INTERACTIVE
    ));
    assert!(PhaseThreeProject::service_published(
        root,
        PhaseThreeProject::IDLE_SERVICE
    ));
    assert!(PhaseThreeProject::service_published(
        root,
        PhaseThreeProject::VISIBLE_SERVICE
    ));
    assert!(PhaseThreeProject::service_published(
        root,
        PhaseThreeProject::LOAD_SERVICE
    ));
    assert!(PhaseThreeProject::service_published(
        root,
        PhaseThreeProject::DEFAULT_SERVICE
    ));
    Ok(())
}

#[test]
fn the_default_and_never_components_get_their_own_plans() -> Result<(), Box<dyn Error>> {
    let (project, _printed) = PhaseThreeProject::built_mount_policy_project()?;
    let html = PhaseThreeProject::read(project.path(), PhaseThreeProject::INDEX)?;
    assert!(
        html.contains(r#""mount":"load","name":"demo-default""#),
        "{html}"
    );
    assert!(html.contains(
        r#""services":[{"module":"/.tachyon/services/DemoDefaultService.js","name":"demoDefault","native":false,"scope":"prototype"}]"#
    ), "{html}");
    assert!(html.contains(r#""mount":"never","name":"demo-never","properties":[{"name":"label","value":"Never"}],"scope":true,"services":[]"#), "{html}");
    assert!(!html.contains("DemoNeverService"), "{html}");
    Ok(())
}

#[test]
fn every_service_instance_is_listed_in_the_page() -> Result<(), Box<dyn Error>> {
    let (project, _printed) = PhaseThreeProject::built_mount_policy_project()?;
    let html = PhaseThreeProject::read(project.path(), PhaseThreeProject::INDEX)?;
    assert!(
        PhaseThreeProject::instance_listed(&html, PhaseThreeProject::INTERACTIVE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::instance_listed(&html, PhaseThreeProject::IDLE_SERVICE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::instance_listed(&html, PhaseThreeProject::VISIBLE_SERVICE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::instance_listed(&html, PhaseThreeProject::LOAD_SERVICE),
        "{html}"
    );
    assert!(
        PhaseThreeProject::instance_listed(&html, PhaseThreeProject::DEFAULT_SERVICE),
        "{html}"
    );
    Ok(())
}

#[test]
fn a_fragment_page_loads_the_client_and_its_own_service() -> Result<(), Box<dyn Error>> {
    let (project, _printed) = PhaseThreeProject::built_mount_policy_project()?;
    let fragment = PhaseThreeProject::read(project.path(), "dist/fragment/index.html")?;
    assert!(
        fragment.contains(PhaseThreeProject::CLIENT_SCRIPT),
        "{fragment}"
    );
    assert!(!fragment.contains("<section>"), "{fragment}");
    assert!(
        fragment.contains(r#""services":[{"module":"/.tachyon/services/DemoLoadService.js""#),
        "{fragment}"
    );
    Ok(())
}

#[test]
fn a_component_cycle_fails_closed() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<cycle-one></cycle-one>")?;
    PhaseThreeProject::write(
        root,
        "client/components/cycle/one/view.html",
        "<cycle-two></cycle-two>",
    )?;
    PhaseThreeProject::write(
        root,
        "client/components/cycle/two/view.html",
        "<cycle-one></cycle-one>",
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("KW1403"), "{message}");
    Ok(())
}

#[test]
fn a_mounted_component_without_a_module_fails_closed() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::PAGE,
        r#"<missing-module hydrate="visible"></missing-module>"#,
    )?;
    PhaseThreeProject::write(
        root,
        "client/components/missing/module/view.html",
        "<p>Client content</p>",
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("KW1405"), "{message}");
    Ok(())
}

#[test]
fn hostile_view_markup_reports_every_parser_error() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::PAGE,
        PhaseThreeProject::BROKEN_PAGE,
    )?;
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::BROKEN_VIEW,
        r#"
<main onclick="bad()" :hydrate="policy" :title="bad syntax">
  <script>bad()</script>
  <web-widget hydrate="load"></web-widget>
  <unknown>bad</unknown>
  <logic>bad</logic>
  <loop>bad</loop>
  <slot name="named"></slot>
</main>
"#,
    )?;
    let (succeeded, codes) = PhaseThreeProject::json_codes(root)?;
    assert!(!succeeded, "{codes:?}");
    assert!(codes.contains(&"YC1303".to_owned()), "{codes:?}");
    assert!(codes.contains(&"KW1306".to_owned()), "{codes:?}");
    assert!(
        codes.contains(&PhaseThreeProject::SLOT_CODE.to_owned()),
        "{codes:?}"
    );
    assert!(codes.contains(&"KW1411".to_owned()), "{codes:?}");
    Ok(())
}

#[test]
fn a_broken_component_and_a_file_beside_it_both_fail() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(root, "client/components/bad/template/view.html", "<main>")?;
    PhaseThreeProject::write(root, "client/components/bad/template/view.py", "x = 1")?;
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<test-view7 />")?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view7/view.html",
        PhaseThreeProject::PLAIN_VIEW,
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains(PhaseThreeProject::VIEW_CODE), "{message}");
    assert!(message.contains("KW1401"), "{message}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_component_view_that_is_a_link_fails() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::PAGE,
        PhaseThreeProject::SHAPES_PAGE,
    )?;
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::SHAPES_VIEW,
        PhaseThreeProject::PLAIN_VIEW,
    )?;
    PhaseThreeProject::write(root, PhaseThreeProject::OUTSIDE, "<p>linked</p>")?;
    let link = root.join("client/components/linked/card/view.html");
    std::fs::create_dir_all(link.parent().ok_or("the link has no folder")?)?;
    std::os::unix::fs::symlink(root.join(PhaseThreeProject::OUTSIDE), link)?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("YC1004"), "{message}");
    Ok(())
}

#[test]
fn a_component_script_without_a_view_fails() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::PAGE,
        PhaseThreeProject::SHAPES_PAGE,
    )?;
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::SHAPES_VIEW,
        PhaseThreeProject::PLAIN_VIEW,
    )?;
    PhaseThreeProject::write(
        root,
        "client/components/orphan/script/view.js",
        "export default class Orphan {}",
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseThreeProject::SCRIPT_CODE),
        "{message}"
    );
    assert!(message.contains("orphan/script/view.js"), "{message}");
    Ok(())
}

#[test]
fn children_for_a_component_without_a_slot_fail() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<test-view9 />")?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view9/view.html",
        "<main><no-slot>child</no-slot></main>",
    )?;
    PhaseThreeProject::write(
        root,
        "client/components/no/slot/view.html",
        "<p>component</p>",
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains(PhaseThreeProject::SLOT_CODE), "{message}");
    Ok(())
}

#[test]
fn a_components_file_in_place_of_the_folder_fails() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<test-view10 />")?;
    PhaseThreeProject::write(root, "client/components", "not a directory")?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("YC1001"), "{message}");
    Ok(())
}

#[test]
fn a_service_with_a_zero_byte_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        PhaseThreeProject::service_refusal("client/services/BadService.js", b"bad\0script")?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseThreeProject::SCRIPT_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_service_over_the_size_limit_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseThreeProject::service_refusal(
        "client/services/LargeService.js",
        &vec![b'x'; PhaseThreeProject::SIZE_LIMIT + 1],
    )?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseThreeProject::SCRIPT_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_service_file_with_a_lowercase_name_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseThreeProject::service_refusal(
        "client/services/bad.js",
        b"@Service\nexport default class bad {}",
    )?;
    assert!(!succeeded, "{message}");
    assert!(message.contains(PhaseThreeProject::PATH_CODE), "{message}");
    Ok(())
}

#[test]
fn a_service_without_a_default_export_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseThreeProject::service_refusal(
        "client/services/QuietService.js",
        b"@Service\nexport class QuietService {}",
    )?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseThreeProject::SCRIPT_CODE),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_service_in_a_nested_folder_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseThreeProject::service_refusal(
        "client/services/nested/DeepService.js",
        b"export default class DeepService {}",
    )?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("YC1363"), "{message}");
    Ok(())
}

#[test]
fn a_script_beside_a_component_view_fails_with_the_service_hint() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(root, PhaseThreeProject::PAGE, "<test-view12 />")?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view12/view.html",
        "<main>{view.count}</main>",
    )?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view12/view.js",
        "export default class View { count = 0 }",
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseThreeProject::SCRIPT_CODE),
        "{message}"
    );
    assert!(message.contains("test/view12/view.js"), "{message}");
    assert!(
        message.contains("client/services/<Name>Service.<ext>"),
        "{message}"
    );
    Ok(())
}

#[test]
fn a_view_that_is_not_text_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseThreeProject::view_refusal(&[0xff])?;
    assert!(!succeeded, "{message}");
    assert!(message.contains(PhaseThreeProject::VIEW_CODE), "{message}");
    Ok(())
}

#[test]
fn a_view_over_the_size_limit_fails() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        PhaseThreeProject::view_refusal(&vec![b'x'; PhaseThreeProject::SIZE_LIMIT + 1])?;
    assert!(!succeeded, "{message}");
    assert!(message.contains(PhaseThreeProject::VIEW_CODE), "{message}");
    Ok(())
}

#[test]
fn a_view_nested_too_deeply_fails() -> Result<(), Box<dyn Error>> {
    let source = "<div>".repeat(65) + "x" + &"</div>".repeat(65);
    let (succeeded, message) = PhaseThreeProject::view_refusal(source.as_bytes())?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("KW13"), "{message}");
    Ok(())
}

#[test]
fn yon_html_is_rejected_without_executing_a_handler() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    let marker = root.join("handler-was-executed");
    PhaseThreeProject::write(root, "server/yon.html", "<main>{products}</main>")?;
    PhaseThreeProject::write(
        root,
        "server/controllers/ProductsController.js",
        format!(
            "import {{ writeFileSync }} from 'node:fs';\n@RequestRoute(\"/products\")\n@Public\nexport class ProductsController {{\n  @GetRoute\n  get() {{ writeFileSync({}, 'bad'); return {{ products: [] }} }}\n}}",
            serde_json::to_string(&marker)?
        ),
    )?;
    let (succeeded, message) = PhaseThreeProject::refusal(root)?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("YC1008"), "{message}");
    assert!(message.contains("Content-Type: text/html"), "{message}");
    assert!(!marker.exists(), "a handler ran during the build");
    Ok(())
}

#[test]
fn a_second_build_reuses_the_unchanged_page() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write_incremental_project(root)?;
    let first = PhaseThreeProject::built_report(root)?;
    let published = std::fs::read(root.join(PhaseThreeProject::INDEX))?;
    let second = PhaseThreeProject::built_report(root)?;
    assert!(first.contains(PhaseThreeProject::FIRST_BUILD), "{first}");
    assert!(second.contains(PhaseThreeProject::REUSED_BUILD), "{second}");
    assert_eq!(
        published,
        std::fs::read(root.join(PhaseThreeProject::INDEX))?
    );
    Ok(())
}

#[test]
fn a_changed_component_compiles_its_page_again() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write_incremental_project(root)?;
    PhaseThreeProject::built_report(root)?;
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::CARD,
        "<p class=\"changed\">{label}</p>",
    )?;
    let changed = PhaseThreeProject::built_report(root)?;
    assert!(
        changed.contains(PhaseThreeProject::FIRST_BUILD),
        "{changed}"
    );
    Ok(())
}

#[test]
fn an_unreadable_build_state_compiles_the_page_again() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write_incremental_project(root)?;
    PhaseThreeProject::built_report(root)?;
    PhaseThreeProject::write(root, PhaseThreeProject::BUILD_STATE, "{not-json")?;
    let rebuilt = PhaseThreeProject::built_report(root)?;
    assert!(
        rebuilt.contains(PhaseThreeProject::FIRST_BUILD),
        "{rebuilt}"
    );
    Ok(())
}

#[test]
fn a_build_without_incremental_compiles_the_page_again() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write_incremental_project(root)?;
    PhaseThreeProject::built_report(root)?;
    let forced = PhaseThreeProject::build_with(root, "--no-incremental")?;
    let printed = PhaseThreeProject::stdout(&forced);
    assert!(
        forced.status.success(),
        "{}",
        PhaseThreeProject::stderr(&forced)
    );
    assert!(
        printed.contains(PhaseThreeProject::FIRST_BUILD),
        "{printed}"
    );
    Ok(())
}

#[test]
fn a_controller_route_builds_no_page_and_keeps_the_reuse() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write_incremental_project(root)?;
    PhaseThreeProject::built_report(root)?;
    PhaseThreeProject::write(
        root,
        "server/controllers/VolatileController.js",
        "@RequestRoute(\"/volatile\")\n@Public\nexport class VolatileController {\n  @GetRoute\n  get() { return { value: 'fresh' } }\n}",
    )?;
    let first = PhaseThreeProject::built_report(root)?;
    let second = PhaseThreeProject::built_report(root)?;
    assert!(first.contains(PhaseThreeProject::REUSED_BUILD), "{first}");
    assert!(second.contains(PhaseThreeProject::REUSED_BUILD), "{second}");
    assert!(!root.join("dist/volatile").exists());
    Ok(())
}

#[test]
fn diagnostics_from_two_sources_are_reported_together() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::PAGE,
        PhaseThreeProject::BROKEN_PAGE,
    )?;
    PhaseThreeProject::write(
        root,
        PhaseThreeProject::BROKEN_VIEW,
        "<main>{missing value</main>",
    )?;
    PhaseThreeProject::write(root, "client/pages/second/view.html", "<test-view5 />")?;
    PhaseThreeProject::write(
        root,
        "client/components/test/view5/view.html",
        "<logic else>orphan</logic>",
    )?;
    let (succeeded, codes) = PhaseThreeProject::json_codes(root)?;
    assert!(!succeeded, "{codes:?}");
    assert!(codes.contains(&"KW1302".to_owned()), "{codes:?}");
    assert!(codes.contains(&"KW1303".to_owned()), "{codes:?}");
    Ok(())
}
