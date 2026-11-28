#![allow(clippy::expect_used)]

#[test]
fn the_build_refuses_a_break_when_the_realm_switch_is_on() {
    let root = tempfile::tempdir().expect("temporary project");
    let services = root.path().join("server/services");
    std::fs::create_dir_all(&services).expect("services folder");
    std::fs::write(
        services.join("CartService.js"),
        "@Service\nexport default class CartService {\n  total(usrCount) { return usrCount; }\n}\n",
    )
    .expect("service");
    std::fs::write(
        root.path().join("server/application.json"),
        "{\"names\": {\"check\": true}}\n",
    )
    .expect("settings");
    let failure = crate::ProjectDiscovery::discover(root.path())
        .expect_err("the clipped name stops the build");
    let codes: Vec<u16> = failure
        .diagnostics()
        .iter()
        .map(|problem| problem.code.number())
        .collect();
    assert!(codes.contains(&1328), "{codes:?}");
}
