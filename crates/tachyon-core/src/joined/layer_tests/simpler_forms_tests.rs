#![allow(clippy::expect_used)]

fn js(body: &str) -> String {
    format!("export class Shop {{\n  run(a, b, c, items, names, name, user) {{\n{body}  }}\n}}\n")
}

#[test]
fn migrate_fix_applies_every_suggestion() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    std::fs::create_dir_all(root.path().join("server/services"))?;
    let source = js("    if (a > b) {\n      return true;\n    }\n    return false;\n");
    std::fs::write(root.path().join("server/services/Shop.js"), &source)?;
    std::fs::write(
        root.path().join("server/application.json"),
        r#"{"visibility":{"check":false}}"#,
    )?;
    let plan = kwyckr_migrate::test_support::migrate::MigrationFix::plan(root.path())?;
    plan.write(root.path())?;
    let written = std::fs::read_to_string(root.path().join("server/services/Shop.js"))?;
    assert_eq!(written, js("    return a > b;\n"));
    let again = kwyckr_migrate::test_support::migrate::MigrationFix::plan(root.path())?;
    assert_eq!(again.change_count(), 0);
    Ok(())
}
