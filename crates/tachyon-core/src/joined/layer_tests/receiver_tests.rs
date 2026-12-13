#![allow(clippy::expect_used)]

use crate::annotation_layout::single_class::simpler_forms::SimplerForms;

use std::path::Path;

#[test]
fn implicit_members_opt_in_loads_as_framework_configuration() {
    let root = tempfile::tempdir().expect("receiver acceptance fixture");
    std::fs::create_dir_all(root.path().join("client/services"))
        .expect("receiver acceptance fixture");
    std::fs::create_dir_all(root.path().join("server")).expect("receiver acceptance fixture");
    std::fs::write(
        root.path().join("client/services/CounterService.java"),
        "@Service\nclass CounterService {\n int count = 0;\n void increment() { this.count++; }\n}\n",
    )
    .expect("receiver acceptance fixture");
    std::fs::write(
        root.path().join("client/manifest.json"),
        r#"{"tac":{"implicitmembers":{"suggest":true},"catalog":{"label":"Basket"}}}"#,
    )
    .expect("receiver acceptance fixture");
    std::fs::write(
        root.path().join("server/application.json"),
        r#"{"implicitmembers":{"suggest":true}}"#,
    )
    .expect("receiver acceptance fixture");
    let configuration =
        crate::ApplicationConfig::load_client(root.path()).expect("receiver acceptance fixture");
    let public: serde_json::Value = serde_json::from_str(
        configuration
            .handler_json()
            .expect("receiver acceptance fixture"),
    )
    .expect("receiver acceptance fixture");
    assert_eq!(
        public
            .pointer("/tac/catalog/label")
            .expect("receiver acceptance fixture"),
        "Basket"
    );
    assert!(public.pointer("/tac/implicitmembers").is_none());
    crate::ApplicationConfig::load_with_environment(
        root.path(),
        &yckr_source::application::ServerOverrides::default(),
        &std::collections::BTreeMap::new(),
    )
    .expect("receiver acceptance fixture");
    assert!(SimplerForms::report(root.path()).contains("YC1362"));
}

#[test]
fn implicit_members_preserves_injection_and_native_view_contracts() {
    use crate::behavior::ServiceRolesExt;
    use kwyckr::test_support::companion::owner_table;
    use kwyckr::test_support::template::required_fields::RequiredFields;
    use yckr_core::companion_language::CompanionLanguage;
    let injectable = std::collections::BTreeSet::from([String::from("LedgerStore")]);
    for (extension, source, language) in [
        (
            "java",
            "@Service\n@NeedsAll\nclass CounterService {\n LedgerStore ledgerStore;\n int count = 0;\n void increment() { count += ledgerStore.amount; }\n}\n",
            None,
        ),
        (
            "cs",
            "[Service]\n[NeedsAll]\nclass CounterService {\n [Needs]\n private readonly LedgerStore _ledgerStore;\n public int count = 0;\n public void increment() { count += _ledgerStore.amount; }\n}\n",
            Some(CompanionLanguage::CSharp),
        ),
        (
            "dart",
            "@Service\n@NeedsAll\nclass CounterService {\n final LedgerStore ledgerStore;\n int count = 0;\n void increment() { count += ledgerStore.amount; }\n}\n",
            None,
        ),
        (
            "kt",
            "@Service\n@NeedsAll\nclass CounterService {\n lateinit var ledgerStore: LedgerStore\n var count: Int = 0\n fun increment() { count += ledgerStore.amount }\n}\n",
            Some(CompanionLanguage::Kotlin),
        ),
        (
            "swift",
            "@Service\n@NeedsAll\nclass CounterService {\n var ledgerStore: LedgerStore\n var count: Int = 0\n func increment() { count += ledgerStore.amount }\n}\n",
            Some(CompanionLanguage::Swift),
        ),
    ] {
        let relative = format!("client/services/CounterService.{extension}");
        let receiver = if extension == "swift" { "self" } else { "this" };
        let explicit = source.replace("count +=", &format!("{receiver}.count +="));
        let injected = RequiredFields::injected_fields(
            Path::new(&relative),
            source,
            "CounterService",
            &injectable,
        );
        assert_eq!(injected.len(), 1, "{extension}: {injected:?}");
        assert_eq!(
            injected,
            RequiredFields::injected_fields(
                Path::new(&relative),
                &explicit,
                "CounterService",
                &injectable
            )
        );
        if let Some(language) = language {
            let bare_table = owner_table(language, source, &relative, &injected, "", true)
                .expect("receiver acceptance fixture");
            let explicit_table = owner_table(language, &explicit, &relative, &injected, "", true)
                .expect("receiver acceptance fixture");
            assert_eq!(bare_table, explicit_table, "{extension}");
            assert!(bare_table.contains("count") && bare_table.contains("increment"));
        }
        let prepared = crate::behavior::ServiceRoles::read(Path::new(&relative), source)
            .expect("receiver acceptance fixture")
            .source;
        let lowered = crate::behavior::lower(Path::new(&relative), &prepared, "tac")
            .expect("receiver acceptance fixture")
            .unwrap_or(prepared);
        assert!(lowered.contains("count +="), "{extension}: {lowered}");
    }
    let relative = Path::new("server/services/CounterService.groovy");
    let source = "@Service\n@NeedsAll\nclass CounterService {\n LedgerStore ledgerStore\n int count = 0\n void increment() { count += ledgerStore.amount }\n}\n";
    let roles =
        crate::behavior::ServiceRoles::read(relative, source).expect("receiver acceptance fixture");
    assert!(roles.prototype);
    let prepared = roles.source;
    let lowered = crate::behavior::lower(relative, &prepared, "yon")
        .expect("receiver acceptance fixture")
        .unwrap_or(prepared);
    assert!(lowered.contains("count += ledgerStore.amount"), "{lowered}");
    let explicit = source.replace("count +=", "this.count +=");
    assert_eq!(
        crate::behavior::ServiceRoles::read(relative, &explicit)
            .expect("receiver acceptance fixture")
            .prototype,
        roles.prototype
    );
}
