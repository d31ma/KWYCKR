#![allow(clippy::expect_used)]

use crate::behavior::{ServiceRoles, ServiceRolesExt};
use std::path::Path;

struct CsharpFirstApp;

impl CsharpFirstApp {
    const SERVICE: &'static str = "client/services/CounterService.cs";
    const FILES: [(&'static str, &'static str); 7] = [
        (
            "client/services/CounterService.cs",
            include_str!(
                "../../../../website/content/docs/first-app/call-the-server/client/services/CounterService.cs"
            ),
        ),
        (
            "client/remotes/GreetingClient.cs",
            include_str!(
                "../../../../website/content/docs/first-app/call-the-server/client/remotes/GreetingClient.cs"
            ),
        ),
        (
            "client/models/Greeting.cs",
            include_str!(
                "../../../../website/content/docs/first-app/call-the-server/client/models/Greeting.cs"
            ),
        ),
        (
            "client/setups/GreetingSetup.cs",
            include_str!(
                "../../../../website/content/docs/first-app/call-the-server/client/setups/GreetingSetup.cs"
            ),
        ),
        (
            "client/delegates/GreetingFakeDelegate.cs",
            include_str!(
                "../../../../website/content/docs/first-app/add-tests/client/delegates/GreetingFakeDelegate.cs"
            ),
        ),
        (
            "client/tests/CounterServiceTest.cs",
            include_str!(
                "../../../../website/content/docs/first-app/add-tests/client/tests/CounterServiceTest.cs"
            ),
        ),
        (
            "client/tests/HelloTestSetup.cs",
            include_str!(
                "../../../../website/content/docs/first-app/add-tests/client/tests/HelloTestSetup.cs"
            ),
        ),
    ];

    fn write(root: &Path) {
        for (relative, source) in Self::FILES {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("fixture parent"))
                .expect("fixture folder");
            std::fs::write(path, source).expect("fixture source");
        }
    }

    fn production() -> String {
        let root = tempfile::tempdir().expect("first app project");
        Self::write(root.path());
        let entry = Path::new(Self::SERVICE);
        let raw = std::fs::read_to_string(root.path().join(entry)).expect("Counter Service");
        let roles = <ServiceRoles as ServiceRolesExt>::read(entry, &raw).expect("Service roles");
        crate::annotation_modules::assemble(root.path(), entry, &roles.source, "tac")
            .expect("production composition")
            .expect("production modules")
    }
}

#[test]
fn genuine_cumulative_csharp_first_app_helpers_do_not_enter_production() {
    let output = CsharpFirstApp::production();
    assert!(output.contains("class GreetingClient"), "{output}");
    assert!(output.contains("class GreetingSetup"), "{output}");
    assert!(!output.contains("GreetingFakeDelegate"), "{output}");
    assert!(!output.contains("HelloTestSetup"), "{output}");
}
