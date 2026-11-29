use std::path::Path;

fn write(root: &Path, path: &str, source: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap_or_else(|| panic!("fixture parent")))
        .unwrap_or_else(|failure| panic!("fixture folder: {failure}"));
    std::fs::write(file, source).unwrap_or_else(|failure| panic!("fixture source: {failure}"));
}

fn canonical_sources(root: &Path) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for relative in [
        "call-the-server/client/services/CounterService.cs",
        "call-the-server/client/remotes/GreetingClient.cs",
        "call-the-server/client/models/Greeting.cs",
        "call-the-server/client/setups/GreetingSetup.cs",
        "add-tests/client/delegates/GreetingFakeDelegate.cs",
        "add-tests/client/tests/CounterServiceTest.cs",
        "add-tests/client/tests/HelloTestSetup.cs",
    ] {
        let source = std::fs::read_to_string(
            repo.join(format!("website/content/docs/first-app/{relative}")),
        )
        .unwrap_or_else(|failure| panic!("canonical authored source: {failure}"));
        let (_, target) = relative
            .split_once("client/")
            .unwrap_or_else(|| panic!("client path"));
        write(root, &format!("client/{target}"), &source);
    }
}

#[test]
fn genuine_cumulative_csharp_first_app_helpers_do_not_enter_production() {
    let root = tempfile::tempdir().unwrap_or_else(|failure| panic!("first app project: {failure}"));
    canonical_sources(root.path());
    let entry = Path::new("client/services/CounterService.cs");
    let raw = std::fs::read_to_string(root.path().join(entry))
        .unwrap_or_else(|failure| panic!("Counter Service: {failure}"));
    let roles =
        <crate::behavior::ServiceRoles as crate::behavior::ServiceRolesExt>::read(entry, &raw)
            .unwrap_or_else(|failure| panic!("actual Service roles: {failure}"));
    let output = crate::annotation_modules::assemble(root.path(), entry, &roles.source, "tac")
        .unwrap_or_else(|failure| panic!("post-Test production composition: {failure}"))
        .unwrap_or_else(|| panic!("production modules"));
    assert!(output.contains("class GreetingClient"));
    assert!(output.contains("class GreetingSetup"));
    assert!(!output.contains("GreetingFakeDelegate"));
    assert!(!output.contains("HelloTestSetup"));
}
