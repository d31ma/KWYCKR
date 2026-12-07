use std::error::Error;
use std::path::Path;
use std::process::Output;

struct HandlerOnlyProject;

impl HandlerOnlyProject {
    const MANIFEST: &'static str = "dist/route-manifest.json";
    const HANDLERS: &'static str = "handlers";
    const RUNTIME: &'static str = "runtime";
    const PYTHON_CONTROLLER: &'static str = "@request_route(\"/products\")\n@public\nclass ProductsController:\n    @post_route\n    def post(self):\n        return {}\n";
    const SCRIPT_CONTROLLER: &'static str = "@RequestRoute(\"/products\")\n@Public\nexport class ProductsController {\n  @GetRoute\n  get() { return {} }\n}\n";

    fn write(root: &Path) -> Result<(), Box<dyn Error>> {
        let controllers = root.join("server/controllers");
        std::fs::create_dir_all(&controllers)?;
        std::fs::write(
            controllers.join("ProductsController.py"),
            Self::PYTHON_CONTROLLER,
        )?;
        std::fs::write(
            controllers.join("ProductsController.js"),
            Self::SCRIPT_CONTROLLER,
        )?;
        Ok(())
    }

    fn build(root: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(std::process::Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("build")
            .arg(root)
            .output()?)
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn handler_only_builds_emit_deterministic_api_manifest_entries() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    HandlerOnlyProject::write(project.path())?;

    let first = HandlerOnlyProject::build(project.path())?;
    assert!(
        first.status.success(),
        "{}",
        HandlerOnlyProject::stderr(&first)
    );
    let first_manifest = std::fs::read(project.path().join(HandlerOnlyProject::MANIFEST))?;
    let second = HandlerOnlyProject::build(project.path())?;
    assert!(
        second.status.success(),
        "{}",
        HandlerOnlyProject::stderr(&second)
    );
    let second_manifest = std::fs::read(project.path().join(HandlerOnlyProject::MANIFEST))?;
    assert_eq!(first_manifest, second_manifest);
    assert!(!project.path().join("dist/products/index.html").exists());

    let manifest: serde_json::Value = serde_json::from_slice(&first_manifest)?;
    let route = &manifest["routes"][0];
    assert_eq!(route["kind"], "api");
    assert_eq!(route["methods"].as_array().map(Vec::len), Some(4));
    assert_eq!(
        route[HandlerOnlyProject::HANDLERS][0][HandlerOnlyProject::RUNTIME],
        "javascript.v1"
    );
    assert_eq!(
        route[HandlerOnlyProject::HANDLERS][1][HandlerOnlyProject::RUNTIME],
        "python.v1"
    );
    Ok(())
}
